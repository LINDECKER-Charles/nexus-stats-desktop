from django import forms
from django.contrib.auth.hashers import make_password
from django.contrib.auth.models import User
from django.contrib.auth.password_validation import validate_password
from django.core.exceptions import ValidationError


def normalize_email(email):
    return forms.EmailField(max_length=150).clean(email.strip().lower())


def admin_hash(email, password):
    email = normalize_email(email)
    forms.CharField(min_length=16, max_length=256, strip=False).clean(password)
    validate_password(password, User(username=email, email=email))
    return make_password(password, hasher="argon2")


class AccountForm(forms.Form):
    email = forms.EmailField(max_length=150)
    password = forms.CharField(strip=False, min_length=16, max_length=256)

    def clean_email(self):
        email = normalize_email(self.cleaned_data["email"])
        if User.objects.filter(username=email).exists():
            raise ValidationError("Cette adresse est déjà utilisée.")
        return email

    def clean(self):
        fields = super().clean()
        if "email" in fields and "password" in fields:
            email = fields["email"]
            validate_password(fields["password"], User(username=email, email=email))
        return fields
