from django.conf import settings
from django.db import models


class Authenticator(models.Model):
    user = models.OneToOneField(settings.AUTH_USER_MODEL, on_delete=models.CASCADE)
    ciphertext = models.TextField()
    last_counter = models.BigIntegerField()


class Device(models.Model):
    user = models.ForeignKey(settings.AUTH_USER_MODEL, on_delete=models.CASCADE)
    token_hash = models.CharField(max_length=64, unique=True)
    name = models.CharField(max_length=64)
    library_seen = models.BigIntegerField(default=0)
    social_access = models.BooleanField(default=False)
    created_at = models.DateTimeField(auto_now_add=True)
    revoked_at = models.DateTimeField(null=True, blank=True)


class Pairing(models.Model):
    user = models.OneToOneField(settings.AUTH_USER_MODEL, on_delete=models.CASCADE)
    name = models.CharField(max_length=64)
    social_access = models.BooleanField(default=False)
    code_hash = models.CharField(max_length=64, unique=True)
    expires_at = models.DateTimeField()


class Attempt(models.Model):
    key = models.CharField(max_length=64, primary_key=True)
    count = models.PositiveIntegerField(default=0)
    expires_at = models.DateTimeField(db_index=True)


from relay_models import Hub, Replica  # noqa: E402,F401

class SocialGrant(models.Model):
    replica = models.ForeignKey(Replica, on_delete=models.CASCADE)
    platform = models.CharField(max_length=7, choices=[("youtube", "YouTube"), ("tiktok", "TikTok")])
    external_id = models.CharField(max_length=256, blank=True)
    encrypted = models.BinaryField(default=bytes)
    # A provider may rotate the refresh token before the identity lookup succeeds.
    pending = models.BinaryField(default=bytes)
    removed = models.BooleanField(default=False)

    class Meta:
        constraints = [
            models.UniqueConstraint(fields=["replica", "platform"], name="one_social_grant_per_profile"),
        ]


class Library(models.Model):
    replica = models.ForeignKey(Replica, on_delete=models.CASCADE)
    scope = models.CharField(max_length=8)
    external_id = models.CharField(max_length=256, blank=True)
    revision = models.PositiveBigIntegerField()
    digest = models.CharField(max_length=64)
    expires = models.BigIntegerField(default=0)
    packet = models.BinaryField()
    video_read = models.BigIntegerField(default=0)
    video_busy = models.BigIntegerField(default=0)
    video_retry = models.BigIntegerField(default=0)

    class Meta:
        unique_together = [("replica", "scope")]
