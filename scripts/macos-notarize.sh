#!/usr/bin/env bash
# Developer ID signing and notarization for the macOS release downloads.
#
#   scripts/macos-notarize.sh setup            import the certificate and the API key (CI only)
#   scripts/macos-notarize.sh sign PATH...     sign with the Hardened Runtime and a secure timestamp
#   scripts/macos-notarize.sh notarize PATH    submit to Apple, wait, and staple where possible
#   scripts/macos-notarize.sh cleanup          delete the temporary keychain and key (CI only)
#
# The release workflow's notarize job runs these in order. `sign` and `notarize`
# also work on your own Mac, with the certificate in the login keychain and
# NOTARY_KEYCHAIN_PROFILE set to a profile from `xcrun notarytool store-credentials`.
#
# `setup` reads these repository secrets:
#   MACOS_CERTIFICATE_P12_BASE64  the "Developer ID Application" certificate and its
#                                 private key, exported as .p12 and base64-encoded
#   MACOS_CERTIFICATE_PASSWORD    the password the .p12 was exported with
#   APPLE_API_KEY_P8_BASE64       the App Store Connect API key (AuthKey_<id>.p8), base64-encoded
# and writes MACOS_KEYCHAIN, MACOS_SIGN_IDENTITY and APPLE_API_KEY_PATH to $GITHUB_ENV.
#
# `sign` uses MACOS_SIGN_IDENTITY (default: the first "Developer ID Application"
# identity in the keychain search list) and, if set, MACOS_ENTITLEMENTS (a .plist).
#
# `notarize` authenticates with APPLE_API_KEY_PATH, APPLE_API_KEY_ID and
# APPLE_API_ISSUER_ID, or with NOTARY_KEYCHAIN_PROFILE. What it does depends on PATH:
#   .app        zipped and submitted, then the ticket is stapled to the bundle
#   .dmg, .pkg  submitted as is, then stapled
#   .zip        submitted as is; nothing to staple (staple the .app inside first instead)
#   anything else (a bare executable) zipped and submitted. A bare executable can't
#               hold a ticket, so Gatekeeper looks it up online on first launch.
set -euo pipefail

die() {
    echo "::error::$*" >&2
    exit 1
}

# Apple's intermediate for Developer ID certificates issued since 2019. Runner
# images usually have it already; importing it again is harmless.
DEVELOPER_ID_CA_URL="https://www.apple.com/certificateauthority/DeveloperIDG2CA.cer"

setup() {
    local name
    for name in MACOS_CERTIFICATE_P12_BASE64 MACOS_CERTIFICATE_PASSWORD \
        APPLE_API_KEY_P8_BASE64 APPLE_API_KEY_ID APPLE_API_ISSUER_ID; do
        [[ -n "${!name:-}" ]] || die "The repository secret ${name} is missing (see scripts/macos-notarize.sh)."
    done
    [[ -n "${GITHUB_ENV:-}" && -n "${RUNNER_TEMP:-}" ]] || die "setup only runs in GitHub Actions."

    local keychain="${RUNNER_TEMP}/signing.keychain-db"
    local password p12="${RUNNER_TEMP}/certificate.p12" ca="${RUNNER_TEMP}/DeveloperIDG2CA.cer"
    password="$(openssl rand -base64 24)"

    security create-keychain -p "$password" "$keychain"
    # Lock after 6 hours rather than the default 5 minutes, so a slow
    # notarization doesn't leave the key locked for the next signature.
    security set-keychain-settings -lut 21600 "$keychain"
    security unlock-keychain -p "$password" "$keychain"

    base64 --decode <<<"$MACOS_CERTIFICATE_P12_BASE64" >"$p12"
    security import "$p12" -k "$keychain" -f pkcs12 -P "$MACOS_CERTIFICATE_PASSWORD" -T /usr/bin/codesign
    rm -f "$p12"
    if curl -fsSL --retry 3 -o "$ca" "$DEVELOPER_ID_CA_URL"; then
        security import "$ca" -k "$keychain" >/dev/null || true
    fi
    # Lets codesign use the key without a confirmation dialog.
    security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$password" "$keychain" >/dev/null

    # Put the keychain first in the search list, keeping the existing ones.
    local existing=()
    while IFS= read -r line; do
        line="${line#"${line%%[![:space:]]*}"}"
        existing+=("${line//\"/}")
    done < <(security list-keychains -d user)
    security list-keychains -d user -s "$keychain" "${existing[@]}"

    local identity
    identity="$(security find-identity -v -p codesigning "$keychain" |
        awk '/"Developer ID Application: / { print $2; exit }')"
    [[ -n "$identity" ]] || die "The .p12 holds no valid \"Developer ID Application\" identity."
    security find-identity -v -p codesigning "$keychain"

    local key="${RUNNER_TEMP}/AuthKey_${APPLE_API_KEY_ID}.p8"
    base64 --decode <<<"$APPLE_API_KEY_P8_BASE64" >"$key"
    chmod 600 "$key"

    {
        echo "MACOS_KEYCHAIN=${keychain}"
        echo "MACOS_SIGN_IDENTITY=${identity}"
        echo "APPLE_API_KEY_PATH=${key}"
    } >>"$GITHUB_ENV"
}

identity() {
    if [[ -n "${MACOS_SIGN_IDENTITY:-}" ]]; then
        echo "$MACOS_SIGN_IDENTITY"
        return
    fi
    local found
    found="$(security find-identity -v -p codesigning |
        awk '/"Developer ID Application: / { print $2; exit }')"
    [[ -n "$found" ]] || die "No \"Developer ID Application\" identity in the keychain."
    echo "$found"
}

sign() {
    [[ $# -gt 0 ]] || die "usage: $0 sign PATH..."
    local id path
    id="$(identity)"
    local args=(--force --timestamp --sign "$id")
    for path in "$@"; do
        [[ -e "$path" ]] || die "No such file: ${path}"
        case "$path" in
            # A disk image or installer has no code of its own, so no runtime flags.
            *.dmg | *.pkg) codesign "${args[@]}" "$path" ;;
            *)
                local extra=(--options runtime)
                if [[ -n "${MACOS_ENTITLEMENTS:-}" ]]; then
                    extra+=(--entitlements "$MACOS_ENTITLEMENTS")
                fi
                codesign "${args[@]}" "${extra[@]}" "$path"
                ;;
        esac
        codesign --verify --strict --verbose=2 "$path"
        codesign --display --verbose=2 "$path" 2>&1 | grep -E '^(Authority|TeamIdentifier|Timestamp|Runtime Version)=' || true
    done
}

notary_auth() {
    if [[ -n "${NOTARY_KEYCHAIN_PROFILE:-}" ]]; then
        auth=(--keychain-profile "$NOTARY_KEYCHAIN_PROFILE")
    else
        local name
        for name in APPLE_API_KEY_PATH APPLE_API_KEY_ID APPLE_API_ISSUER_ID; do
            [[ -n "${!name:-}" ]] || die "${name} is not set (run setup, or set NOTARY_KEYCHAIN_PROFILE)."
        done
        auth=(--key "$APPLE_API_KEY_PATH" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER_ID")
    fi
}

# Submits one file and waits for Apple's verdict. Prints the log and fails
# unless the status is Accepted.
submit() {
    local file="$1" result id status
    local auth=()
    notary_auth
    result="$(mktemp)"
    echo "Submitting $(basename "$file") for notarization…"
    # notarytool can exit 0 with status Invalid, so the JSON decides.
    xcrun notarytool submit "$file" "${auth[@]}" --wait --timeout 1h --output-format json >"$result" || true
    cat "$result"
    echo
    id="$(plutil -extract id raw -o - "$result" 2>/dev/null || true)"
    status="$(plutil -extract status raw -o - "$result" 2>/dev/null || true)"
    rm -f "$result"
    if [[ -n "$id" ]]; then
        # The log lists any warnings even when the submission is accepted.
        xcrun notarytool log "$id" "${auth[@]}" || true
    fi
    [[ "$status" == "Accepted" ]] || die "Notarization of $(basename "$file") ended with status '${status:-unknown}'."
}

staple() {
    xcrun stapler staple "$1"
    xcrun stapler validate "$1"
}

notarize() {
    [[ $# -eq 1 ]] || die "usage: $0 notarize PATH"
    local path="${1%/}" tmp
    [[ -e "$path" ]] || die "No such file: ${path}"
    tmp="$(mktemp -d)"
    case "$path" in
        *.app)
            ditto -c -k --keepParent "$path" "${tmp}/submission.zip"
            submit "${tmp}/submission.zip"
            staple "$path"
            spctl --assess --type execute --verbose=2 "$path"
            ;;
        *.dmg)
            submit "$path"
            staple "$path"
            spctl --assess --type open --context context:primary-signature --verbose=2 "$path"
            ;;
        *.pkg)
            submit "$path"
            staple "$path"
            spctl --assess --type install --verbose=2 "$path"
            ;;
        *.zip)
            submit "$path"
            ;;
        *)
            ditto -c -k --keepParent "$path" "${tmp}/submission.zip"
            submit "${tmp}/submission.zip"
            echo "$(basename "$path") is notarized. A bare executable can't be stapled," \
                "so Gatekeeper checks the ticket online the first time it runs."
            ;;
    esac
    rm -rf "$tmp"
}

cleanup() {
    if [[ -n "${MACOS_KEYCHAIN:-}" ]]; then
        security delete-keychain "$MACOS_KEYCHAIN" 2>/dev/null || true
    fi
    if [[ -n "${APPLE_API_KEY_PATH:-}" ]]; then
        rm -f "$APPLE_API_KEY_PATH"
    fi
}

command="${1:-}"
shift || true
case "$command" in
    setup) setup ;;
    sign) sign "$@" ;;
    notarize) notarize "$@" ;;
    cleanup) cleanup ;;
    *)
        echo "usage: $0 setup | sign PATH... | notarize PATH | cleanup" >&2
        exit 2
        ;;
esac
