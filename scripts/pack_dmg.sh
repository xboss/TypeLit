#!/usr/bin/env bash

set -euo pipefail

APP_NAME="TypeLit"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DIST="$ROOT/dist"

APP="$DIST/$APP_NAME.app"
DMG="$DIST/$APP_NAME.dmg"

# 1. Check application bundle

if [[ ! -d "$APP" ]]; then
    echo "Application not found: $APP" >&2
    exit 1
fi

echo "==> Verifying application..."

codesign --verify --strict --verbose=2 "$APP"

# 2. Create temporary staging directory

STAGING="$(mktemp -d "$DIST/.dmg.XXXXXX")"

trap 'rm -rf "$STAGING"' EXIT

CONTENTS="$STAGING/contents"
TEMP_DMG="$STAGING/$APP_NAME.dmg"

mkdir -p "$CONTENTS"

# 3. Copy application

echo "==> Preparing DMG contents..."

ditto "$APP" "$CONTENTS/$APP_NAME.app"

ln -s /Applications "$CONTENTS/Applications"

# 4. Create DMG

echo "==> Creating DMG..."

hdiutil create \
    -volname "$APP_NAME" \
    -srcfolder "$CONTENTS" \
    -ov \
    -format UDZO \
    "$TEMP_DMG"

# 5. Verify DMG

echo "==> Verifying DMG..."

hdiutil verify "$TEMP_DMG"

mv -f "$TEMP_DMG" "$DMG"

echo
echo "========================================"
echo "DMG completed"
echo "========================================"
echo "Package: $DMG"
echo "Size:    $(du -sh "$DMG" | cut -f1)"
echo "========================================"
