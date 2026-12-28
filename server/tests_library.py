import os
import time
from unittest.mock import patch

from django.contrib.auth.models import User
from django.test import TestCase

from portal.devices import digest
from portal.models import Device, Hub, Library, Replica, SocialGrant

OPTIONS = {"language": "fr", "digest": False, "digestTime": "19:40", "notifications": True, "unlisted": True}


@patch.dict(os.environ, {"NSD_DATA_KEY": "42" * 32, "NSD_SOCIAL_KEY": "21" * 32})
class LibraryTests(TestCase):
    def setUp(self):
        admin = User.objects.create_user(username="example", email="test@example.org", is_superuser=True)
        other = User.objects.create_user(username="second", email="second@example.org")
        for letter in "abcd":
            Device.objects.create(user=other if letter == "d" else admin, token_hash=digest(letter * 43),
                                  name=letter, social_access=letter in "ab")
        self.hub = Hub.objects.create(user=admin, minutes=30)
        Hub.objects.create(user=other, minutes=30)
        self.replica = Replica.objects.create(hub=self.hub, member=42, packet=b"fixture", digest="abc")
        self.social = SocialGrant.objects.create(replica=self.replica, platform="youtube", external_id="channel", encrypted=b"active")
        self.raw = {"member": 42, "scope": "youtube", "externalId": "channel", "version": 1,
                    "authorizedAt": int(time.time()), "videos": [{"title": "test video", "views": 123}]}

    def call(self, pc, action, data, revision=0):
        return self.client.post("/api/sync/library/" + action, data, content_type="application/json",
                                HTTP_AUTHORIZATION="Bearer " + pc * 43, HTTP_X_REVISION=str(revision))

    def index(self, pc, settings=OPTIONS, previous=None):
        return self.call(pc, "index", {"settings": settings, "previous": previous}).json()

    def test_device_status_collection_and_per_field_settings(self):
        first = self.index("a")
        self.assertTrue(first["collectVideos"])
        self.assertEqual(first["account"]["devices"], 3)
        self.assertEqual(first["account"]["email"], "test@example.org")
        second = self.index("b", {**OPTIONS, "language": "en"})
        self.assertEqual(second["settings"], OPTIONS)
        self.assertFalse(second["collectVideos"])
        self.index("b", {**OPTIONS, "language": "en"}, OPTIONS)
        self.assertEqual(self.index("a", {**OPTIONS, "digest": True}, OPTIONS)["settings"],
                         {**OPTIONS, "language": "en", "digest": True})
        self.assertEqual([x["scope"] for x in self.index("c")["entries"]], ["tracking"])
        self.assertEqual(self.index("d")["entries"], [])
        self.assertEqual(self.call("c", "index", {"settings": {**OPTIONS, "digestTime": "41:00"}}).status_code, 400)

    def test_only_approved_devices_can_sync_this_channel(self):
        self.assertEqual(self.call("a", "put/42/youtube", self.raw).status_code, 200)
        self.assertEqual(self.call("b", "get/42/youtube", {"revision": 1}).json(), self.raw)
        for pc, status in [("c", 403), ("d", 409)]:
            self.assertEqual(self.call(pc, "get/42/youtube", {"revision": 1}).status_code, status)
        self.assertEqual(self.call("b", "put/42/youtube", self.raw).status_code, 409)
        self.assertEqual(self.call("b", "put/42/youtube", {**self.raw, "externalId":"wrong"}, 1).status_code, 403)
        self.assertNotIn(b"test video", bytes(Library.objects.get().packet))
        self.social.removed = True
        self.social.save()
        self.assertEqual(self.call("a", "get/42/youtube", {"revision": 1}).status_code, 403)

    def test_invalid_or_expired_and_purge(self):
        self.assertEqual(self.call("a", "put/42/youtube", {**self.raw, "authorizedAt": 1}).status_code, 400)
        self.assertEqual(self.call("a", "put/42/youtube", {**self.raw, "member": 1}).status_code, 400)
        data = {"version":1,"member":42,"scope":"tracking","posts":[]}
        self.assertEqual(self.call("a", "put/42/tracking", data).status_code, 200)
        self.assertEqual(self.call("c", "get/42/tracking", {"revision":1}).json(), data)
        self.hub.delete()
        self.assertFalse(Library.objects.exists())
