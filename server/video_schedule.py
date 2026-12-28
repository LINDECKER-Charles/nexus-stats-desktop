"""A single background reader in the broker process, sharing its OAuth rotation locks."""
import hashlib
import json
import logging
import os
import subprocess
import tempfile
import threading
import time

from django.db import close_old_connections, transaction
from django.views.decorators.debug import sensitive_variables


def post_worker_init(worker):
    # Gunicorn initializes Django before running this hook. The broker uses one threaded worker.
    from portal import social
    if social.configured():
        threading.Thread(target=loop, args=(worker,), daemon=True, name="video-schedule").start()


def loop(worker):
    while worker.alive:
        delay = 15
        try:
            close_old_connections()
            if run_once():
                delay = 2
        except Exception:
            logging.warning("Video scheduling deferred")
            delay = 30
        finally:
            close_old_connections()
        time.sleep(delay)


def eligible(hub, at):
    import relay
    from portal.models import Device

    devices = Device.objects.filter(user_id=hub.user_id, social_access=True, revoked_at__isnull=True,
                                    user__is_superuser=True, user__is_active=True)
    if devices.filter(library_seen__gt=at - relay.LEASE).exists():
        return None
    if relay.active(hub, at) and hub.owner.social_access:
        return None
    # Require a prior library sync. A device paired for Nexus alone never authorizes video reads.
    return devices.filter(library_seen__gt=0).order_by("-library_seen").first()


@transaction.atomic
def take():
    import relay
    from portal.models import Library, SocialGrant

    at = relay.now()
    rows = (Library.objects.filter(scope__in=["youtube", "tiktok"], expires__gt=at,
                                   video_busy__lte=at, video_retry__lte=at)
            .select_related("replica__hub__owner").defer("packet", "replica__packet")
            .order_by("video_read", "pk"))
    for row in rows:
        hub = row.replica.hub
        if row.video_read + 60 * hub.minutes > at:
            continue
        device = eligible(hub, at)
        if not device or not SocialGrant.objects.filter(
                replica_id=row.replica_id, platform=row.scope, external_id=row.external_id,
                removed=False).exclude(encrypted=b"").exists():
            continue
        row.video_busy = at + relay.JOB
        row.save(update_fields=["video_busy"])
        return row, device
    return None


def unpack(row):
    import library

    raw = library.protect(row.scope, library.context(row.replica, row.scope, row.external_id),
                          row.packet, reading=True)
    if hashlib.sha256(raw).hexdigest() != row.digest:
        raise ValueError
    return json.loads(raw)


@sensitive_variables()
def collect(row, device):
    import library
    import relay
    from portal import social
    from portal.models import Library

    replica = row.replica
    hub = replica.hub
    previous = unpack(row)
    stamp = previous.get("lastReadAt") or 0
    # Existing rows may predate video_read. Avoid reading them twice during an upgrade.
    if stamp + 60 * hub.minutes > relay.now():
        return None, stamp + 60 * hub.minutes - relay.now()
    settings = json.loads(library.protect("settings", hub.pk, hub.preferences, reading=True))
    tracking = Library.objects.filter(replica=replica, scope="tracking").first()
    data = {"member": replica.member, "platform": row.scope, "unlisted": settings["unlisted"],
            "library": previous, "nexus": json.loads(relay.unseal(device.user_id, replica)),
            "tracking": unpack(tracking) if tracking else None}
    hub.refresh_from_db()
    if not eligible(hub, relay.now()):
        return None, 0
    grant = social.dispatch(device, "token", {"member": replica.member, "platform": row.scope})
    # Never pass client secrets, refresh tokens or web process configuration to the reader.
    data["token"] = grant["accessToken"]
    with tempfile.TemporaryDirectory() as work:
        result = subprocess.run(
            ["/usr/local/bin/video-collector"], env={"TZ": "Europe/Paris"}, cwd=work,
            input=json.dumps(data, ensure_ascii=False).encode(), timeout=240,
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
        )
    if result.returncode == 75 and result.stdout.strip().isdigit():
        return None, min(86400, max(120, int(result.stdout)))
    if result.returncode:
        return None, 600
    return result.stdout, 0


def finish(row, device, raw, retry=0):
    import library
    import relay
    from portal import social
    from portal.models import Library, SocialGrant

    if raw:
        identity, expiry = library.validate(raw, row.replica.member, row.scope)
        stamp = json.loads(raw)["lastReadAt"]
        if identity != row.external_id or not row.video_read < stamp <= relay.now() + 300:
            raise ValueError
        packet = library.protect(row.scope, library.context(row.replica, row.scope, identity), raw)
    with transaction.atomic():
        current = Library.objects.filter(pk=row.pk, video_busy=row.video_busy)
        updated = current.filter(revision=row.revision, external_id=row.external_id,
                                 expires__gt=relay.now(), video_busy__gt=relay.now())
        if raw and social.permitted(device) and SocialGrant.objects.filter(
                replica__hub__user_id=device.user_id, replica_id=row.replica_id, platform=row.scope,
                external_id=row.external_id, removed=False).exclude(encrypted=b"").exists():
            updated.update(revision=row.revision + 1, packet=packet, expires=expiry,
                           digest=hashlib.sha256(raw).hexdigest(), video_read=stamp, video_retry=0)
        elif retry:
            updated.update(video_retry=relay.now() + retry)
        # A concurrent edit wins even if the device returned while the reader was running.
        current.update(video_busy=0)


def run_once():
    job = take()
    if not job:
        return False
    row, device = job
    try:
        raw, retry = collect(row, device)
        finish(row, device, raw, retry)
    except Exception:
        logging.warning("Video collection deferred")
        finish(row, device, None, 600)
    return True
