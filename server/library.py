"""Separate, versioned datasets. Social content requires a grant on the same profile."""
import hashlib
import json
import os
import re
import time
import zlib

from cryptography.hazmat.primitives.ciphers.aead import AESGCM
from django.db import transaction
from django.http import HttpResponse, JsonResponse
from django.urls import path

from portal import social
from portal.models import Authenticator, Device, Hub, Library, Replica, SocialGrant
from relay import LIMIT, body, device_api, live


def protect(scope, context, data, *, reading=False):
    key = "NSD_SOCIAL_KEY" if scope in ("youtube", "tiktok") else "NSD_DATA_KEY"
    cipher = AESGCM(bytes.fromhex(os.environ[key]))
    aad = f"library-v1/{scope}/{context}".encode()
    if reading:
        return zlib.decompress(cipher.decrypt(data[:12], data[12:], aad))
    nonce = os.urandom(12)
    return nonce + cipher.encrypt(nonce, zlib.compress(data, 3), aad)


def options(hub, request):
    incoming = request["settings"]
    previous = request.get("previous")
    if set(incoming) != {"language", "digest", "digestTime", "notifications", "unlisted"}:
        raise ValueError
    if incoming["language"] not in ("system", "en", "fr"):
        raise ValueError
    if not re.fullmatch(r"(?:[01]\d|2[0-3]):[0-5]\d", incoming["digestTime"]):
        raise ValueError
    if not all(type(incoming[field]) is bool for field in ("digest", "notifications", "unlisted")):
        raise ValueError
    if previous is not None and not isinstance(previous, dict):
        raise ValueError
    merged = dict(incoming)
    if hub.preferences:
        saved = json.loads(protect("settings", hub.pk, hub.preferences, reading=True))
        merged = {k: incoming[k] if previous and previous.get(k) == v else v for k, v in saved.items()}
        if merged == saved:
            return saved
    hub.preferences = protect("settings", hub.pk, json.dumps(merged).encode())
    hub.save(update_fields=["preferences"])
    return merged


def scopes(device, replicas):
    slots = {(pk, "tracking"): "" for pk in replicas}
    if social.permitted(device):
        for row in SocialGrant.objects.filter(replica_id__in=replicas, removed=False).exclude(encrypted=b""):
            slots[(row.replica_id, row.platform)] = row.external_id
    return slots


@device_api
@transaction.atomic
def index(request, device):
    if not live(device):
        return HttpResponse(status=401)
    hub = Hub.objects.get(user_id=device.user_id)
    at = int(time.time())
    Device.objects.filter(pk=device.pk).update(library_seen=at)
    active = Device.objects.filter(user_id=device.user_id, revoked_at__isnull=True, social_access=True,
                                   library_seen__gt=at - 75).order_by("pk")
    owner = hub.owner_id if hub.expires > at and active.filter(pk=hub.owner_id).exists() else active.values_list("pk", flat=True).first()
    members = dict(hub.replica_set.values_list("pk", "member"))
    rows = {(row.replica_id, row.scope): row for row in
            Library.objects.filter(replica_id__in=members).defer("packet")}
    entries = []
    for (pk, scope), identity in scopes(device, members).items():
        row = rows.get((pk, scope))
        if row and (row.external_id != identity or (row.expires and row.expires <= at)):
            row.delete()
            row = None
        entries.append({"scope": scope, "member": members[pk], "externalId": identity,
                        "digest": row.digest if row else "", "revision": row.revision if row else 0})
    return JsonResponse({
        "collectVideos": owner == device.pk and not any(r.video_busy > at for r in rows.values()),
        "account": {"email": device.user.email, "admin": device.user.is_superuser,
                    "totp": Authenticator.objects.filter(user_id=device.user_id).exists(),
                    "devices": Device.objects.filter(user_id=device.user_id, revoked_at__isnull=True).count()},
        "settings": options(hub, body(request)), "entries": entries,
    })


def context(replica, scope, external):
    return f"{replica.pk}/{replica.member}/{scope}/{external}"


@device_api
def get(request, device, member, scope):
    revision = body(request)["revision"]
    with transaction.atomic():
        replica = Replica.objects.get(hub__user_id=device.user_id, member=member)
        if not live(device):
            return HttpResponse(status=401)
        identity = scopes(device, [replica.pk]).get((replica.pk, scope))
        if identity is None:
            return HttpResponse(status=403)
        row = Library.objects.filter(replica=replica, scope=scope, revision=revision, external_id=identity).first()
        if not row or (row.expires and row.expires <= int(time.time())):
            return HttpResponse(status=409)
    raw = protect(scope, context(replica, scope, identity), row.packet, reading=True)
    if hashlib.sha256(raw).hexdigest() != row.digest:
        return HttpResponse(status=409)
    return HttpResponse(raw, content_type="application/json")


def validate(raw, member, scope):
    if len(raw) > LIMIT or scope not in ("tracking", "youtube", "tiktok"):
        raise ValueError
    data = json.loads(raw)
    if data["version"] != 1 or data["member"] != member or data["scope"] != scope:
        raise ValueError
    external = data.get("externalId", "")
    if scope != "tracking":
        if not external or len(external) > 256 or not isinstance(data["videos"], list):
            raise ValueError
        now = int(time.time())
        if not now - 30 * 86400 < data["authorizedAt"] <= now + 300:
            raise ValueError
        return external, data["authorizedAt"] + 30 * 86400
    return "", 0


@device_api
def put(request, device, member, scope):
    raw = request.read(LIMIT + 1)
    rev = int(request.headers["X-Revision"])
    identity, expiry = validate(raw, member, scope)
    replica = Replica.objects.get(hub__user_id=device.user_id, member=member)
    packet = protect(scope, context(replica, scope, identity), raw)
    with transaction.atomic():
        if not live(device):
            return HttpResponse(status=401)
        if not Replica.objects.filter(pk=replica.pk, hub__user_id=device.user_id, member=member).exists():
            return HttpResponse(status=409)
        if scopes(device, [replica.pk]).get((replica.pk, scope)) != identity:
            return HttpResponse(status=403)
        row = Library.objects.filter(replica=replica, scope=scope).defer("packet").first()
        if (row.revision if row else 0) != rev:
            return HttpResponse(status=409)
        if row is None:
            row = Library(replica=replica, scope=scope)
        row.revision = rev + 1
        row.external_id = identity
        row.packet = packet
        if scope != "tracking":
            stamp = json.loads(raw).get("lastReadAt") or 0
            if type(stamp) is not int or not 0 <= stamp <= int(time.time()) + 300:
                raise ValueError
            row.video_read = stamp
        row.expires = expiry
        row.digest = hashlib.sha256(raw).hexdigest()
        row.save()
        return JsonResponse({"revision": row.revision})


urlpatterns = [
    path("index", index),
    path("get/<int:member>/<str:scope>", get),
    path("put/<int:member>/<str:scope>", put),
]
