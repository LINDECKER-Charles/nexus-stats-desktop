import os

from django.contrib.auth.hashers import identify_hasher
from django.contrib.auth.models import User
from django.core.exceptions import ValidationError
from django.core.management.base import BaseCommand, CommandError
from django.db import transaction

from portal.accounts import admin_hash, normalize_email


class Command(BaseCommand):
    help = "Provision the initial administrator once. Never reset an existing account."

    @transaction.atomic
    def handle(self, *args, **options):
        if User.objects.filter(is_superuser=True).exists():
            return
        try:
            email = normalize_email(os.environ.get("NSD_ADMIN_USERNAME", ""))
            encoded = os.environ.get("NSD_ADMIN_HASH")
            if encoded:
                hasher = identify_hasher(encoded)
                if hasher.algorithm != "argon2" or hasher.must_update(encoded):
                    raise ValueError
            else:
                encoded = admin_hash(email, os.environ.get("NSD_ADMIN_PASSWORD", ""))
        except (ValueError, TypeError, ValidationError, AssertionError):
            raise CommandError("Invalid administrator credentials or Argon2 parameters.") from None
        if User.objects.filter(username=email).exists():
            raise CommandError("The administrator email is already in use.")
        User.objects.create(
            username=email, email=email, password=encoded, is_staff=True, is_superuser=True
        )
        self.stdout.write("Administrator provisioned. TOTP enrollment is required.")
