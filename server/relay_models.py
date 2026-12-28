"""One election per account. Each profile is independently versioned and fenced."""
from django.conf import settings
from django.db import models


class Hub(models.Model):
    user = models.OneToOneField(settings.AUTH_USER_MODEL, on_delete=models.CASCADE)
    preferences = models.BinaryField(default=bytes)
    minutes = models.PositiveIntegerField()
    owner = models.ForeignKey("portal.Device", null=True, on_delete=models.SET_NULL)
    expires = models.BigIntegerField(default=0)
    epoch = models.PositiveBigIntegerField(default=0)

    class Meta:
        app_label = "portal"


class Replica(models.Model):
    hub = models.ForeignKey(Hub, on_delete=models.CASCADE)
    member = models.PositiveBigIntegerField()
    revision = models.PositiveBigIntegerField(default=1)
    packet = models.BinaryField()
    digest = models.CharField(max_length=64)
    legacy_digest = models.CharField(max_length=64, default="")
    last_sync = models.BigIntegerField(default=0)
    retry = models.BigIntegerField(default=0)
    failures = models.PositiveIntegerField(default=0)
    busy_until = models.BigIntegerField(default=0)
    job = models.PositiveBigIntegerField(default=0)
    worker = models.BigIntegerField(default=0)

    class Meta:
        app_label = "portal"
        unique_together = [("hub", "member")]
