#!/usr/bin/env bash
# Build the Linux x86_64 client and produce a package or a portable archive.
# Usage: bash packaging/linux/package.sh [appimage|arch|tar] [--out DIR] [--dry-run]
set -euo pipefail

caller_dir=$PWD
repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)
cd "$repo_root"

usage() {
  cat <<'EOF'
Usage: bash packaging/linux/package.sh [appimage|arch|tar] [--out DIR] [--dry-run]
  appimage  Build <out>/Reborn-<version>-x86_64.AppImage (default)
  arch      Build <out>/reborn-app-<version>-1-x86_64.pkg.tar.zst with makepkg
  tar       Build <out>/Reborn-<version>-x86_64.tar.gz (portable archive)
  --out DIR Write artifacts to DIR instead of dist/ (also REBORN_DIST=DIR).
            A path inside the repository must be ignored by Git, so prefer a
            directory outside the checkout.
  --dry-run Print the plan and check prerequisites without building anything
  --help    Show this help
EOF
}

mode=appimage
dry_run=0
out_dir=${REBORN_DIST:-$repo_root/dist}
while (( $# )); do
  case "$1" in
    appimage|arch|tar) mode=$1 ;;
    --out)
      (( $# >= 2 )) || { echo "--out needs a directory" >&2; exit 2; }
      shift
      out_dir=$1 ;;
    --out=*) out_dir=${1#--out=} ;;
    --dry-run) dry_run=1 ;;
    --help|-h) usage; exit 0 ;;
    *) usage >&2; exit 2 ;;
  esac
  shift
done

if [[ $(uname -m) != x86_64 ]]; then
  echo "Linux x86_64 is required (found $(uname -m))" >&2
  exit 2
fi

# Resolve the output directory to an absolute path (relative --out values are
# taken relative to the directory the script was invoked from).
if [[ $out_dir != /* ]]; then
  out_dir="$caller_dir/$out_dir"
fi
out_dir=$(cd -- "$(dirname -- "$out_dir")" 2>/dev/null && pwd -P || echo "$(dirname -- "$out_dir")")/$(basename -- "$out_dir")

# Never let an artifact land in a tracked path of the repository.
case "$out_dir/" in
  "$repo_root"/*)
    rel=${out_dir#"$repo_root"/}
    if git -C "$repo_root" rev-parse --git-dir >/dev/null 2>&1; then
      if ! git -C "$repo_root" check-ignore -q -- "$rel"; then
        echo "Refusing to write artifacts to $out_dir: not ignored by Git." >&2
        echo "Use --out with a directory outside the repository." >&2
        exit 1
      fi
    fi ;;
esac

version=$(cargo pkgid -p reborn-app | sed 's/.*[#@]//')
[[ -n $version ]] || { echo "Cannot resolve reborn-app version" >&2; exit 1; }

case "$mode" in
  appimage) artifact="$out_dir/Reborn-$version-x86_64.AppImage" ;;
  arch) artifact="$out_dir/reborn-app-$version-1-x86_64.pkg.tar.zst" ;;
  tar) artifact="$out_dir/Reborn-$version-x86_64.tar.gz" ;;
esac

if [[ $dry_run == 1 ]]; then
  printf 'Linux x86_64 package plan (no build performed)\n'
  printf '  Mode: %s\n  Version: %s\n' "$mode" "$version"
  printf '  Output: %s\n' "$artifact"
  case "$mode" in
    appimage)
      printf '  Steps: cargo build --locked --release -p reborn-app; bootstrap AppImage tools; stage AppDir; appimagetool\n'
      for cmd in cargo curl sha256sum; do
        command -v "$cmd" >/dev/null || { echo "Missing command: $cmd" >&2; exit 1; }
      done ;;
    arch)
      printf '  Steps: cargo build --locked --release -p reborn-app; stage PKGBUILD and files; makepkg --force --clean --nodeps\n'
      for cmd in cargo makepkg; do
        command -v "$cmd" >/dev/null || { echo "Missing command: $cmd" >&2; exit 1; }
      done ;;
    tar)
      printf '  Steps: cargo build --locked --release -p reborn-app; stage binary, desktop entry, icon and PKGBUILD; tar\n'
      for cmd in cargo tar gzip; do
        command -v "$cmd" >/dev/null || { echo "Missing command: $cmd" >&2; exit 1; }
      done ;;
  esac
  exit 0
fi

case "$mode" in
  arch) command -v makepkg >/dev/null || { echo "Missing command: makepkg (install base-devel on Arch)" >&2; exit 1; } ;;
  appimage) for cmd in curl sha256sum; do command -v "$cmd" >/dev/null || { echo "Missing command: $cmd" >&2; exit 1; }; done ;;
  tar) ;;
esac

cargo build --locked --release -p reborn-app
mkdir -p "$out_dir" target
dest=$out_dir
stage=$(mktemp -d "$repo_root/target/linux.XXXXXX")
trap 'rm -rf "$stage"' EXIT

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
      --runtime-file "$repo_root/target/tools/runtime" "$stage" "$artifact"
    ;;
  tar)
    bundle="$stage/Reborn-$version-x86_64"
    mkdir -p "$bundle"
    cp target/release/reborn-app "$bundle/reborn-app"
    cp packaging/linux/{reborn.desktop,reborn.svg,PKGBUILD} "$bundle/"
    sed -i "s/^pkgver=.*/pkgver=$version/" "$bundle/PKGBUILD"
    chmod a+x "$bundle/reborn-app"
    tar -C "$stage" -czf "$artifact" "Reborn-$version-x86_64"
    ;;
esac

[[ -f $artifact ]] || { echo "Expected artifact missing: $artifact" >&2; exit 1; }
sha256sum "$artifact"
echo "artifact ready: $artifact"
