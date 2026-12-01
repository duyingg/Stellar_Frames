#!/usr/bin/env bash
set -euo pipefail

if [[ "$(uname -s)" != Darwin ]]; then
    echo "This script requires macOS with Xcode Command Line Tools." >&2
    exit 1
fi
project="$(cd "$(dirname "$0")/.." && pwd)"
cd "$project"
dependency_root="${CHATGPT_DEPENDENCE:-$HOME/Library/Caches/stellar-frames/dependence}"
export CARGO_HOME="${CARGO_HOME:-$dependency_root/cache/rust/cargo}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$dependency_root/cache/projects/Earth/rust-target}"
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-11.0}"
mkdir -p "$CARGO_HOME" "$CARGO_TARGET_DIR"

version="$(python3 -c 'import re; print(re.search(r"^version = \"([^\"]+)\"", open("Cargo.toml").read(), re.M).group(1))')"
if [[ -n "${STELLAR_PREBUILT_DIR:-}" ]]; then
    binaries="$STELLAR_PREBUILT_DIR"
else
    rustup target add aarch64-apple-darwin x86_64-apple-darwin
    host_target="$(rustc -vV | awk '/^host:/ {print $2}')"
    cargo test --locked --target "$host_target"
    cargo build --release --locked --target aarch64-apple-darwin --target x86_64-apple-darwin
    binaries="$CARGO_TARGET_DIR"
fi
stage="$project/dist/StellarFrames-v$version-macOS-Universal"
app="$stage/星心说.app"
if [[ -e "$stage" ]]; then
    echo "Package destination already exists: $stage" >&2
    exit 1
fi
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create "$binaries/aarch64-apple-darwin/release/stellar-frames" \
    "$binaries/x86_64-apple-darwin/release/stellar-frames" \
    -output "$app/Contents/MacOS/stellar-frames"
chmod 755 "$app/Contents/MacOS/stellar-frames"
lipo -verify_arch arm64 x86_64 "$app/Contents/MacOS/stellar-frames"

icon_work="$(mktemp -d "$CARGO_TARGET_DIR/AppIcon.XXXXXX")"
iconset="$icon_work/AppIcon.iconset"
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" assets/branding/app.png --out "$iconset/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" assets/branding/app.png --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/AppIcon.icns"
python3 - "$app" "$version" "$MACOSX_DEPLOYMENT_TARGET" <<'PY'
import pathlib
import plistlib
import sys

app = pathlib.Path(sys.argv[1])
metadata = {
    "CFBundleDevelopmentRegion": "zh_CN",
    "CFBundleDisplayName": "星心说 · stellar frames",
    "CFBundleName": "星心说",
    "CFBundleIdentifier": "io.github.duyingg.stellar-frames",
    "CFBundleExecutable": "stellar-frames",
    "CFBundleIconFile": "AppIcon.icns",
    "CFBundleInfoDictionaryVersion": "6.0",
    "CFBundlePackageType": "APPL",
    "CFBundleShortVersionString": sys.argv[2],
    "CFBundleVersion": sys.argv[2],
    "LSMinimumSystemVersion": sys.argv[3],
    "LSApplicationCategoryType": "public.app-category.education",
    "NSHighResolutionCapable": True,
    "NSPrincipalClass": "NSApplication",
}
with (app / "Contents/Info.plist").open("wb") as output:
    plistlib.dump(metadata, output)
(app / "Contents/PkgInfo").write_bytes(b"APPL????")
PY
codesign --force --sign - --timestamp=none "$app"
codesign --verify --deep --strict --verbose=2 "$app"
plutil -lint "$app/Contents/Info.plist"
cp docs/MACOS.md "$stage/使用说明.md"
cp LICENSE MODEL.md THIRD_PARTY.md TEXTURES.md "$stage/"
cp -R third-party-licenses "$stage/"
cp -R data "$stage/"
git rev-parse HEAD > "$stage/SOURCE-COMMIT.txt"
archive="$project/dist/StellarFrames-v$version-macOS-Universal.zip"
ditto -c -k --sequesterRsrc --keepParent "$stage" "$archive"
cd "$project/dist"
shasum -a 256 "$(basename "$archive")" > "StellarFrames-v$version-macOS-SHA256SUMS.txt"
printf '\n%s\n' "$archive"
