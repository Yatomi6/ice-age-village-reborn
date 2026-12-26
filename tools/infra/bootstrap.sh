#!/usr/bin/env bash
set -euo pipefail
mkdir -p target/tools
cd target/tools
fetch(){
  local path=$1 url=$2 sha=$3
  if ! echo "$sha  $path" | sha256sum --check --status 2>/dev/null; then
    curl -H 'Accept: application/octet-stream' -fsSL --retry 2 -o "$path.tmp" "$url"
    echo "$sha  $path.tmp" | sha256sum --check
    mv "$path.tmp" "$path"
  fi
}
case "${1:-}" in
  appimage)
    fetch appimagetool https://api.github.com/repos/AppImage/appimagetool/releases/assets/715388534 e8c1169c4af66c3184d7ee110713d4be04befe671fa358e2c1591ee840553b03
    fetch runtime https://api.github.com/repos/AppImage/type2-runtime/releases/assets/657374641 617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46
    chmod +x appimagetool ;;
  deny)
    fetch deny.tar.gz https://github.com/EmbarkStudios/cargo-deny/releases/download/0.22.3/cargo-deny-0.22.3-x86_64-unknown-linux-musl.tar.gz f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c
    tar xzf deny.tar.gz --strip-components=1 cargo-deny-0.22.3-x86_64-unknown-linux-musl/cargo-deny ;;
  *) exit 2 ;;
esac
