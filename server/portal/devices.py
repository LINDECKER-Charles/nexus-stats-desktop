import hashlib
import json
import re
import secrets
from datetime import timedelta
from functools import wraps

from django.db import transaction
from django.http import JsonResponse
from django.utils import timezone
from django.views.decorators.csrf import csrf_exempt
from django.views.decorators.http import require_POST

from .models import Device, Pairing
from .security import allowed


def digest(value):
    return hashlib.sha256(value.encode("ascii")).hexdigest()


def require_device(view):
    """Device-only API. Cookies never grant access to this endpoint."""
    @csrf_exempt
    @wraps(view)
    def authenticated(request, *args, **kwargs):
        match = re.fullmatch(r"Bearer ([a-zA-Z0-9_-]{43})", request.headers.get("Authorization", ""))
        if match:
            device = Device.objects.select_related("user").filter(
                token_hash=digest(match[1]), revoked_at__isnull=True, user__is_active=True
            ).first()
            if device:
                request.device = device
                return view(request, *args, **kwargs)
        return JsonResponse({"error": "unauthorized"}, status=401, headers={"WWW-Authenticate": "Bearer"})

    return authenticated


def issue_code(user, name, *, social_access=False):
    code = secrets.token_urlsafe(24)
    Pairing.objects.update_or_create(
        user=user,
        defaults={
            "name": name,
            "social_access": user.is_superuser and social_access,
            "code_hash": digest(code),
            "expires_at": timezone.now() + timedelta(minutes=5),
        },
    )
    return code


@csrf_exempt
@require_POST
def pair(request):
    if not allowed(request, "pair"):
        return JsonResponse({"error": "rate_limited"}, status=429)
    if request.content_type != "application/json":
        return JsonResponse({"error": "expected_json"}, status=415)
    try:
        raw = request.read(1025)
        if len(raw) > 1024:
            raise ValueError
        data = json.loads(raw.decode("utf-8"))
        code = data.get("code") if isinstance(data, dict) else None
        if not isinstance(code, str) or not re.fullmatch(r"[a-zA-Z0-9_-]{32}", code):
            raise ValueError
    except (ValueError, RecursionError):
        return JsonResponse({"error": "invalid_code"}, status=400)

    with transaction.atomic():
        pairing = Pairing.objects.filter(
            code_hash=digest(code), expires_at__gt=timezone.now(), user__is_active=True
        ).first()
        if not pairing:
            return JsonResponse({"error": "invalid_code"}, status=401)
        token = secrets.token_urlsafe(32)
        Device.objects.create(
            user_id=pairing.user_id,
            name=pairing.name,
            token_hash=digest(token),
            social_access=pairing.social_access and pairing.user.is_superuser,
        )
        pairing.delete()
    return JsonResponse({"token": token})
