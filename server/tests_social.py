"""Offline OAuth broker tests. No provider or provisioned credentials are used."""
import json
import os
import threading
from concurrent.futures import ThreadPoolExecutor
from unittest.mock import patch
from urllib.parse import parse_qs

from django.contrib.auth.models import User
from django.db import connections
from django.test import Client, TestCase, TransactionTestCase
from django.utils import timezone

from portal import social, social_provider
from portal.devices import digest
from portal.models import Device, Hub, Pairing, Replica, SocialGrant

ENV = {
    "NSD_SOCIAL_KEY": "1a" * 32,
    "NSD_YOUTUBE_CLIENT_ID": "google-fixture",
    "NSD_YOUTUBE_CLIENT_SECRET": "google-private-fixture",
    "NSD_TIKTOK_CLIENT_KEY": "tiktok-fixture",
    "NSD_TIKTOK_CLIENT_SECRET": "tiktok-private-fixture",
}
GOOGLE = {"member": 42, "platform": "youtube"}
TIKTOK = {"member": 42, "platform": "tiktok"}
IMPORT = {**GOOGLE, "externalId": "UCchannel", "clientId": "google-fixture", "refreshToken": "first-refresh"}
IMPORT_TIKTOK = {**TIKTOK, "externalId": "union", "clientId": "tiktok-fixture", "refreshToken": "local-refresh"}
ANSWER = {"access_token": "temporary-access", "expires_in": 3600}
ROTATION = {**ANSWER, "refresh_token": "new-refresh"}
CHANNEL = {"items": [{"id": "UCchannel"}]}
PROFILE = {"data": {"user": {"union_id": "union", "open_id": "open"}}, "error": {"code": "ok"}}


class Fixtures:
    def setUp(self):
        super().setUp()
        env = patch.dict(os.environ, ENV)
        env.start()
        self.addCleanup(env.stop)
        self.admin = User.objects.create_user(username="a@example.org", is_superuser=True)
        self.user = User.objects.create_user(username="b@example.org")
        self.other = User.objects.create_user(username="c@example.org", is_superuser=True)
        for letter, owner in (("a", self.admin), ("b", self.user), ("c", self.other), ("d", self.admin)):
            Device.objects.create(
                user=owner, token_hash=digest(letter * 43), name=letter, social_access=letter != "d"
            )
        self.hub = Hub.objects.create(user=self.admin, minutes=30)
        self.replica = Replica.objects.create(hub=self.hub, member=42, packet=b"fixture", digest="fixture")
        # No test may reach the network. Individual tests supply realistic responses below.
        transport = patch("portal.social_provider.HTTPSConnection")
        self.https = transport.start()
        self.addCleanup(transport.stop)
        self.connection = self.https.return_value

    def call(self, action, data=None, pc="a"):
        return Client(enforce_csrf_checks=True).post(
            "/api/social/" + action, data={} if data is None else data,
            content_type="application/json", HTTP_AUTHORIZATION="Bearer " + pc * 43,
        )

    def replies(self, *answers):
        from unittest.mock import Mock

        responses = []
        for answer in answers:
            response = Mock(status=answer if type(answer) is int else 200)
            response.read.return_value = json.dumps(answer).encode()
            responses.append(response)
        self.connection.getresponse.side_effect = responses

    def form(self, call_index):
        return {key: values[0] for key, values in parse_qs(
            self.connection.request.call_args_list[call_index].args[2]
        ).items()}


class SocialTests(Fixtures, TestCase):
    def test_pairing_only_transfers_explicit_admin_permission(self):
        for user, checkbox, expected in ((self.admin, True, True), (self.admin, False, False), (self.user, True, False)):
            self.client.force_login(user)
            self.assertEqual(b'name="social_access" checked' in self.client.get("/").content, user.is_superuser)
            page = self.client.post("/pair", {"name": "PC", "social_access": "on" if checkbox else ""})
            self.assertEqual(Pairing.objects.get().social_access, expected)
            token = self.client.post("/api/pair", {"code": page.context["code"]}, content_type="application/json").json()["token"]
            self.assertEqual(Device.objects.get(token_hash=digest(token)).social_access, expected)

    def test_permission_and_account_isolation(self):
        self.replies(ANSWER, CHANNEL)
        self.assertEqual(self.call("import", IMPORT).json(), {"ok": True})
        for pc in ("b", "d"):
            self.assertEqual(self.call("status", pc=pc).json(), {"enabled": False, "clients": {}, "grants": []})
            for action in ("token", "import", "remove", "exchange"):
                self.assertEqual(self.call(action, IMPORT, pc).status_code, 403)
        self.assertEqual(self.call("status", pc="c").json()["grants"], [])
        self.assertEqual(self.call("token", GOOGLE, "c").status_code, 404)
        Device.objects.filter(name="a").update(revoked_at=timezone.now())
        self.assertEqual(self.call("status").status_code, 401)
        self.assertEqual(self.call("token", GOOGLE).status_code, 401)
        self.assertEqual(self.client.post("/api/social/status").status_code, 401)

    def test_google_import_identity_cache_and_client_binding(self):
        self.assertEqual(self.call("import", dict(IMPORT, clientId="other")).status_code, 403)
        self.assertEqual(self.call("import", dict(IMPORT, member=404)).status_code, 404)
        self.https.assert_not_called()
        self.replies(ANSWER, CHANNEL)
        self.assertEqual(self.call("import", IMPORT).json(), {"ok": True})
        self.assertEqual(self.https.call_args_list[0].args[0], "oauth2.googleapis.com")
        self.assertEqual(self.connection.request.call_args_list[0].args[:2], ("POST", "/token"))
        self.assertEqual(self.form(0)["client_id"], IMPORT["clientId"])
        self.assertEqual(self.form(0)["client_secret"], ENV["NSD_YOUTUBE_CLIENT_SECRET"])
        self.assertEqual(self.https.call_args_list[1].args[0], "youtube.googleapis.com")
        self.assertEqual(self.call("import", IMPORT).status_code, 409)
        state = self.call("status")
        self.assertEqual(state.json(), {
            "enabled": True, "clients": {"youtube": "google-fixture", "tiktok": "tiktok-fixture"},
            "grants": [{**GOOGLE, "externalId": "UCchannel"}],
        })
        row = SocialGrant.objects.get()
        for value in (IMPORT["refreshToken"], ANSWER["access_token"], ENV["NSD_YOUTUBE_CLIENT_SECRET"]):
            self.assertNotIn(value.encode(), row.encrypted + state.content)
        self.assertFalse(row.pending)
        live = self.call("token", GOOGLE).json()
        self.assertEqual(set(live), {"accessToken", "expiresIn"})
        self.assertEqual(live["accessToken"], ANSWER["access_token"])
        self.assertTrue(0 < live["expiresIn"] <= 3600)
        self.assertEqual(self.https.call_count, 2)
        with patch.dict(os.environ, NSD_YOUTUBE_CLIENT_ID="changed"):
            self.assertEqual(self.call("token", GOOGLE).status_code, 403)

    def test_tiktok_import_rotates_and_late_refusal_cannot_rotate_twice(self):
        self.replies(ROTATION, PROFILE, {**ANSWER, "access_token": "replacement", "refresh_token": "rotated-again"})
        self.assertEqual(self.call("import", IMPORT_TIKTOK).status_code, 200)
        self.assertEqual(self.https.call_args_list[0].args[0], "open.tiktokapis.com")
        self.assertEqual(self.connection.request.call_args_list[0].args[:2], ("POST", "/v2/oauth/token/"))
        self.assertEqual(self.form(0)["client_key"], IMPORT_TIKTOK["clientId"])
        self.assertNotIn("client_id", self.form(0))
        data = {**TIKTOK, "refused": ANSWER["access_token"]}
        for _ in range(2):
            self.assertEqual(self.call("token", data).json()["accessToken"], "replacement")
        self.assertEqual(self.form(2)["refresh_token"], ROTATION["refresh_token"])
        self.assertEqual(self.https.call_count, 3)
        row = SocialGrant.objects.get()
        self.assertEqual(social.unseal(row, "encrypted")["refresh"], "rotated-again")

    def test_failed_identity_retries_with_staged_rotation_and_never_advertises_it(self):
        self.replies(ROTATION, 503, PROFILE)
        self.assertEqual(self.call("import", IMPORT_TIKTOK).status_code, 503)
        self.assertNotIn(b"new-refresh", SocialGrant.objects.get().pending)
        self.assertEqual(self.call("status").json()["grants"], [])
        self.assertEqual(self.call("token", TIKTOK).status_code, 404)
        self.assertEqual(self.call("import", IMPORT_TIKTOK).json(), {"ok": True})
        self.assertEqual(self.connection.request.call_args_list[2].args[0], "GET")
        self.assertEqual(self.call("status").json()["grants"][0]["externalId"], "union")

    def test_mismatch_and_provider_failures_are_sanitized_and_redirects_never_followed(self):
        self.replies(ANSWER, CHANNEL, 302, 401, 429, 500, {"error": "secret echoed by provider"})
        self.assertEqual(self.call("import", dict(IMPORT, externalId="other")).status_code, 403)
        for expected in (503, 403, 503, 503, 403):
            result = self.call("import", IMPORT)
            self.assertEqual(result.status_code, expected)
            self.assertEqual(result.json(), {"error": "social_request_failed"})
        self.assertEqual(self.https.call_count, 7)
        self.assertEqual(self.call("status").json()["grants"], [])

    def test_exchange_loopback_pkce_and_scope_check(self):
        for platform, path, identity, external in (
            ("youtube", "", CHANNEL, "UCchannel"),
            ("tiktok", "/callback/", {"data": {"user": {"open_id": "open"}}}, "open"),
        ):
            data = {"platform": platform, "member": 42, "redirectUri": "http://127.0.0.1:50000" + path,
                    "code": "browser-fixture", "verifier": "z" * 43}
            self.assertEqual(self.call("exchange", dict(data, redirectUri="https://example.org")).status_code, 400)
            self.assertEqual(self.call("exchange", dict(data, verifier="short")).status_code, 400)
            self.replies({**ROTATION, "scope": "missing"}, {**ROTATION, "scope": ",".join(social_provider.SCOPES[platform])}, identity)
            self.assertEqual(self.call("exchange", data).status_code, 403)
            answer = self.call("exchange", data)
            self.assertEqual(answer.json()["accessToken"], ANSWER["access_token"])
            self.assertEqual(self.form(-2)["code_verifier"], data["verifier"])
            self.assertEqual(self.form(-2)["grant_type"], "authorization_code")
            self.assertEqual(SocialGrant.objects.get(platform=platform).external_id, external)

    def test_tombstone_requires_explicit_replacement_and_is_cascaded(self):
        self.assertEqual(self.call("remove", GOOGLE).json(), {"ok": True})
        self.assertEqual(self.call("status").json()["grants"], [{**GOOGLE, "externalId": "", "removed": True}])
        self.assertEqual(self.call("import", IMPORT).status_code, 409)
        self.replies(ANSWER, CHANNEL)
        self.assertEqual(self.call("import", dict(IMPORT, replace=True)).status_code, 200)
        self.replica.delete()
        self.assertFalse(SocialGrant.objects.exists())

    def test_remove_revokes_only_last_shared_grant_and_uses_the_right_token(self):
        Replica.objects.create(hub=self.hub, member=43, packet=b"fixture", digest="fixture")
        self.replies(ANSWER, CHANNEL, ANSWER, CHANNEL, {}, ROTATION, PROFILE, {})
        self.call("import", IMPORT)
        self.call("import", dict(IMPORT, member=43, refreshToken="other-refresh"))
        self.assertEqual(self.call("remove", GOOGLE).json(), {"ok": True})
        self.assertEqual(self.https.call_count, 4)
        self.assertEqual(self.call("remove", dict(GOOGLE, member=43)).json(), {"ok": True})
        self.assertEqual(self.form(-1), {"token": "other-refresh"})
        self.assertEqual(self.connection.request.call_args_list[-1].args[:2], ("POST", "/revoke"))
        self.call("import", IMPORT_TIKTOK)
        self.assertEqual(self.call("remove", TIKTOK).json(), {"ok": True})
        self.assertEqual(self.connection.request.call_args_list[-1].args[:2], ("POST", "/v2/oauth/revoke/"))
        self.assertEqual(self.form(-1)["token"], ROTATION["access_token"])
        self.assertEqual(self.form(-1)["client_key"], IMPORT_TIKTOK["clientId"])
        self.assertTrue(all(not row.encrypted and not row.pending for row in SocialGrant.objects.all()))

    def test_remove_cannot_resurrect_grant_when_remote_revocation_fails(self):
        self.replies(ANSWER, CHANNEL, 500)
        self.call("import", IMPORT)
        self.assertEqual(self.call("remove", GOOGLE).status_code, 503)
        self.assertEqual(self.call("token", GOOGLE).status_code, 404)
        self.assertEqual(self.call("import", IMPORT).status_code, 409)
        self.assertTrue(self.call("status").json()["grants"][0]["removed"])

    def test_revocation_and_profile_deletion_during_calls(self):
        def revoke(*args, **kwargs):
            Device.objects.filter(name="a").update(revoked_at=timezone.now())
            return {"expires": 9999999999, "access": "fixture"}

        with patch("portal.social_provider.token", side_effect=revoke):
            self.assertEqual(self.call("import", IMPORT).status_code, 403)
        self.assertFalse(SocialGrant.objects.exists())
        Device.objects.filter(name="a").update(revoked_at=None)
        self.replies(ANSWER)
        with patch("portal.social_provider.identity", side_effect=lambda *args: self.replica.delete() and "UCchannel"):
            self.assertEqual(self.call("import", IMPORT).status_code, 404)
        self.assertFalse(SocialGrant.objects.exists())

    def test_validation_key_and_ciphertext_integrity(self):
        self.assertEqual(self.client.get("/api/social/status", HTTP_AUTHORIZATION="Bearer " + "a"*43).status_code, 405)
        for body in ([], {"member": True, "platform": "youtube"}, dict(GOOGLE, platform="instagram")):
            self.assertEqual(self.call("token", body).status_code, 400)
        with patch.dict(os.environ, NSD_SOCIAL_KEY=""):
            self.assertFalse(self.call("status").json()["enabled"])
            self.assertEqual(self.call("import", IMPORT).status_code, 503)
        self.replies(ANSWER, CHANNEL)
        self.call("import", IMPORT)
        SocialGrant.objects.update(encrypted=b"corruption")
        self.assertEqual(self.call("token", GOOGLE).status_code, 503)
        self.hub.delete()
        self.assertFalse(SocialGrant.objects.exists())


class ConcurrentSocialTests(Fixtures, TransactionTestCase):
    def test_concurrent_refresh_uses_one_provider_request(self):
        self.replies(ANSWER, CHANNEL)
        self.assertEqual(self.call("import", IMPORT).status_code, 200)
        Device.objects.filter(name="d").update(social_access=True)
        start = threading.Barrier(2)
        def run(pc):
            try:
                start.wait(timeout=5)
                return self.call("token", dict(GOOGLE, refused=ANSWER["access_token"]), pc).json()
            finally:
                connections.close_all()

        self.replies({**ROTATION, "access_token": "replacement"})
        with ThreadPoolExecutor(max_workers=2) as pool:
            answers = list(pool.map(run, ["a", "d"]))
        self.assertEqual([x.get("accessToken") for x in answers], ["replacement", "replacement"])
        self.assertEqual(self.https.call_count, 3)
