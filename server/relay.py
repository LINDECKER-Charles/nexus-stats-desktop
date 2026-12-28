"""Device API. No request waits for Nexus inside a database transaction."""
import hashlib
import json
import os
import time
import zlib
from functools import wraps

from cryptography.hazmat.primitives.ciphers.aead import AESGCM
from django.db import transaction
from django.http import HttpResponse, JsonResponse
from django.urls import path
from django.utils import timezone
from django.views.decorators.http import require_POST

from portal.devices import require_device
from portal.models import Device, Hub, Library, Replica

LEASE = 75
JOB = 300
LIMIT = 32 * 1024 * 1024


def now():
    return int(time.time())


def purge(user_id):
    Hub.objects.filter(user_id=user_id).delete()


def device_api(view):
    @require_device
    @require_POST
    @wraps(view)
    def checked(request, **kwargs):
        try:
            return view(request, request.device, **kwargs)
        except (ValueError, KeyError, TypeError, RecursionError, UnicodeError):
            return HttpResponse(status=400)
        except (Hub.DoesNotExist, Replica.DoesNotExist):
            return HttpResponse(status=409)
    return checked


def live(device):
    return Device.objects.filter(pk=device.pk, revoked_at__isnull=True, user__is_active=True).exists()


def body(request):
    data = json.loads(request.read(1025))
    if not isinstance(data, dict):
        raise ValueError
    return data


def context(user, member):
    return f"nexus-v1/{user}/{member}".encode("ascii")


def cipher():
    return AESGCM(bytes.fromhex(os.environ["NSD_DATA_KEY"]))


def seal(user, member, raw):
    nonce = os.urandom(12)
    return nonce + cipher().encrypt(nonce, zlib.compress(raw, 3), context(user, member))


def unseal(user, row):
    data = row.packet
    return zlib.decompress(cipher().decrypt(data[:12], data[12:], context(user, row.member)))


def legacy_packet(data):
    account = data["account"]
    if "nexusStatus" not in account:
        return None
    if account.pop("nexusStatus") not in ("banned", "notBanned", "deleted"):
        raise ValueError
    raw = json.dumps(data, ensure_ascii=False, separators=(",", ":"), allow_nan=False).encode()
    if len(raw) > LIMIT:
        raise ValueError
    return raw


def validate_snapshot(raw, member):
    if not 0 < member <= 4294967295 or len(raw) > LIMIT:
        raise ValueError
    data = json.loads(raw)
    if data["version"] != 1 or data["account"]["memberId"] != member:
        raise ValueError
    stamp = data["lastSyncAt"]
    if stamp is None:
        stamp = 0
    if type(stamp) is not int or not 0 <= stamp <= now() + 300:
        raise ValueError
    return stamp, legacy_packet(data)


def due(row, minutes, at):
    return max(row.last_sync + 60 * minutes, row.busy_until, row.retry) <= at


def active(hub, at):
    return hub.expires > at and hub.owner_id and live(hub.owner)


@device_api
def pulse(request, device):
    data = body(request)
    minutes = data["minutes"]
    if type(minutes) is not int or not 15 <= minutes <= 720:
        return HttpResponse(status=400)
    with transaction.atomic():
        if not live(device):
            return HttpResponse(status=401)
        hub, _ = Hub.objects.get_or_create(user_id=device.user_id, defaults={"minutes": minutes})
        at = now()
        # A stale laptop cannot revert a setting updated by another one.
        if data.get("previous") == hub.minutes:
            hub.minutes = minutes
        if not active(hub, at):
            hub.owner = device
            hub.epoch += 1
        leader = hub.owner_id == device.pk
        if leader:
            hub.expires = at + LEASE
        hub.save()
        native = request.headers.get("X-Nexus-Status") == "1"
        rows = list(hub.replica_set.defer("packet"))
        receipts = set(Library.objects.filter(replica__hub=hub, scope="tracking").values_list("replica_id", flat=True))
        running = any(r.busy_until > at and r.worker == 0 for r in rows)
        return JsonResponse({
            "role": "server" if running else ("leader" if leader else "follower"),
            "minutes": hub.minutes, "epoch": hub.epoch,
            "profiles": [{"member": r.member, "revision": r.revision,
                          "digest": r.digest if native else (r.legacy_digest or r.digest),
                          "receipts": r.pk in receipts, "due": leader and due(r, hub.minutes, at)} for r in rows],
        })


@device_api
def download(request, device, member):
    row = Replica.objects.get(hub__user_id=device.user_id, member=member, revision=body(request)["revision"])
    raw = unseal(device.user_id, row)
    if row.legacy_digest and request.headers.get("X-Nexus-Status") != "1":
        raw = legacy_packet(json.loads(raw))
    return HttpResponse(raw, content_type="application/json")


def reserve(row, worker, at):
    row.job += 1
    row.worker = worker
    row.busy_until = at + JOB
    row.save(update_fields=["job", "worker", "busy_until"])
    return row.job


@device_api
def claim(request, device, member):
    data = body(request)
    with transaction.atomic():
        hub = Hub.objects.get(user_id=device.user_id)
        at = now()
        row = hub.replica_set.defer("packet").get(member=member, revision=data["revision"])
        if (hub.owner_id != device.pk or hub.epoch != data["epoch"] or not active(hub, at)
                or not due(row, hub.minutes, at)):
            return HttpResponse(status=409)
        return JsonResponse({"job": reserve(row, device.pk, at)})


def matches(row, worker, job):
    return row.job == job and row.worker == worker and row.busy_until > now()


def failed(row, retry=0):
    row.busy_until = 0
    row.failures = min(row.failures + 1, 10)
    delay = min(60 * 2 ** row.failures, 60 * row.hub.minutes)
    row.retry = now() + max(delay, min(86400, retry))
    row.save(update_fields=["busy_until", "failures", "retry"])


@device_api
def failure(request, device, member):
    data = body(request)
    with transaction.atomic():
        row = Replica.objects.get(hub__user_id=device.user_id, member=member)
        if not live(device) or not matches(row, device.pk, data["job"]):
            return HttpResponse(status=409)
        failed(row, int(data.get("retry", 0)))
        return HttpResponse(status=204)


def write(row, raw, stamp, packet, legacy):
    row.legacy_digest = hashlib.sha256(legacy).hexdigest() if legacy else ""
    row.digest = hashlib.sha256(raw).hexdigest()
    row.packet = packet
    row.last_sync = stamp
    row.revision += 1
    row.busy_until = row.failures = row.retry = 0
    row.save()


@device_api
def upload(request, device, member):
    raw = request.read(LIMIT + 1)
    stamp, legacy = validate_snapshot(raw, member)
    rev = int(request.headers["X-Revision"])
    job = int(request.headers.get("X-Job", "0"))
    packet = seal(device.user_id, member, raw)
    with transaction.atomic():
        if not live(device):
            return HttpResponse(status=401)
        hub = Hub.objects.get(user_id=device.user_id)
        row = hub.replica_set.filter(member=member).first()
        if row is None:
            if rev or job or hub.replica_set.count() >= 10:
                return HttpResponse(status=409)
            row = Replica(hub=hub, member=member, revision=0)
        if rev != row.revision or stamp < row.last_sync:
            return HttpResponse(status=409)
        if job and not matches(row, device.pk, job):
            return HttpResponse(status=409)
        if not job and row.busy_until > now():
            return HttpResponse(status=409)
        write(row, raw, stamp, packet, legacy)
        return JsonResponse({"revision": row.revision})


@device_api
def remove(request, device, member):
    revision = body(request)["revision"]
    with transaction.atomic():
        if not live(device):
            return HttpResponse(status=401)
        Replica.objects.get(hub__user_id=device.user_id, member=member, revision=revision).delete()
        return HttpResponse(status=204)


@device_api
def disconnect(request, device):
    with transaction.atomic():
        Device.objects.filter(pk=device.pk).update(revoked_at=timezone.now())
        Hub.objects.filter(owner=device).update(expires=0)
    return HttpResponse(status=204)


urlpatterns = [
    path("pulse", pulse), path("disconnect", disconnect),
    path("get/<int:member>", download), path("put/<int:member>", upload),
    path("claim/<int:member>", claim), path("failed/<int:member>", failure),
    path("remove/<int:member>", remove),
]
