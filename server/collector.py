"""One bounded worker, no public worker endpoint and no shared desktop credentials."""
import hashlib
import logging
import os
import subprocess
import tempfile
import time

os.environ.setdefault("DJANGO_SETTINGS_MODULE", "portal.settings")
import django

django.setup()

from django.contrib.sessions.models import Session
from django.db import close_old_connections, transaction
from django.utils import timezone

import library
import relay
from portal.models import Attempt, Device, Library, Pairing, Replica


@transaction.atomic
def take():
    at = relay.now()
    rows = (Replica.objects.select_related("hub", "hub__owner")
            .filter(hub__user__is_active=True, busy_until__lte=at, retry__lte=at)
            .defer("packet").order_by("last_sync", "pk"))
    for row in rows:
        hub = row.hub
        if not relay.due(row, hub.minutes, at) or relay.active(hub, at):
            continue
        if not Device.objects.filter(user_id=hub.user_id, revoked_at__isnull=True).exists():
            continue
        relay.reserve(row, 0, at)
        return row
    return None


def collect(row):
    # A single profile and its alert rules. No Django keys or OAuth authorizations.
    args = ["/usr/local/bin/nexus-collector", str(row.member), str(row.hub.minutes)]
    payload = relay.unseal(row.hub.user_id, row)
    tracking = Library.objects.filter(replica_id=row.pk, scope="tracking").first()
    if tracking:
        source = library.protect("tracking", library.context(row, "tracking", ""), tracking.packet, reading=True)
        args.append("--tracking")
        payload = payload.replace(b"\n", b" ") + b"\n" + source
    with tempfile.TemporaryDirectory() as work:
        result = subprocess.run(
            args, input=payload, stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL, env={"TZ": "Europe/Paris"}, cwd=work, timeout=260,
        )
        if result.returncode:
            return None, int(result.stdout) if result.returncode == 75 else 0
        if tracking:
            public, raw = result.stdout.split(b"\n", 1)
            library.validate(raw, row.member, "tracking")
            packet = library.protect("tracking", library.context(row, "tracking", ""), raw)
            row.tracking_update = (tracking.pk, tracking.revision, packet, hashlib.sha256(raw).hexdigest())
            return public, 0
        return result.stdout, 0


def finish(row, raw, retry=0):
    if raw:
        stamp, legacy = relay.validate_snapshot(raw, row.member)
        packet = relay.seal(row.hub.user_id, row.member, raw)
    with transaction.atomic():
        current = Replica.objects.filter(pk=row.pk, revision=row.revision).first()
        if not current or not relay.matches(current, 0, row.job):
            return
        if not raw or stamp <= current.last_sync:
            relay.failed(current, retry)
        else:
            update = getattr(row, "tracking_update", None)
            if update:
                pk, rev, data, digest = update
                if not Library.objects.filter(pk=pk, replica_id=row.pk, scope="tracking", revision=rev).update(
                        revision=rev + 1, packet=data, digest=digest):
                    # Retry with the new rules instead of discarding a concurrent edit.
                    relay.failed(current)
                    return
            relay.write(current, raw, stamp, packet, legacy)


def run_once():
    row = take()
    if not row:
        return False
    try:
        raw, retry = collect(row)
        finish(row, raw, retry)
    except Exception:
        logging.warning("Nexus collection failed; retry scheduled")
        finish(row, None)
    return True


def main():
    clean_at = 0
    while True:
        try:
            close_old_connections()
            if time.monotonic() >= clean_at:
                now = timezone.now()
                Session.objects.filter(expire_date__lt=now).delete()
                Attempt.objects.filter(expires_at__lt=now).delete()
                Pairing.objects.filter(expires_at__lt=now).delete()
                Library.objects.filter(expires__gt=0, expires__lte=relay.now()).delete()
                clean_at = time.monotonic() + 3600
            time.sleep(2 if run_once() else 15)
        except Exception:
            logging.error("Collector unavailable; retry in 30 seconds")
            time.sleep(30)


if __name__ == "__main__":
    main()
