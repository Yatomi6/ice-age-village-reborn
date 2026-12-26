#!/usr/bin/env bash
set -euo pipefail
[[ $(uname -m) == x86_64 ]] || exit 2
cargo build --locked --release -p reborn-app
mkdir -p dist target
dest=$PWD/dist
stage=$(mktemp -d "$PWD/target/linux.XXXXXX")
trap 'rm -rf "$stage"' EXIT
cp target/release/reborn-app packaging/linux/{reborn.desktop,reborn.svg,PKGBUILD} "$stage"
version=$(cargo pkgid -p reborn-app | sed 's/.*[#@]//')
sed -i "s/^pkgver=.*/pkgver=$version/" "$stage/PKGBUILD"
case ${1:-appimage} in
  arch)
    (cd "$stage" && PKGDEST="$dest" makepkg --force --clean --nodeps)
    ;;
  appimage)
    bash tools/infra/bootstrap.sh appimage
    rm "$stage/PKGBUILD"
    printf '%s\n' '#!/bin/sh' 'exec "$(dirname "$0")/reborn-app" "$@"' >"$stage/AppRun"
    chmod -R a+rX "$stage"
    chmod a+x "$stage/AppRun"
    ARCH=x86_64 VERSION="$version" target/tools/appimagetool --appimage-extract-and-run \
      --runtime-file "$PWD/target/tools/runtime" "$stage" "$dest/Reborn-$version-x86_64.AppImage"
    ;;
  *) exit 2 ;;
esac
