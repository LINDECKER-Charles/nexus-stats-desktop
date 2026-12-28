import json
import os
from unittest.mock import patch

from django.contrib.auth.models import User
from django.test import TestCase

import collector
import relay
from portal.devices import digest
from portal.models import Device, Hub, Replica


@patch.dict(os.environ, {"NSD_DATA_KEY": "42" * 32})
class RelayTests(TestCase):
    def setUp(self):
        self.user = User.objects.create_user(username="one")
        other = User.objects.create_user(username="two")
        for letter, user in (("a", self.user), ("b", self.user), ("c", other)):
            Device.objects.create(user=user, token_hash=digest(letter * 43), name=letter)
        self.clock = patch("relay.now", return_value=2000000000)
        self.now = self.clock.start()
        self.addCleanup(self.clock.stop)

    def call(self, pc, route, data=None, **headers):
        return self.client.post("/api/sync/" + route, data=json.dumps(data or {}),
                                content_type="application/json",
                                HTTP_AUTHORIZATION="Bearer " + pc * 43, **headers)

    def pulse(self, pc="a", minutes=30, previous=None):
        return self.call(pc, "pulse", {"minutes": minutes, "previous": previous}).json()

    def start(self):
        self.pulse()
        self.raw = {"account": {"memberId": 42, "name": "example"}, "lastSyncAt": 1, "version": 1}
        self.assertEqual(self.call("a", "put/42", self.raw, HTTP_X_REVISION="0").status_code, 200)
        return self.pulse()

    def test_only_one_owner_and_only_one_job(self):
        pulse = self.start()
        self.assertEqual(pulse["role"], "leader")
        self.assertEqual(self.pulse("b")["role"], "follower")
        trial = {"revision": 1, "epoch": pulse["epoch"]}
        self.assertEqual(self.call("b", "claim/42", trial).status_code, 409)
        self.assertEqual(self.call("a", "claim/42", trial).status_code, 200)
        self.assertEqual(self.call("a", "claim/42", trial).status_code, 409)
        self.now.return_value += relay.LEASE + 1
        self.assertEqual(self.pulse("b")["role"], "leader")
        self.assertFalse(self.pulse("b")["profiles"][0]["due"])
        self.assertEqual(self.call("a", "claim/42", trial).status_code, 409)

    def test_fallback_then_immediate_return_without_duplicate(self):
        self.start()
        self.assertIsNone(collector.take())
        self.now.return_value += relay.LEASE + 1
        job = collector.take()
        self.assertIsNotNone(job)
        self.assertIsNone(collector.take())
        self.assertEqual(self.pulse("b")["role"], "server")
        self.raw["lastSyncAt"] = self.now.return_value
        collector.finish(job, json.dumps(self.raw).encode())
        pulse = self.pulse("b")
        self.assertEqual(pulse["role"], "leader")
        self.assertFalse(pulse["profiles"][0]["due"])
        self.assertEqual(pulse["profiles"][0]["revision"], 2)
        self.assertEqual(self.call("a", "get/42", {"revision": 2}).json(), self.raw)
        self.now.return_value += 1799
        self.assertIsNone(collector.take())
        self.now.return_value += 1
        self.assertIsNotNone(collector.take())

    def test_late_worker_cannot_overwrite_and_retry_is_delayed(self):
        self.start()
        self.now.return_value += relay.LEASE + 1
        old = collector.take()
        self.now.return_value += relay.JOB + 1
        current = collector.take()
        collector.finish(old, json.dumps(dict(self.raw, lastSyncAt=4)).encode())
        self.assertEqual(Replica.objects.get().revision, 1)
        collector.finish(current, None, 650)
        self.now.return_value += 600
        self.assertIsNone(collector.take())
        self.now.return_value += 50
        self.assertIsNotNone(collector.take())

    def test_isolation_encryption_revoke_and_purge(self):
        self.start()
        self.assertNotIn(b"example", Replica.objects.get().packet)
        self.assertFalse(self.pulse("c")["profiles"])
        self.assertEqual(self.call("c", "get/42", {"revision": 1}).status_code, 409)
        self.assertEqual(self.call("c", "remove/42", {"revision": 1}).status_code, 409)
        self.assertEqual(self.call("a", "disconnect").status_code, 204)
        self.assertEqual(self.call("a", "pulse").status_code, 401)
        self.assertEqual(self.pulse("b")["role"], "leader")
        self.call("b", "disconnect")
        self.assertIsNone(collector.take())
        relay.purge(self.user.pk)
        self.assertFalse(Replica.objects.exists())
        self.assertTrue(Hub.objects.exists())

    def test_old_interval_cannot_overwrite_new_setting(self):
        self.start()
        self.assertEqual(self.pulse("b", 15, None)["minutes"], 30)
        self.assertEqual(self.pulse("b", 60, 30)["minutes"], 60)
        self.assertEqual(self.pulse("a", 30, 30)["minutes"], 60)
        self.assertEqual(self.call("a", "pulse", {"minutes": 1}).status_code, 400)
        self.assertEqual(self.call("a", "put/43", self.raw, HTTP_X_REVISION="0").status_code, 400)
        self.assertEqual(self.call("a", "put/42", self.raw, HTTP_X_REVISION="0").status_code, 409)
