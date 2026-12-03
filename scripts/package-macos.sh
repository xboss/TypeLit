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

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "This script requires macOS." >&2
    exit 1
fi

if ! command -v jq >/dev/null 2>&1; then
    echo "jq is required. Install it with: brew install jq" >&2
    exit 1
fi

# Validate packaging inputs before compiling

plutil -lint "$ROOT/packaging/macos/Info.plist"
test -s "$ROOT/packaging/macos/AppIcon.icns"

export MACOSX_DEPLOYMENT_TARGET="$(/usr/libexec/PlistBuddy \
    -c "Print :LSMinimumSystemVersion" \
    "$ROOT/packaging/macos/Info.plist")"

# Read version from Cargo.toml

VERSION="$(cargo metadata \
    --no-deps \
    --locked \
    --format-version 1 |
    jq -er --arg name "$APP_NAME" \
    '.packages[] | select(.name == $name) | .version')"

BUILD_NUMBER="${GITHUB_RUN_NUMBER:-1}"

if [[ "${GITHUB_REF_TYPE:-}" == "tag" && "${GITHUB_REF_NAME:-}" != "v$VERSION" ]]; then
    echo "Git tag does not match Cargo version: expected v$VERSION, got ${GITHUB_REF_NAME:-}" >&2
    exit 1
fi

build_target() {
    cargo build \
        --release \
        --locked \
        --bin "$BIN_NAME" \
        --target-dir "$TARGET" \
        --target "$1"
}

# 1. Build executable

echo "==> Building $APP_NAME $VERSION ($ARCH)..."

case "$ARCH" in
    native)
        cargo build \
            --release \
            --locked \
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

        # Verify Universal Binary architectures
        ARCHS="$(lipo -archs "$BINARY")"

        echo "==> Universal Binary architectures: $ARCHS"

        if [[ " $ARCHS " != *" arm64 "* ||
              " $ARCHS " != *" x86_64 "* ]]; then
            echo "Invalid Universal Binary: $ARCHS" >&2
            exit 1
        fi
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

# 5. Update application version

echo "==> Updating application version..."

PLIST="$CONTENTS/Info.plist"

/usr/libexec/PlistBuddy \
    -c "Set :CFBundleShortVersionString $VERSION" \
    "$PLIST"

/usr/libexec/PlistBuddy \
    -c "Set :CFBundleVersion $BUILD_NUMBER" \
    "$PLIST"

# 6. Copy optional assets

if [[ -d "$ROOT/assets" ]]; then
    echo "==> Copying assets..."
    ditto "$ROOT/assets" "$RESOURCES/assets"
fi

# 7. Validate application bundle

echo "==> Validating application bundle..."

plutil -lint "$PLIST"

EXECUTABLE="$(/usr/libexec/PlistBuddy \
    -c "Print :CFBundleExecutable" "$PLIST")"

if [[ "$EXECUTABLE" != "$BIN_NAME" ]]; then
    echo "CFBundleExecutable mismatch: $EXECUTABLE" >&2
    exit 1
fi

test -x "$MACOS/$EXECUTABLE"

# 8. Inspect dependencies

echo "==> Dynamic library dependencies..."

otool -L "$MACOS/$BIN_NAME"

# 9. Code signing

echo "==> Signing application..."

codesign --force --sign - "$APP"

codesign --verify --strict --verbose=2 "$APP"

# 10. Build information

echo
echo "========================================"
echo "Build completed"
echo "========================================"
echo "Application:  $APP"
echo "Version:      $VERSION"
echo "Build number: $BUILD_NUMBER"
echo "Architecture: $(lipo -archs "$MACOS/$BIN_NAME")"
echo "Size:         $(du -sh "$APP" | cut -f1)"
echo "========================================"
