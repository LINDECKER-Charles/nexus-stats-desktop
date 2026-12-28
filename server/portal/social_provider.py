"""Fixed-destination OAuth transport. Do not include remote bodies in exceptions."""
import json
import os
import re
import time
from http.client import HTTPException, HTTPSConnection
from urllib.parse import urlencode

from django.views.decorators.debug import sensitive_variables


class Failure(Exception):
    def __init__(self, status):
        self.status = status


SCOPES = {
    "youtube": {"https://www.googleapis.com/auth/youtube.readonly",
                "https://www.googleapis.com/auth/yt-analytics.readonly"},
    "tiktok": {"user.info.basic", "user.info.profile", "user.info.stats", "video.list"},
}


def clients():
    return {
        "youtube": os.environ.get("NSD_YOUTUBE_CLIENT_ID", "") if os.environ.get("NSD_YOUTUBE_CLIENT_SECRET") else "",
        "tiktok": os.environ.get("NSD_TIKTOK_CLIENT_KEY", "") if os.environ.get("NSD_TIKTOK_CLIENT_SECRET") else "",
    }


def valid(value, limit=8192):
    return isinstance(value, str) and 0 < len(value) <= limit and value.isascii() and value.isprintable()


def authorization_fields(platform, data):
    uri = data.get("redirectUri")
    verifier = data.get("verifier")
    code = data.get("code")
    if not valid(uri, 80) or not valid(verifier, 128) or not valid(code):
        raise Failure(400)
    suffix = "/callback/" if platform == "tiktok" else ""
    target = re.fullmatch(r"http://127\.0\.0\.1:([1-9][0-9]{0,4})" + suffix, uri)
    if not target or not 1024 <= int(target[1]) <= 65535 or not re.fullmatch(r"[a-zA-Z0-9._~-]{43,128}", verifier):
        raise Failure(400)
    return {"grant_type": "authorization_code", "code": code, "redirect_uri": uri, "code_verifier": verifier}


@sensitive_variables()
def _request(host, path, *, form=None, bearer=None):
    # HTTPSConnection verifies certificates and never follows a redirect or uses proxy env vars.
    connection = HTTPSConnection(host, timeout=8)
    try:
        if form is not None:
            connection.request("POST", path, urlencode(form), {"Content-Type": "application/x-www-form-urlencoded"})
        else:
            connection.request("GET", path, headers={"Authorization": f"Bearer {bearer}"})
        response = connection.getresponse()
        if response.status in (400, 401, 403):
            raise Failure(403)
        if response.status != 200:
            raise Failure(503)
        raw = response.read(131073)
        if len(raw) > 131072:
            raise Failure(503)
        if not raw and path.rstrip("/").endswith("/revoke"):
            return {}
        data = json.loads(raw.decode("utf-8"))
    except (HTTPException, OSError, ValueError, RecursionError):
        raise Failure(503) from None
    finally:
        connection.close()
    if not isinstance(data, dict):
        raise Failure(503)
    error = data.get("error")
    if error and not (isinstance(error, dict) and error.get("code") == "ok"):
        raise Failure(403)
    return data


@sensitive_variables()
def token(platform, client, fields):
    if platform == "youtube":
        host, path = "oauth2.googleapis.com", "/token"
        credentials = {"client_id": client, "client_secret": os.environ["NSD_YOUTUBE_CLIENT_SECRET"]}
    else:
        host, path = "open.tiktokapis.com", "/v2/oauth/token/"
        credentials = {"client_key": client, "client_secret": os.environ["NSD_TIKTOK_CLIENT_SECRET"]}
    start = int(time.time())
    data = _request(host, path, form={**credentials, **fields})
    access = data.get("access_token")
    refresh = data.get("refresh_token") or fields.get("refresh_token")
    lifetime = data.get("expires_in")
    if not valid(refresh) or not valid(access) or type(lifetime) is not int or not 0 < lifetime <= 31536000:
        raise Failure(503)
    if "scope" in data or fields["grant_type"] == "authorization_code":
        scope = data.get("scope")
        if not isinstance(scope, str) or not SCOPES[platform].issubset(scope.replace(",", " ").split()):
            raise Failure(403)
    return {
        "client": client, "access": access, "refresh": refresh,
        "expires": start + lifetime, "cache_until": start + min(300, lifetime - 30),
    }


@sensitive_variables()
def identity(platform, access):
    try:
        if platform == "youtube":
            data = _request("youtube.googleapis.com", "/youtube/v3/channels?part=id&mine=true", bearer=access)
            if not data.get("items"):
                raise Failure(403)
            external = data["items"][0]["id"]
        else:
            data = _request("open.tiktokapis.com", "/v2/user/info/?fields=open_id,union_id", bearer=access)
            user = data["data"]["user"]
            external = user.get("union_id") or user["open_id"]
    except (KeyError, IndexError, TypeError, AttributeError):
        raise Failure(503) from None
    if not valid(external, 256):
        raise Failure(503)
    return external


@sensitive_variables()
def revoke(platform, tokens):
    if platform == "youtube":
        _request("oauth2.googleapis.com", "/revoke", form={"token": tokens["refresh"]})
        return
    if tokens["expires"] <= time.time() + 10:
        tokens = token(platform, tokens["client"], {
            "grant_type": "refresh_token", "refresh_token": tokens["refresh"],
        })
    _request("open.tiktokapis.com", "/v2/oauth/revoke/", form={
        "client_key": tokens["client"], "client_secret": os.environ["NSD_TIKTOK_CLIENT_SECRET"],
        "token": tokens["access"],
    })
