"""Read the sealed configuration from a mounted file. Never put secrets in Compose."""
import json
import os
import sys
from pathlib import Path

from cryptography.hazmat.primitives.ciphers.aead import AESGCM

os.umask(0o077)
os.environ["DJANGO_SETTINGS_MODULE"] = "portal.settings"


def configure():
    directory = Path("/run/nsd")
    key = bytes.fromhex((directory / "key").read_text().strip())
    sealed = (directory / "sealed").read_bytes()
    plain = AESGCM(key).decrypt(sealed[:12], sealed[12:], b"nexus-stats-v1")
    data = json.loads(plain)
    for name in ("NSD_SECRET_KEY", "NSD_TOTP_KEY", "NSD_DATA_KEY"):
        os.environ[name] = data[name]
    return data


def prepare(data):
    import django
    from django.core.management import call_command
    django.setup()
    call_command("migrate", interactive=False, verbosity=0)
    if "NSD_ADMIN_HASH" in data:
        os.environ["NSD_ADMIN_USERNAME"] = data["NSD_ADMIN_USERNAME"]
        os.environ["NSD_ADMIN_HASH"] = data["NSD_ADMIN_HASH"]
        call_command("bootstrap_admin")
        del os.environ["NSD_ADMIN_USERNAME"], os.environ["NSD_ADMIN_HASH"]


if __name__ == "__main__":
    config = configure()
    if sys.argv[1:] == ["worker"]:
        os.execvp("python", ["python", "collector.py"])
    for field in ("NSD_SOCIAL_KEY", "NSD_YOUTUBE_CLIENT_ID", "NSD_YOUTUBE_CLIENT_SECRET",
                  "NSD_TIKTOK_CLIENT_KEY", "NSD_TIKTOK_CLIENT_SECRET"):
        if field in config:
            os.environ[field] = config[field]
    prepare(config)
    os.execvp("gunicorn", [
        "gunicorn", "--workers=1", "--threads=3", "--timeout=90", "--bind=0.0.0.0:8000",
        "--worker-tmp-dir=/tmp", "--limit-request-fields=64", "portal.wsgi:application",
    ])
