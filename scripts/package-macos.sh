#!/usr/bin/env bash

set -euo pipefail

APP_NAME="TypeLit"
BIN_NAME="TypeLit"
ARCH="${1:-native}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TARGET="$ROOT/target"
DIST="$ROOT/dist"

APP="$DIST/$APP_NAME.app"
CONTENTS="$APP/Contents"
MACOS="$CONTENTS/MacOS"
RESOURCES="$CONTENTS/Resources"

cd "$ROOT"

build_target() {
    cargo build \
        --release \
        --bin "$BIN_NAME" \
        --target-dir "$TARGET" \
        --target "$1"
}

# 1. Build executable

echo "==> Building $ARCH binary..."

case "$ARCH" in
    native)
        cargo build \
            --release \
            --bin "$BIN_NAME" \
            --target-dir "$TARGET"

        BINARY="$TARGET/release/$BIN_NAME"
        ;;

    arm64)
        build_target aarch64-apple-darwin
        BINARY="$TARGET/aarch64-apple-darwin/release/$BIN_NAME"
        ;;

    x86_64)
        build_target x86_64-apple-darwin
        BINARY="$TARGET/x86_64-apple-darwin/release/$BIN_NAME"
        ;;

    universal)
        build_target aarch64-apple-darwin
        build_target x86_64-apple-darwin

        mkdir -p "$TARGET/universal/release"

        BINARY="$TARGET/universal/release/$BIN_NAME"

        lipo -create \
            "$TARGET/aarch64-apple-darwin/release/$BIN_NAME" \
            "$TARGET/x86_64-apple-darwin/release/$BIN_NAME" \
            -output "$BINARY"
        ;;

    *)
        echo "Usage: $0 [native|arm64|x86_64|universal]" >&2
        exit 1
        ;;
esac

# 2. Create application bundle

echo "==> Creating application bundle..."

rm -rf "$APP"

mkdir -p "$MACOS"
mkdir -p "$RESOURCES"

# 3. Copy executable

echo "==> Copying executable..."

cp "$BINARY" "$MACOS/$BIN_NAME"

chmod +x "$MACOS/$BIN_NAME"

# 4. Copy metadata and icon

echo "==> Copying metadata..."

cp "$ROOT/packaging/macos/Info.plist" \
    "$CONTENTS/Info.plist"

cp "$ROOT/packaging/macos/AppIcon.icns" \
    "$RESOURCES/AppIcon.icns"

# 5. Copy assets

echo "==> Copying assets..."

ditto "$ROOT/assets" "$RESOURCES/assets"

# 6. Validate Info.plist

echo "==> Validating Info.plist..."

plutil -lint "$CONTENTS/Info.plist"

# 7. Code signing

echo "==> Signing application..."

codesign --force --sign - "$APP"

codesign --verify --strict --verbose=2 "$APP"

# 8. Build information

echo
echo "========================================"
echo "Build completed"
echo "========================================"
echo "Application: $APP"
echo "Architecture: $(lipo -archs "$MACOS/$BIN_NAME")"
echo "Size: $(du -sh "$APP" | cut -f1)"
echo "========================================"
