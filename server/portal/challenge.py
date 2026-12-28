import re
import time

import pyotp
import segno
from django.conf import settings
from django.contrib.auth import login
from django.contrib.auth.models import User
from django.db import transaction
from django.middleware.csrf import rotate_token
from django.utils.crypto import constant_time_compare
from pyotp.exceptions import OTPVerificationError

from .models import Authenticator


def begin(request, user):
    request.session.flush()
    request.session.set_expiry(300)
    rotate_token(request)
    challenge = {
        "user": user.pk,
        "proof": user.get_session_auth_hash(),
        "expires": time.time() + 300,
    }
    # Keep enrollment per-session. A competing login must never see this QR code.
    if not Authenticator.objects.filter(user=user).exists():
        challenge["enroll"] = settings.TOTP_CIPHER.encrypt(pyotp.random_base32().encode()).decode()
    request.session["challenge"] = challenge


def pending_user(request):
    challenge = request.session.get("challenge")
    if not challenge:
        return None
    if challenge["expires"] > time.time():
        user = User.objects.filter(pk=challenge["user"], is_active=True).first()
        if user and constant_time_compare(challenge["proof"], user.get_session_auth_hash()):
            if "enroll" not in challenge or not Authenticator.objects.filter(user=user).exists():
                return user
    request.session.flush()
    return None


def _totp(ciphertext):
    return pyotp.TOTP(settings.TOTP_CIPHER.decrypt(ciphertext.encode()).decode())


def enrollment(request, user):
    ciphertext = request.session["challenge"].get("enroll")
    if not ciphertext:
        return {}
    totp = _totp(ciphertext)
    uri = totp.provisioning_uri(name=user.username, issuer_name="Nexus Stats Desktop")
    return {"qr": segno.make_qr(uri).png_data_uri(scale=5), "manual_key": totp.secret}


@transaction.atomic
def verify(request, code):
    user = pending_user(request)
    if not user or not re.fullmatch(r"[0-9]{6}", code):
        return False
    ciphertext = request.session["challenge"].get("enroll")
    if not ciphertext:
        auth = Authenticator.objects.filter(user=user).first()
        if not auth:
            return False
        ciphertext = auth.ciphertext
    try:
        counter = _totp(ciphertext).verify_and_get_timecode(code, valid_window=1)
    except OTPVerificationError:
        return False
    if "enroll" in request.session["challenge"]:
        Authenticator.objects.create(user=user, ciphertext=ciphertext, last_counter=counter)
    elif not Authenticator.objects.filter(user=user, last_counter__lt=counter).update(last_counter=counter):
        return False

    request.session.flush()
    login(request, user)
    return True
