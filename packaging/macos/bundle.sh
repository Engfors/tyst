#!/usr/bin/env bash
# Builds Tyst.app and the DMG. Used by .github/workflows/release.yml on a macOS runner.
#
# A tag build signs with the Developer ID certificate, notarizes and staples both the app and the
# DMG, so Gatekeeper opens the downloaded DMG without asking. It needs these variables (secrets in
# the `release` environment) and fails without them:
#   APPLE_CERTIFICATE           base64 of the "Developer ID Application" .p12 (key + certificate)
#   APPLE_CERTIFICATE_PASSWORD  the .p12 password
#   APPLE_TEAM_ID               the 10-character team id the signature must carry
#   APPLE_API_KEY               App Store Connect API key id (notarization)
#   APPLE_API_ISSUER            App Store Connect issuer id
#   APPLE_API_KEY_P8            the key's AuthKey_<id>.p8 file contents
# A dry run (no tag) without them signs ad hoc, as before, so pull requests never see the secrets.
set -euo pipefail

app=target/release/bundle/macos/Tyst.app
dmg_dir=target/release/bundle/dmg

required=(APPLE_CERTIFICATE APPLE_CERTIFICATE_PASSWORD APPLE_TEAM_ID APPLE_API_KEY APPLE_API_ISSUER APPLE_API_KEY_P8)
missing=()
for v in "${required[@]}"; do [ -n "${!v:-}" ] || missing+=("$v"); done

if [ ${#missing[@]} -eq ${#required[@]} ] && [ "${REF_TYPE:-}" != tag ]; then
  echo "no Apple signing secrets: ad-hoc signed dry run"
  # The workflow sets missing secrets to "", and Tauri treats a set APPLE_CERTIFICATE as a
  # certificate to import even when it is empty.
  unset "${required[@]}"
  APPLE_SIGNING_IDENTITY=- npm run --prefix app/ui tauri build -- --bundles app,dmg
  codesign --verify --deep --strict "$app"
  exit 0
fi
if [ ${#missing[@]} -gt 0 ]; then
  echo "::error::missing in the release environment: ${missing[*]}; a release must be signed and notarized"
  exit 1
fi

# Tauri reads the key from a file. The runner is thrown away after the job.
key_dir=$(mktemp -d "${RUNNER_TEMP:-/tmp}/apple-api.XXXXXX")
trap 'rm -rf "$key_dir"' EXIT
key_path="$key_dir/AuthKey_${APPLE_API_KEY}.p8"
printf '%s\n' "$APPLE_API_KEY_P8" >"$key_path"
chmod 600 "$key_path"
unset APPLE_API_KEY_P8

# Tauri imports the certificate into a temporary keychain, signs the app with the hardened runtime
# and Entitlements.plist, notarizes and staples the app, then signs the DMG. The identity is
# matched as a substring of the certificate's name, so a development certificate is rejected.
APPLE_SIGNING_IDENTITY="Developer ID Application" APPLE_API_KEY_PATH="$key_path" \
  npm run --prefix app/ui tauri build -- --bundles app,dmg

shopt -s nullglob
dmgs=("$dmg_dir"/*.dmg)
[ ${#dmgs[@]} -eq 1 ] || { echo "::error::expected one DMG in $dmg_dir, found ${#dmgs[@]}"; exit 1; }
dmg=${dmgs[0]}

# Tauri notarizes only the app; the DMG gets its own ticket so it opens offline too.
xcrun notarytool submit "$dmg" --wait --timeout 30m \
  --key "$key_path" --key-id "$APPLE_API_KEY" --issuer "$APPLE_API_ISSUER"
xcrun stapler staple "$dmg"

# What a user's Mac checks after the download.
team=$(codesign -dv "$app" 2>&1 | sed -n 's/^TeamIdentifier=//p')
[ "$team" = "$APPLE_TEAM_ID" ] || { echo "::error::app signed by team '$team', not $APPLE_TEAM_ID"; exit 1; }
codesign --verify --deep --strict "$app"
codesign --verify --strict "$dmg"
xcrun stapler validate "$app"
xcrun stapler validate "$dmg"
spctl --assess --type execute --verbose=2 "$app"
spctl --assess --type open --context context:primary-signature --verbose=2 "$dmg"
echo "signed by team $team, notarized and stapled: $dmg"
