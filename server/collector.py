"""One bounded worker, no public worker endpoint and no shared desktop credentials."""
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
    # The executable receives only one public profile. No Django or server keys.
    with tempfile.TemporaryDirectory() as work:
        result = subprocess.run(
            ["/usr/local/bin/nexus-collector", str(row.member), str(row.hub.minutes)],
            input=relay.unseal(row.hub.user_id, row), stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL, env={"TZ": "Europe/Paris"}, cwd=work, timeout=260,
        )
        if result.returncode:
            return None, int(result.stdout) if result.returncode == 75 else 0
        return result.stdout, 0


def finish(row, raw, retry=0):
    if raw:
        stamp = relay.timestamp(raw, row.member)
        packet = relay.seal(row.hub.user_id, row.member, raw)
    with transaction.atomic():
        current = Replica.objects.filter(pk=row.pk, revision=row.revision).first()
        if not current or not relay.matches(current, 0, row.job):
            return
        if not raw or stamp <= current.last_sync:
            relay.failed(current, retry)
        else:
            relay.write(current, raw, stamp, packet)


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
