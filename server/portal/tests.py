import json
import os
from datetime import timedelta
from unittest.mock import patch

import pyotp
from django.conf import settings
from django.contrib.auth.models import User
from django.core.management import call_command
from django.core.management.base import CommandError
from django.test import Client, TestCase, override_settings
from django.utils import timezone

from .accounts import admin_hash
from .devices import digest, issue_code
from .models import Attempt, Authenticator, Device, Hub, Pairing, Replica


class PortalTests(TestCase):
    def setUp(self):
        self.email = "test@example.org"
        self.password = "synthetic fixture for unit tests only"
        self.user = User.objects.create_user(username=self.email, email=self.email, password=self.password)

    def start(self, client=None):
        client = client or self.client
        response = client.post("/", {"email": self.email.upper(), "password": self.password})
        self.assertRedirects(response, "/", fetch_redirect_response=False)
        return client.get("/")

    def exchange(self, code):
        return self.client.post("/api/pair", {"code": code}, content_type="application/json")

    def test_password_alone_does_not_open_portal_or_store_key_in_clear(self):
        response = self.start()
        self.assertContains(response, "data:image/png;base64,")
        self.assertNotIn("_auth_user_id", self.client.session)
        self.assertNotIn(response.context["manual_key"], json.dumps(dict(self.client.session)))
        self.assertFalse(Authenticator.objects.exists())
        self.assertEqual(self.client.post("/pair", {"name": "PC"}).status_code, 302)
        self.assertFalse(Pairing.objects.exists())
        self.assertEqual(self.client.post("/accounts", {}).status_code, 302)
        self.assertEqual(self.client.get("/admin/").status_code, 404)
        self.assertEqual(self.client.post("/signup", {}).status_code, 404)

    def test_enrollment_then_replay_prevention_and_fresh_login(self):
        secret = self.start().context["manual_key"]
        self.assertContains(self.client.post("/", {"otp": "bad"}), "incorrect")
        otp = pyotp.TOTP(secret)
        code = otp.now()
        self.assertRedirects(self.client.post("/", {"otp": code}), "/")
        self.assertEqual(self.client.session["_auth_user_id"], str(self.user.pk))
        auth = Authenticator.objects.get(user=self.user)
        self.assertNotIn(secret, auth.ciphertext)
        self.assertEqual(settings.TOTP_CIPHER.decrypt(auth.ciphertext.encode()).decode(), secret)
        self.client.post("/logout")
        self.assertNotContains(self.start(), "data:image/png")
        self.assertContains(self.client.post("/", {"otp": code}), "déjà utilisé")
        self.assertNotIn("_auth_user_id", self.client.session)
        next_code = otp.generate_otp(auth.last_counter + 1)
        self.assertRedirects(self.client.post("/", {"otp": next_code}), "/")

    def test_parallel_enrollment_cannot_replace_first_authenticator(self):
        client2 = Client()
        key1 = self.start().context["manual_key"]
        key2 = self.start(client2).context["manual_key"]
        self.assertNotEqual(key1, key2)
        self.client.post("/", {"otp": pyotp.TOTP(key1).now()})
        client2.post("/", {"otp": pyotp.TOTP(key2).now()})
        self.assertNotIn("_auth_user_id", client2.session)
        self.assertEqual(Authenticator.objects.count(), 1)

    def test_pending_login_expires_and_is_invalidated_by_password_reset(self):
        self.start()
        session = self.client.session
        pending = session["challenge"]
        pending["expires"] = 0
        session["challenge"] = pending
        session.save()
        self.assertNotContains(self.client.get("/"), "data:image/png")
        self.start()
        self.user.set_unusable_password()
        self.user.save()
        self.assertNotContains(self.client.get("/"), "data:image/png")

    def test_rate_limit_survives_new_sessions_and_has_expiry(self):
        for i in range(8):
            response = Client().post("/", {"email": self.email, "password": "bad"}, REMOTE_ADDR=f"192.0.2.{i}")
            self.assertEqual(response.status_code, 200)
        response = self.client.post("/", {"email": self.email, "password": self.password})
        self.assertEqual(response.status_code, 429)
        Attempt.objects.update(expires_at=timezone.now() - timedelta(seconds=1))
        self.start()
        for _ in range(8):
            self.client.post("/", {"otp": "bad"})
        self.assertEqual(self.client.post("/", {"otp": "bad"}).status_code, 429)

    def test_web_csrf_headers_and_cookie_policy(self):
        client = Client(enforce_csrf_checks=True)
        page = client.get("/", secure=True)
        self.assertIn("frame-ancestors 'none'", page["Content-Security-Policy"])
        self.assertIn("no-store", page["Cache-Control"])
        self.assertEqual(page["X-Frame-Options"], "DENY")
        self.assertEqual(client.post("/", {}).status_code, 403)
        client.force_login(self.user)
        response = client.post("/pair", {"name": "PC"})
        self.assertEqual(response.status_code, 403)
        self.assertTrue(settings.SESSION_COOKIE_SECURE and settings.SESSION_COOKIE_HTTPONLY)
        self.assertTrue(settings.CSRF_COOKIE_SECURE and settings.CSRF_COOKIE_HTTPONLY)
        self.assertEqual(settings.SESSION_COOKIE_SAMESITE, "Strict")

    def test_native_form_has_same_origin_and_rejects_foreign_or_null_origins(self):
        client = Client(enforce_csrf_checks=True)
        page = client.get("/", secure=True)
        self.assertEqual(page["Referrer-Policy"], "same-origin")
        fields = {"csrfmiddlewaretoken": page.context["csrf_token"]}
        for origin in ("null", "https://other.invalid"):
            self.assertEqual(client.post("/", fields, secure=True, HTTP_ORIGIN=origin).status_code, 403)
        local = "https://testserver"
        self.assertEqual(client.post("/", fields, secure=True, HTTP_REFERER=local + "/").status_code, 200)
        self.assertEqual(client.post("/", fields, secure=True, HTTP_ORIGIN=local).status_code, 200)

    def test_complete_https_flow_rotates_csrf_and_session(self):
        client = Client(enforce_csrf_checks=True)
        client.get("/", secure=True)
        def submit(path, **fields):
            csrf = client.cookies[settings.CSRF_COOKIE_NAME].value
            return client.post(path, fields, secure=True, HTTP_ORIGIN="https://testserver", HTTP_X_CSRFTOKEN=csrf)

        self.assertEqual(submit("/", email=self.email, password=self.password).status_code, 302)
        page = client.get("/", secure=True)
        pending = client.session.session_key
        csrf = client.cookies[settings.CSRF_COOKIE_NAME].value
        otp = pyotp.TOTP(page.context["manual_key"]).now()
        self.assertEqual(submit("/", otp=otp).status_code, 302)
        self.assertNotEqual(client.cookies[settings.CSRF_COOKIE_NAME].value, csrf)
        self.assertNotEqual(client.session.session_key, pending)
        code = submit("/pair", name="PC").context["code"]
        token = self.exchange(code).json()["token"]
        headers = {"HTTP_AUTHORIZATION": f"Bearer {token}"}
        self.assertEqual(client.post("/api/sync/disconnect", secure=True, **headers).status_code, 204)
        self.assertEqual(client.post("/api/sync/disconnect", secure=True, **headers).status_code, 401)

    def test_only_admin_can_create_non_admin_and_never_redisplays_password(self):
        self.client.force_login(self.user)
        new_user = {"email": "new@example.org", "password": self.password}
        self.assertEqual(self.client.post("/accounts", new_user).status_code, 403)
        self.user.is_superuser = True
        self.user.save()
        self.assertContains(self.client.get("/"), "Créer un compte")
        response = self.client.post("/accounts", {**new_user, "password": "bad"})
        self.assertFalse(User.objects.filter(username=new_user["email"]).exists())
        self.assertNotContains(response, 'value="bad"')
        self.assertRedirects(self.client.post("/accounts", {**new_user, "is_superuser": True}), "/")
        created = User.objects.get(username=new_user["email"])
        self.assertFalse(created.is_superuser or created.is_staff)
        self.assertTrue(created.check_password(self.password))
        self.assertNotContains(self.client.post("/accounts", new_user), self.password)

    def test_pairing_rotation_expiry_one_time_and_individual_revocation(self):
        self.client.force_login(self.user)
        first = issue_code(self.user, "First")
        page = self.client.post("/pair", {"name": "Office"})
        code = page.context["code"]
        self.assertEqual(self.exchange(first).status_code, 401)
        self.assertEqual(Pairing.objects.get().code_hash, digest(code))
        response = Client(enforce_csrf_checks=True).post(
            "/api/pair", {"code": code}, content_type="application/json"
        )
        self.assertEqual(response.status_code, 200)
        self.assertEqual(self.exchange(code).status_code, 401)
        token = response.json()["token"]
        device = Device.objects.get()
        self.assertEqual(device.token_hash, digest(token))
        self.assertEqual(device.name, "Office")
        self.assertEqual(self.client.post("/api/sync/disconnect").status_code, 401)
        self.client.post(f"/devices/{device.pk}/revoke")
        self.assertEqual(self.client.post("/api/sync/disconnect", HTTP_AUTHORIZATION=f"Bearer {token}").status_code, 401)
        expired = issue_code(self.user, "Next")
        Pairing.objects.update(expires_at=timezone.now() - timedelta(seconds=1))
        self.assertEqual(self.exchange(expired).status_code, 401)

    def test_pairing_rejects_malformed_input_and_inactive_accounts(self):
        self.assertEqual(self.client.get("/api/pair").status_code, 405)
        self.assertEqual(self.client.post("/api/pair", {}).status_code, 415)
        for value in (None, {}, "!" * 32, "x" * 2048):
            self.assertEqual(self.exchange(value).status_code, 400)
        code = issue_code(self.user, "PC")
        self.user.is_active = False
        self.user.save()
        self.assertEqual(self.exchange(code).status_code, 401)
        self.assertFalse(Device.objects.exists())

    def test_purge_is_owner_scoped_atomic_and_requires_password(self):
        self.client.force_login(self.user)
        other = User.objects.create_user(username="other@example.org")
        foreign = Device.objects.create(user=other, token_hash=digest("other"), name="Other")
        self.client.post(f"/devices/{foreign.pk}/revoke")
        foreign.refresh_from_db()
        self.assertIsNone(foreign.revoked_at)
        device = Device.objects.create(user=self.user, token_hash=digest("test"), name="PC")
        issue_code(self.user, "Pending")
        hub = Hub.objects.create(user=self.user, owner=device, minutes=15)
        Replica.objects.create(hub=hub, member=1, packet=b"fixture", digest="fixture")
        self.client.post("/purge", {"password": "bad"})
        self.assertTrue(Hub.objects.filter(user=self.user).exists())
        with patch("relay.purge", side_effect=RuntimeError), self.assertRaises(RuntimeError):
            self.client.post("/purge", {"password": self.password})
        self.assertTrue(Device.objects.filter(user=self.user).exists())
        self.assertTrue(Pairing.objects.filter(user=self.user).exists())
        self.assertRedirects(self.client.post("/purge", {"password": self.password}), "/")
        self.assertEqual(Device.objects.get(), foreign)
        self.assertFalse(Pairing.objects.exists() or Hub.objects.exists() or Replica.objects.exists())
        self.assertTrue(User.objects.filter(pk=self.user.pk).exists())


@override_settings(PASSWORD_HASHERS=["django.contrib.auth.hashers.Argon2PasswordHasher"])
class BootstrapTests(TestCase):
    def test_hashed_bootstrap_once(self):
        email = "admin@example.org"
        encoded = admin_hash(email, "synthetic fixture for admin tests")
        with patch.dict(os.environ, NSD_ADMIN_USERNAME=email, NSD_ADMIN_HASH=encoded):
            call_command("bootstrap_admin")
        call_command("bootstrap_admin")
        account = User.objects.get()
        self.assertTrue(account.is_superuser and account.is_staff)
        self.assertEqual(account.password, encoded)
        self.assertFalse(Authenticator.objects.exists())

    def test_bootstrap_refuses_invalid_password_hash_and_email(self):
        for env in (
            {"NSD_ADMIN_PASSWORD": "short"},
            {"NSD_ADMIN_HASH": "not-a-hash"},
            {"NSD_ADMIN_USERNAME": "invalid"},
        ):
            with patch.dict(os.environ, {"NSD_ADMIN_USERNAME": "admin@example.org", **env}):
                with self.assertRaises(CommandError):
                    call_command("bootstrap_admin")
        self.assertFalse(User.objects.exists())
