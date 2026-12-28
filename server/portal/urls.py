from django.urls import include, path

from . import devices, social, views

urlpatterns = [
    path("", views.home),
    path("logout", views.sign_out),
    path("accounts", views.create_account),
    path("pair", views.pairing),
    path("devices/<int:pk>/revoke", views.revoke),
    path("purge", views.purge),
    path("api/pair", devices.pair),
    path("api/sync/library/", include("library")),
    path("api/sync/", include("relay")),
    path("api/social/", include(social.urlpatterns)),
    path("healthz", views.health),
    path("controls.js", views.asset, {"filename": "controls.js", "content_type": "text/javascript"}),
    path("portal.css", views.asset, {"filename": "portal.css", "content_type": "text/css"}),
    path("logo.svg", views.asset, {"filename": "logo.svg", "content_type": "image/svg+xml"}),
]
