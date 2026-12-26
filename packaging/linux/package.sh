#!/usr/bin/env bash
# Build the Linux x86_64 client and produce a package or a portable archive.
# Usage: bash packaging/linux/package.sh [appimage|arch|tar] [--dry-run]
set -euo pipefail

repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)
cd "$repo_root"

usage() {
  cat <<'EOF'
Usage: bash packaging/linux/package.sh [appimage|arch|tar] [--dry-run]
  appimage  Build dist/Reborn-<version>-x86_64.AppImage (default)
  arch      Build dist/reborn-app-<version>-1-x86_64.pkg.tar.zst with makepkg
  tar       Build dist/Reborn-<version>-x86_64.tar.gz (portable archive)
  --dry-run Print the plan and check prerequisites without building anything
  --help    Show this help
EOF
}

mode=appimage
dry_run=0
for arg in "$@"; do
  case "$arg" in
    appimage|arch|tar) mode=$arg ;;
    --dry-run) dry_run=1 ;;
    --help|-h) usage; exit 0 ;;
    *) usage >&2; exit 2 ;;
  esac
done

if [[ $(uname -m) != x86_64 ]]; then
  echo "Linux x86_64 is required (found $(uname -m))" >&2
  exit 2
fi

if [[ $dry_run == 1 ]]; then
  version=$(cargo pkgid -p reborn-app | sed 's/.*[#@]//')
  printf 'Linux x86_64 package plan (no build performed)\n'
  printf '  Mode: %s\n  Version: %s\n' "$mode" "$version"
  case "$mode" in
    appimage)
      printf '  Output: dist/Reborn-%s-x86_64.AppImage\n' "$version"
      printf '  Steps: cargo build --locked --release -p reborn-app; bootstrap AppImage tools; stage AppDir; appimagetool\n'
      for cmd in cargo curl sha256sum; do
        command -v "$cmd" >/dev/null || { echo "Missing command: $cmd" >&2; exit 1; }
      done ;;
    arch)
      printf '  Output: dist/reborn-app-%s-1-x86_64.pkg.tar.zst\n' "$version"
      printf '  Steps: cargo build --locked --release -p reborn-app; stage PKGBUILD and files; makepkg --force --clean --nodeps\n'
      for cmd in cargo makepkg; do
        command -v "$cmd" >/dev/null || { echo "Missing command: $cmd" >&2; exit 1; }
      done ;;
    tar)
      printf '  Output: dist/Reborn-%s-x86_64.tar.gz\n' "$version"
      printf '  Steps: cargo build --locked --release -p reborn-app; stage binary, desktop entry, icon and PKGBUILD; tar\n'
      for cmd in cargo tar gzip; do
        command -v "$cmd" >/dev/null || { echo "Missing command: $cmd" >&2; exit 1; }
      done ;;
  esac
  exit 0
fi

case "$mode" in
  arch) command -v makepkg >/dev/null || { echo "Missing command: makepkg (install base-devel on Arch)" >&2; exit 1; } ;;
  appimage) ;;
  tar) ;;
esac

cargo build --locked --release -p reborn-app
mkdir -p dist target
dest=$repo_root/dist
stage=$(mktemp -d "$repo_root/target/linux.XXXXXX")
trap 'rm -rf "$stage"' EXIT
version=$(cargo pkgid -p reborn-app | sed 's/.*[#@]//')
[[ -n $version ]] || { echo "Cannot resolve reborn-app version" >&2; exit 1; }

case "$mode" in
  arch)
    cp target/release/reborn-app packaging/linux/{reborn.desktop,reborn.svg,PKGBUILD} "$stage"
    sed -i "s/^pkgver=.*/pkgver=$version/" "$stage/PKGBUILD"
    (cd "$stage" && PKGDEST="$dest" makepkg --force --clean --nodeps)
    ;;
  appimage)
    bash tools/infra/bootstrap.sh appimage
    cp target/release/reborn-app packaging/linux/{reborn.desktop,reborn.svg} "$stage"
    printf '%s\n' '#!/bin/sh' \
      'exec "${APPDIR:-$(dirname "$(readlink -f "$0")")}/reborn-app" "$@"' >"$stage/AppRun"
    chmod -R a+rX "$stage"
    chmod a+x "$stage/AppRun"
    ARCH=x86_64 VERSION="$version" target/tools/appimagetool --appimage-extract-and-run \
      --runtime-file "$repo_root/target/tools/runtime" "$stage" "$dest/Reborn-$version-x86_64.AppImage"
    ;;
  tar)
    bundle="$stage/Reborn-$version-x86_64"
    mkdir -p "$bundle"
    cp target/release/reborn-app "$bundle/reborn-app"
    cp packaging/linux/{reborn.desktop,reborn.svg,PKGBUILD} "$bundle/"
    sed -i "s/^pkgver=.*/pkgver=$version/" "$bundle/PKGBUILD"
    chmod a+x "$bundle/reborn-app"
    tar -C "$stage" -czf "$dest/Reborn-$version-x86_64.tar.gz" "Reborn-$version-x86_64"
    ;;
esac
echo "archive ready: $dest"
