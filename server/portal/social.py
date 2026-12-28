"""Admin-only shared OAuth grants, scoped to one synchronized profile."""
import hashlib
import json
import os
import re
import threading
import time
from contextlib import nullcontext

from cryptography.exceptions import InvalidTag
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
from django.db import transaction
from django.http import JsonResponse
from django.urls import path
from django.views.decorators.debug import sensitive_variables
from django.views.decorators.http import require_POST

from . import social_provider as provider
from .devices import require_device
from .models import Device, Library, Replica, SocialGrant
from .social_provider import Failure

# Gunicorn runs one process with multiple threads. Never hold a SQLite transaction
# during a network call. The same lock also serializes remove/replace with refresh.
_LOCKS = tuple(threading.Lock() for _ in range(64))
# Serialize cross-profile changes during the last-user check for revocation.
_CHANGES = {platform: threading.Lock() for platform in provider.SCOPES}


def permitted(device):
    return Device.objects.filter(
        pk=device.pk, user_id=device.user_id, user__is_active=True,
        user__is_superuser=True, social_access=True, revoked_at__isnull=True,
    ).exists()


def status(device, clients):
    if not permitted(device) or not any(clients.values()) or not configured():
        return {"enabled": False, "clients": {}, "grants": []}
    grants = []
    rows = SocialGrant.objects.filter(replica__hub__user_id=device.user_id).select_related("replica")
    for row in rows.order_by("replica__member", "platform"):
        if not row.removed and not row.encrypted:
            continue
        entry = {"member": row.replica.member, "platform": row.platform, "externalId": row.external_id}
        if row.removed:
            entry["removed"] = True
        grants.append(entry)
    return {"enabled": True, "clients": clients, "grants": grants}


def configured():
    return bool(re.fullmatch(r"[a-fA-F0-9]{64}", os.environ.get("NSD_SOCIAL_KEY", "")))


def _context(row, field):
    # Prevent moving an encrypted authorization to another account, profile, or provider.
    return f"social-v1/{row.replica_id}/{row.platform}/{field}/{row.external_id}".encode()


@sensitive_variables()
def seal(row, field, value):
    nonce = os.urandom(12)
    cipher = AESGCM(bytes.fromhex(os.environ["NSD_SOCIAL_KEY"]))
    return nonce + cipher.encrypt(nonce, json.dumps(value).encode(), _context(row, field))


@sensitive_variables()
def unseal(row, field):
    packet = getattr(row, field)
    cipher = AESGCM(bytes.fromhex(os.environ["NSD_SOCIAL_KEY"]))
    try:
        return json.loads(cipher.decrypt(packet[:12], packet[12:], _context(row, field)))
    except (InvalidTag, ValueError):
        raise Failure(503) from None


def _save(device, row, *, rotating=False):
    with transaction.atomic():
        if not Replica.objects.filter(pk=row.replica_id, hub__user_id=device.user_id).exists():
            raise Failure(404)
        authorized = permitted(device)
        if authorized or rotating:
            # Even if the requesting PC was revoked during a refresh, keep the rotated
            # credential for the other PCs, without returning anything to this one.
            if row.removed or row.encrypted:
                library = Library.objects.filter(replica_id=row.replica_id, scope=row.platform)
                if not row.removed:
                    library = library.exclude(external_id=row.external_id)
                library.delete()
            row.save()
    if not authorized:
        raise Failure(403)


def _access(tokens):
    remaining = tokens["expires"] - int(time.time())
    if remaining <= 0:
        raise Failure(503)
    return {"accessToken": tokens["access"], "expiresIn": remaining}


@sensitive_variables()
def _refresh(device, row, client, refused):
    if row.removed or not row.encrypted:
        raise Failure(404)
    if refused is not None and not provider.valid(refused):
        raise Failure(400)
    tokens = unseal(row, "encrypted")
    if tokens["client"] != client:
        raise Failure(403)
    if tokens["cache_until"] <= time.time() or tokens["access"] == refused:
        tokens = provider.token(row.platform, client, {
            "grant_type": "refresh_token", "refresh_token": tokens["refresh"],
        })
        row.encrypted = seal(row, "encrypted", tokens)
        _save(device, row, rotating=True)
    return _access(tokens)


@sensitive_variables()
def _authorize(device, row, client, data, exchange):
    if exchange:
        fields = provider.authorization_fields(row.platform, data)
        expected = None
    else:
        if data.get("clientId") != client:
            raise Failure(403)
        if type(data.get("replace", False)) is not bool:
            raise Failure(400)
        if (row.encrypted or row.removed) and not data.get("replace"):
            raise Failure(409)
        expected, refresh = data.get("externalId"), data.get("refreshToken")
        if not provider.valid(expected, 256) or not provider.valid(refresh):
            raise Failure(400)
        fields = {"grant_type": "refresh_token", "refresh_token": refresh}

    # Persist a possible rotation before calling the identity API. A transient failure
    # can be retried with the same original import/code, never with an unrelated one.
    fingerprint = hashlib.sha256(json.dumps([client, expected, fields], sort_keys=True).encode()).hexdigest()
    pending = unseal(row, "pending") if row.pending else {}
    if pending.get("fingerprint") == fingerprint:
        tokens = pending["tokens"]
    else:
        tokens = None
    if not tokens or tokens["expires"] <= time.time() + 10:
        if tokens:
            fields = {"grant_type": "refresh_token", "refresh_token": tokens["refresh"]}
        tokens = provider.token(row.platform, client, fields)
        row.pending = seal(row, "pending", {"fingerprint": fingerprint, "tokens": tokens})
        _save(device, row)
    external_id = provider.identity(row.platform, tokens["access"])
    if expected is not None and external_id != expected:
        row.pending = b""
        _save(device, row)
        raise Failure(403)
    row.external_id = external_id
    row.encrypted = seal(row, "encrypted", tokens)
    row.pending = b""
    row.removed = False
    _save(device, row)
    return _access(tokens) if exchange else {"ok": True}


@sensitive_variables()
def _remove(device, row, client):
    # A provider revocation can affect every grant for this identity. Only
    # revoke when this is its last association across all server profiles.
    tokens = None
    if row.encrypted and client and configured():
        shared = SocialGrant.objects.filter(
            platform=row.platform, external_id=row.external_id, removed=False
        ).exclude(pk=row.pk).exists()
        if not shared:
            try:
                tokens = unseal(row, "encrypted")
            except Failure:
                # A lost encryption key must not prevent deleting local credentials.
                pass
    row.encrypted = row.pending = b""
    row.external_id = ""
    row.removed = True
    _save(device, row)
    # Once deleted, even a provider outage cannot restore access via the broker.
    if tokens and tokens["client"] == client:
        provider.revoke(row.platform, tokens)
    return {"ok": True}


@sensitive_variables()
def dispatch(device, action, data):
    if not isinstance(data, dict):
        raise Failure(400)
    clients = provider.clients()
    if action == "status":
        return status(device, clients)
    if not permitted(device):
        raise Failure(403)
    member, platform = data.get("member"), data.get("platform")
    if type(member) is not int or not 1 <= member <= 4294967295 or platform not in ("youtube", "tiktok"):
        raise Failure(400)
    client = clients[platform]
    if action != "remove" and (not client or not configured()):
        raise Failure(503)
    lock = _LOCKS[hash((device.user_id, member, platform)) % len(_LOCKS)]
    with lock, (_CHANGES[platform] if action != "token" else nullcontext()):
        if not permitted(device):
            raise Failure(403)
        replica = Replica.objects.filter(hub__user_id=device.user_id, member=member).first()
        if not replica:
            raise Failure(404)
        row = SocialGrant.objects.filter(replica=replica, platform=platform).first()
        if not row:
            row = SocialGrant(replica=replica, platform=platform)
        if action == "remove":
            return _remove(device, row, client)
        if action == "token":
            return _refresh(device, row, client, data.get("refused"))
        return _authorize(device, row, client, data, action == "exchange")


@require_device
@require_POST
@sensitive_variables()
def endpoint(request, action):
    if request.content_type != "application/json":
        return JsonResponse({"error": "expected_json"}, status=415)
    try:
        raw = request.read(32769)
        if len(raw) > 32768:
            raise Failure(400)
        data = json.loads(raw.decode("utf-8"))
        return JsonResponse(dispatch(request.device, action, data))
    except (ValueError, RecursionError):
        return JsonResponse({"error": "invalid_request"}, status=400)
    except Failure as error:
        return JsonResponse({"error": "social_request_failed"}, status=error.status)


urlpatterns = [
    path(action, endpoint, {"action": action})
    for action in ("status", "import", "token", "remove", "exchange")
]
