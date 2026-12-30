#!/bin/sh
# Download the jd program for this computer, check it, and print where it is.
#   sh get.sh            the newest version
#   sh get.sh 0.5.0      that version (the same version always writes the same songs)
set -eu
version=${1:-latest}
base=${JANGDAN_URL:-https://github.com/midagedev/jangdan/releases}
home=${JANGDAN_HOME:-$HOME/.local/share/jangdan}
ext=
case "$(uname -s) $(uname -m)" in
  "Darwin arm64") target=aarch64-apple-darwin ;;
  "Darwin x86_64") target=x86_64-apple-darwin ;;
  "Linux x86_64") target=x86_64-unknown-linux-musl ;;
  "Linux aarch64" | "Linux arm64") target=aarch64-unknown-linux-musl ;;
  MINGW*x86_64 | MSYS*x86_64 | CYGWIN*x86_64) target=x86_64-pc-windows-msvc ext=.exe ;;
  *) echo "No ready-made jd for $(uname -s) $(uname -m). Build it: cargo build --release" >&2; exit 1 ;;
esac
if [ "$version" = latest ]; then from=$base/latest/download; else from=$base/download/jd-v$version; fi
name=jd-$target$ext
dir=$home/$version
if [ "$version" != latest ] && [ -x "$dir/jd$ext" ]; then echo "$dir/jd$ext"; exit 0; fi
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
curl -fsSL -o "$tmp/$name" "$from/$name"
curl -fsSL -o "$tmp/SHA256SUMS" "$from/SHA256SUMS"
want=$(awk -v n="$name" '{ sub(/^\*/, "", $2) } $2 == n { print $1 }' "$tmp/SHA256SUMS")
if command -v sha256sum > /dev/null; then got=$(sha256sum "$tmp/$name"); else got=$(shasum -a 256 "$tmp/$name"); fi
if [ -z "$want" ] || [ "${got%% *}" != "$want" ]; then echo "The download does not match its checksum. Nothing was installed." >&2; exit 1; fi
mkdir -p "$dir"
chmod +x "$tmp/$name"
mv "$tmp/$name" "$dir/jd$ext"
echo "$dir/jd$ext"
