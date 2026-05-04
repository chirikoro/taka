#!/usr/bin/env bash
# Builds the Rust cdylib for every Android ABI, generates Kotlin bindings,
# and assembles the debug APK. Requires:
#   - Android SDK & NDK (set ANDROID_HOME, ANDROID_NDK_HOME)
#   - cargo-ndk: `cargo install cargo-ndk`
#   - rustup targets: aarch64-linux-android, x86_64-linux-android
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/platforms/android"

if ! command -v cargo-ndk >/dev/null 2>&1; then
  echo "error: cargo-ndk is not installed (cargo install cargo-ndk)" >&2
  exit 1
fi

# Ensure required Rust targets are present.
for target in aarch64-linux-android x86_64-linux-android; do
  rustup target add "$target" >/dev/null
done

# Gradle's `:app:preBuild` runs the Rust build & binding generation tasks.
./gradlew :app:assembleDebug "$@"
