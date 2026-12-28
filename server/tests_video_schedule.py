import hashlib
import json
import os
import subprocess
from unittest.mock import patch

from django.test import TestCase
from django.utils import timezone

import library
import relay
import video_schedule as scheduler
from portal.models import Device, Library, SocialGrant
from tests_social import Fixtures, GOOGLE, IMPORT, CHANNEL, ROTATION


@patch.dict(os.environ, {"NSD_DATA_KEY": "32" * 32})
class FallbackTests(Fixtures, TestCase):
    def setup_video(self):
        self.replies(ROTATION, CHANNEL)
        self.assertEqual(self.call("import", IMPORT).status_code, 200)
        self.hub.preferences = library.protect("settings", self.hub.pk, b'{"unlisted":false}')
        self.hub.save()
        self.replica.packet = relay.seal(self.admin.pk, 42, b'{"account":{"memberId":42}}')
        self.replica.save()
        self.device = Device.objects.get(user=self.admin, social_access=True)
        self.device.library_seen = relay.now() - 150
        self.device.save()
        self.data = {**GOOGLE, "version": 1, "scope": "youtube", "externalId": "UCchannel",
                     "authorizedAt": relay.now() - 3000, "lastReadAt": relay.now() - 3000, "videos": []}
        del self.data["platform"]
        raw = json.dumps(self.data).encode()
        context = library.context(self.replica, "youtube", "UCchannel")
        self.row = Library.objects.create(replica=self.replica, scope="youtube", revision=2,
            expires=relay.now() + 3000, digest=hashlib.sha256(raw).hexdigest(),
            external_id="UCchannel", packet=library.protect("youtube", context, raw))
        self.raw = json.dumps({**self.data, "lastReadAt": relay.now(), "authorizedAt": relay.now()}).encode()

    def test_device_priority_then_stdin_only_and_single_reservation(self):
        self.setup_video()
        Device.objects.filter(pk=self.device.pk).update(library_seen=relay.now())
        self.assertFalse(scheduler.run_once())
        Device.objects.filter(pk=self.device.pk).update(library_seen=relay.now() - 150)
        def run(args, **kw):
            self.assertIsNone(scheduler.take())
            self.assertEqual(args, ["/usr/local/bin/video-collector"])
            self.assertEqual(kw["env"], {"TZ": "Europe/Paris"})
            data = json.loads(kw["input"])
            self.assertEqual(data["member"], 42)
            self.assertFalse(data["unlisted"])
            self.assertEqual(data["token"], ROTATION["access_token"])
            self.assertNotIn(ROTATION["refresh_token"].encode(), kw["input"])
            return subprocess.CompletedProcess(args, 0, self.raw)
        with patch("video_schedule.subprocess.run", side_effect=run):
            self.assertTrue(scheduler.run_once())
        self.row.refresh_from_db()
        self.assertEqual(self.row.revision, 3)
        self.assertEqual(scheduler.unpack(self.row), json.loads(self.raw))
        self.assertFalse(scheduler.run_once())

    def test_concurrent_update_revocation_and_removal_win(self):
        self.setup_video()
        first = scheduler.take()
        Library.objects.update(revision=3)
        scheduler.finish(*first, self.raw)
        self.row.refresh_from_db()
        self.assertEqual(scheduler.unpack(self.row), self.data)
        self.assertEqual(self.row.video_busy, 0)
        second = scheduler.take()
        Device.objects.filter(pk=self.device.pk).update(revoked_at=timezone.now())
        scheduler.finish(*second, self.raw)
        self.assertIsNone(scheduler.take())
        self.row.refresh_from_db()
        self.assertEqual(self.row.revision, 3)
        Device.objects.filter(pk=self.device.pk).update(revoked_at=None)
        third = scheduler.take()
        SocialGrant.objects.update(removed=True)
        scheduler.finish(*third, self.raw)
        self.assertIsNone(scheduler.take())
        self.row.refresh_from_db()
        self.assertEqual(self.row.revision, 3)

    def test_quota_and_errors_back_off_without_touching_data(self):
        self.setup_video()
        with patch("video_schedule.subprocess.run", return_value=subprocess.CompletedProcess([], 75, b"3600")):
            self.assertTrue(scheduler.run_once())
        self.row.refresh_from_db()
        self.assertGreater(self.row.video_retry, relay.now() + 3500)
        self.assertEqual(self.row.revision, 2)
        self.assertIsNone(scheduler.take())

    def test_skip_recent_snapshot_expired_grant_and_unapproved_device(self):
        self.setup_video()
        Library.objects.update(video_read=relay.now() - 100)
        self.assertIsNone(scheduler.take())
        Library.objects.update(video_read=0, expires=relay.now() - 1)
        self.assertIsNone(scheduler.take())
        Library.objects.update(expires=relay.now() + 600)
        Device.objects.update(social_access=False)
        self.assertIsNone(scheduler.take())
