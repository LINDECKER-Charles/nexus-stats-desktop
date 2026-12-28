"""Isolated test settings. Never load a provisioned account or its keys."""
import os

os.environ.update(
    NSD_HOST="testserver",
    NSD_SECRET_KEY="test-only-" * 8,
    NSD_TOTP_KEY="00" * 32,
    NSD_TRUST_PROXY="0",
)
os.environ.pop("NSD_ADMIN_PASSWORD", None)
os.environ.pop("NSD_ADMIN_USERNAME", None)

from .settings import *  # noqa: E402,F403

DATABASES["default"]["NAME"] = ":memory:"
SECURE_SSL_REDIRECT = False
PASSWORD_HASHERS = ["django.contrib.auth.hashers.MD5PasswordHasher"]
