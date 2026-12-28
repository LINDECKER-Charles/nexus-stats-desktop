"""Offline password validation and hashing, with no production key or database."""
import os

os.environ.update(
    NSD_HOST="localhost",
    NSD_SECRET_KEY="offline-only-" * 5,
    NSD_TOTP_KEY="00" * 32,
    NSD_TRUST_PROXY="0",
)
from .settings import *  # noqa: E402,F403

DATABASES["default"]["NAME"] = ":memory:"
