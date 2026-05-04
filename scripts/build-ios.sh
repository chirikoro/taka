#!/usr/bin/env bash
# Builds the Rust staticlib for every iOS architecture, packages it as an
# XCFramework, and emits Swift bindings into platforms/ios/Sources/TakaCore.
# Requires Xcode command-line tools and:
#   - rustup targets: aarch64-apple-ios, aarch64-apple-ios-sim, x86_64-apple-ios
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

PROFILE="release"
TARGETS=(aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios)
LIB_NAME="libtaka_hello.a"
PKG_DIR="$ROOT/platforms/ios"
FRAMEWORK_DIR="$PKG_DIR/Frameworks/TakaCoreFFI.xcframework"
SWIFT_OUT="$PKG_DIR/Sources/TakaCore"

for target in "${TARGETS[@]}"; do
  rustup target add "$target" >/dev/null
  cargo build --$PROFILE --target "$target" \
    -p taka-hello --no-default-features --features ios
done

# Generate Swift bindings (also emits the modulemap + .h header).
mkdir -p "$SWIFT_OUT"
cargo run --$PROFILE -p taka-core --features bindgen \
  --bin uniffi-bindgen -- \
  generate \
  --library "$ROOT/target/aarch64-apple-ios/$PROFILE/$LIB_NAME" \
  --language swift \
  --out-dir "$SWIFT_OUT"

# Assemble the simulator slice (lipo arm64+x86_64 into one fat archive).
SIM_LIB="$ROOT/target/sim/$LIB_NAME"
mkdir -p "$(dirname "$SIM_LIB")"
lipo -create \
  "$ROOT/target/aarch64-apple-ios-sim/$PROFILE/$LIB_NAME" \
  "$ROOT/target/x86_64-apple-ios/$PROFILE/$LIB_NAME" \
  -output "$SIM_LIB"

rm -rf "$FRAMEWORK_DIR"
xcodebuild -create-xcframework \
  -library "$ROOT/target/aarch64-apple-ios/$PROFILE/$LIB_NAME" \
  -headers "$SWIFT_OUT" \
  -library "$SIM_LIB" \
  -headers "$SWIFT_OUT" \
  -output "$FRAMEWORK_DIR"

echo "built XCFramework: $FRAMEWORK_DIR"
echo "next: open $PKG_DIR in Xcode and build the TakaApp target."
