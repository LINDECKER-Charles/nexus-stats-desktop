#!/usr/bin/env bash
# The protected release job receives only the unsigned APK from the build job.
set -euo pipefail
umask 077
temp=$(mktemp -d)
trap 'rm -f "$temp/release.p12" "$temp/aligned.apk" && rmdir "$temp"' EXIT
printf '%s' "${ANDROID_KEYSTORE_BASE64:?}" | base64 --decode > "$temp/release.p12"
unset ANDROID_KEYSTORE_BASE64
zipalign -P 16 -f 4 "$1" "$temp/aligned.apk"
apksigner sign --ks "$temp/release.p12" --ks-key-alias nexus-stats \
  --ks-pass env:ANDROID_KEYSTORE_PASSWORD --v4-signing-enabled false --out "$2" "$temp/aligned.apk"
unset ANDROID_KEYSTORE_PASSWORD
zipalign -P 16 -c 4 "$2"
cert=$(apksigner verify --verbose --print-certs "$2")
grep -Fx 'Signer #1 certificate SHA-256 digest: 42439486640fc53ea699dbc6413a2e526ef7cc9a253d6f925bcef6b85c8abeec' <<< "$cert"
