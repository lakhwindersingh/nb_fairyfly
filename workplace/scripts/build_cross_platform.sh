#!/usr/bin/env bash
set -euo pipefail

# Cross-platform local-only Percipience CLI builder for IDE plugins.
# Builds native binaries for macOS (arm64, x64), Linux (x64, arm64), and Windows (x64)
# and stages them under .nb/bin/platforms/<platform_key>/percipience[.exe].

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PLATFORMS_DIR="$REPO_ROOT/.nb/bin/platforms"
mkdir -p "$PLATFORMS_DIR"

if ! command -v cargo-zigbuild >/dev/null 2>&1 || ! command -v zig >/dev/null 2>&1; then
  echo "cargo-zigbuild and zig are required for cross-compilation."
  echo "Install with: brew install zig && cargo install cargo-zigbuild"
  exit 1
fi

build_target() {
  local platform_key="$1"
  local triple="$2"
  local bin_name="$3"

  echo "🔨 Building $platform_key ($triple)..."
  cargo zigbuild --release --target "$triple" -p percipience-cli --no-default-features --features local
  mkdir -p "$PLATFORMS_DIR/$platform_key"
  cp "$REPO_ROOT/target/$triple/release/$bin_name" "$PLATFORMS_DIR/$platform_key/$bin_name"
  if [[ "$bin_name" != *.exe ]]; then
    chmod +x "$PLATFORMS_DIR/$platform_key/$bin_name"
  fi
  echo "✅ Staged $PLATFORMS_DIR/$platform_key/$bin_name"
}

cd "$REPO_ROOT"
build_target "darwin-arm64" "aarch64-apple-darwin" "percipience"
build_target "darwin-x64"   "x86_64-apple-darwin"  "percipience"
build_target "linux-x64"    "x86_64-unknown-linux-gnu" "percipience"
build_target "linux-arm64"  "aarch64-unknown-linux-gnu" "percipience"
build_target "windows-x64"  "x86_64-pc-windows-gnu"  "percipience.exe"

# Stage host local-only binary so PackagerProvisioner::find_local_only_binary
# never falls back to the full saas-enabled binary.
cp "$PLATFORMS_DIR/darwin-arm64/percipience" "$REPO_ROOT/target/release/percipience-local"
cp "$PLATFORMS_DIR/darwin-arm64/percipience" "$REPO_ROOT/.nb/bin/percipience-local"
chmod +x "$REPO_ROOT/target/release/percipience-local" "$REPO_ROOT/.nb/bin/percipience-local"

echo "🎉 All cross-platform IDE binaries staged in $PLATFORMS_DIR"
