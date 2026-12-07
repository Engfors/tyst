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
#   APPLE_API_KEY_P8            base64 of the key's AuthKey_<id>.p8 file (one line, so log
#                               masking covers it)
# Any other build signs ad hoc and ignores the secrets, so only tags are ever Developer ID signed.
# Tauri passes the .p12 password to `security import` on its command line: never turn on step
# debug logging for a tag run.
set -euo pipefail

app=target/release/bundle/macos/Tyst.app
dmg_dir=target/release/bundle/dmg
required=(APPLE_CERTIFICATE APPLE_CERTIFICATE_PASSWORD APPLE_TEAM_ID APPLE_API_KEY APPLE_API_ISSUER APPLE_API_KEY_P8)

if [ "${REF_TYPE:-}" != tag ]; then
  echo "not a tag: ad-hoc signed dry run"
  # The workflow sets missing secrets to "", and Tauri treats a set APPLE_CERTIFICATE as a
  # certificate to import even when it is empty.
  unset "${required[@]}"
  APPLE_SIGNING_IDENTITY=- npm run --prefix app/ui tauri build -- --bundles app,dmg
  codesign --verify --deep --strict "$app"
  exit 0
fi

missing=()
for v in "${required[@]}"; do [ -n "${!v:-}" ] || missing+=("$v"); done
if [ ${#missing[@]} -gt 0 ]; then
  echo "::error::missing in the release environment: ${missing[*]}; a release must be signed and notarized"
  exit 1
fi

work=$(mktemp -d "${RUNNER_TEMP:-/tmp}/apple-sign.XXXXXX")
mnt="$work/mnt"
cleanup() {
  [ -d "$mnt" ] && hdiutil detach -quiet "$mnt" 2>/dev/null || true
  rm -rf "$work"
}
trap cleanup EXIT

# Tauri and notarytool read the key from a file. The runner is thrown away after the job.
key_path="$work/AuthKey_${APPLE_API_KEY}.p8"
(umask 077 && printf '%s' "$APPLE_API_KEY_P8" | base64 --decode >"$key_path")
grep -q 'BEGIN PRIVATE KEY' "$key_path" || { echo "::error::APPLE_API_KEY_P8 is not a base64 .p8 key"; exit 1; }
unset APPLE_API_KEY_P8
notary=(--key "$key_path" --key-id "$APPLE_API_KEY" --issuer "$APPLE_API_ISSUER")

# Checks what a user's Mac checks: the Developer ID team, the signature, the stapled ticket and
# Gatekeeper's verdict.
check_app() {
  local team
  team=$(codesign -dv "$1" 2>&1 | sed -n 's/^TeamIdentifier=//p')
  [ "$team" = "$APPLE_TEAM_ID" ] || { echo "::error::$1 is signed by team '$team', not the release team"; exit 1; }
  codesign --verify --deep --strict "$1"
  xcrun stapler validate "$1"
  spctl --assess --type execute --verbose=2 "$1"
}

# Tauri imports the certificate into a temporary keychain, signs the app with the hardened runtime
# and Entitlements.plist, notarizes and staples the app, then signs the DMG. The identity is
# matched as a substring of the certificate's name, so a development certificate is rejected.
APPLE_SIGNING_IDENTITY="Developer ID Application" APPLE_API_KEY_PATH="$key_path" \
  npm run --prefix app/ui tauri build -- --bundles app,dmg
check_app "$app"

shopt -s nullglob
dmgs=("$dmg_dir"/*.dmg)
[ ${#dmgs[@]} -eq 1 ] || { echo "::error::expected one DMG in $dmg_dir, found ${#dmgs[@]}"; exit 1; }
dmg=${dmgs[0]}

# Tauri notarizes only the app; the DMG gets its own ticket so it opens offline too. notarytool
# exits 0 for a rejected ("Invalid") submission, so read the status and show Apple's log.
# Submit first and wait separately, so a timeout still prints the submission id.
result="$work/notary.json"
xcrun notarytool submit "$dmg" --output-format json "${notary[@]}" >"$result"
id=$(plutil -extract id raw -o - "$result" 2>/dev/null || true)
[ -n "$id" ] || { cat "$result"; echo "::error::notarytool returned no submission id"; exit 1; }
echo "notarization submission id for $(basename "$dmg"): $id"
xcrun notarytool wait "$id" --timeout 60m --output-format json "${notary[@]}" >"$result" || true
status=$(plutil -extract status raw -o - "$result" 2>/dev/null || true)
echo "notarization status: ${status:-unknown}"
if [ "$status" != Accepted ]; then
  cat "$result"
  xcrun notarytool log "$id" "${notary[@]}" || true
  echo "::error::Apple did not accept the DMG (submission $id, status '${status:-unknown}'); check it later with: xcrun notarytool info $id"
  exit 1
fi
xcrun stapler staple "$dmg"

codesign --verify --strict "$dmg"
xcrun stapler validate "$dmg"
spctl --assess --type open --context context:primary-signature --verbose=2 "$dmg"
# The copy people install is the one inside the DMG.
mkdir "$mnt"
hdiutil attach -readonly -nobrowse -mountpoint "$mnt" "$dmg" >/dev/null
check_app "$mnt/Tyst.app"
hdiutil detach -quiet "$mnt"
echo "Developer ID signed, notarized and stapled: $dmg"
