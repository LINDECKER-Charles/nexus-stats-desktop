from pathlib import Path

from django.contrib import messages
from django.contrib.auth import authenticate, logout
from django.contrib.auth.decorators import login_required
from django.contrib.auth.models import User
from django.db import IntegrityError, transaction
from django.http import FileResponse, HttpResponse, HttpResponseForbidden
from django.shortcuts import redirect, render
from django.utils import timezone
from django.views.decorators.debug import sensitive_post_parameters
from django.views.decorators.http import require_GET, require_http_methods, require_POST

from . import challenge
from .accounts import AccountForm
from .devices import issue_code
from .models import Device, Pairing
from .security import allowed


@require_GET
def asset(request, filename, content_type):
    path = Path(__file__).parent / "static" / filename
    return FileResponse(path.open("rb"), content_type=content_type)


def dashboard(request, **context):
    devices = Device.objects.filter(user=request.user, revoked_at__isnull=True).order_by("-created_at")
    return render(request, "dashboard.html", {"devices": devices, **context})


@sensitive_post_parameters()
@require_http_methods(["GET", "POST"])
def home(request):
    if request.user.is_authenticated:
        return dashboard(request)
    user = challenge.pending_user(request)
    error = None
    status = 200
    if request.method == "POST":
        if user:
            if not allowed(request, "totp", user.pk):
                status = 429
            elif challenge.verify(request, request.POST.get("otp", "").strip()):
                return redirect("/")
            else:
                user = challenge.pending_user(request)
                error = "Code incorrect ou déjà utilisé. Attendez le prochain code."
        else:
            email = request.POST.get("email", "").strip().lower()[:151]
            password = request.POST.get("password", "")
            if not allowed(request, "password", email):
                status = 429
            elif email and 0 < len(password) <= 256:
                account = authenticate(request, username=email, password=password)
                if account:
                    challenge.begin(request, account)
                    return redirect("/")
            error = "Adresse e-mail ou mot de passe incorrect."
        if status == 429:
            error = "Trop de tentatives. Réessayez dans dix minutes."
    context = challenge.enrollment(request, user) if user else {}
    return render(request, "login.html", {"pending": user, "error": error, **context}, status=status)


@require_POST
def sign_out(request):
    logout(request)
    return redirect("/")


@login_required
@require_POST
def pairing(request):
    name = request.POST.get("name", "").strip()
    if not name or len(name) > 64 or not name.isprintable():
        messages.error(request, "Donnez à l’appareil un nom de 1 à 64 caractères.")
        return redirect("/")
    social_access = request.user.is_superuser and request.POST.get("social_access") == "on"
    code = issue_code(request.user, name, social_access=social_access)
    return dashboard(request, code=code, device_name=name, social_access=social_access)


@login_required
@require_POST
def revoke(request, pk):
    changed = Device.objects.filter(user=request.user, pk=pk, revoked_at__isnull=True).update(
        revoked_at=timezone.now()
    )
    if changed:
        messages.success(request, "L’accès de cet appareil a été révoqué.")
    return redirect("/")


@login_required
@require_POST
@sensitive_post_parameters()
def purge(request):
    from relay import purge as purge_relay

    password = request.POST.get("password", "")
    if not allowed(request, "purge", request.user.pk):
        return HttpResponse("Trop de tentatives. Réessayez dans dix minutes.", status=429)
    if not (0 < len(password) <= 256 and request.user.check_password(password)):
        messages.error(request, "Mot de passe incorrect. Les données sont conservées.")
        return redirect("/")
    with transaction.atomic():
        Pairing.objects.filter(user=request.user).delete()
        Device.objects.filter(user=request.user).delete()
        purge_relay(request.user.pk)
    messages.success(request, "Appareils déconnectés et données synchronisées supprimées.")
    return redirect("/")


@login_required
@require_POST
@sensitive_post_parameters()
def create_account(request):
    if not request.user.is_superuser:
        return HttpResponseForbidden()
    form = AccountForm(request.POST)
    if form.is_valid():
        email = form.cleaned_data["email"]
        try:
            with transaction.atomic():
                User.objects.create_user(username=email, email=email, password=form.cleaned_data["password"])
        except IntegrityError:
            form.add_error("email", "Cette adresse est déjà utilisée.")
        else:
            messages.success(request, "Compte créé. La double authentification sera demandée à la connexion.")
            return redirect("/")
    return dashboard(request, account_errors=form.errors)


@require_GET
def health(request):
    return HttpResponse("ok", content_type="text/plain")
