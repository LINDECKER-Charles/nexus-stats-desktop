import ipaddress
from datetime import timedelta

from django.conf import settings
from django.contrib.sessions.models import Session
from django.db import transaction
from django.utils import timezone
from django.utils.crypto import salted_hmac

from .models import Attempt


def response_headers(get_response):
    def middleware(request):
        response = get_response(request)
        response["Content-Security-Policy"] = (
            "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; "
            "form-action 'self'; frame-ancestors 'none'; base-uri 'none'"
        )
        response["Cache-Control"] = "no-store"
        response["Permissions-Policy"] = "camera=(), microphone=(), geolocation=()"
        return response

    return middleware


def _peer(request):
    address = request.META.get("REMOTE_ADDR", "")
    if settings.TRUST_PROXY:
        address = request.headers.get("X-Real-IP", address)
    try:
        ip = ipaddress.ip_address(address)
        return str(ipaddress.ip_network((ip, 64), strict=False)) if ip.version == 6 else str(ip)
    except ValueError:
        return "unknown"


@transaction.atomic
def allowed(request, action, account=None):
    """Reserve attempts before verification. IMMEDIATE serializes concurrent writers."""
    now = timezone.now()
    Attempt.objects.filter(expires_at__lte=now).delete()
    if action == "password":
        Session.objects.filter(expire_date__lte=now).delete()
    checks = [("ip", _peer(request), 30)]
    if account is not None:
        checks.append(("account", str(account), 8))
    for scope, value, limit in checks:
        key = salted_hmac(f"{action}:{scope}", value, algorithm="sha256").hexdigest()
        attempt, _ = Attempt.objects.get_or_create(
            key=key, defaults={"expires_at": now + timedelta(minutes=10)}
        )
        if attempt.count >= limit:
            return False
        attempt.count += 1
        attempt.save(update_fields=["count"])
    return True
