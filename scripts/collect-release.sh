#!/usr/bin/env bash
# Gathers the packages for a release, checks that every platform is present, and writes
# SHA256SUMS and the release-notes header.
#
#   collect-release.sh <artifacts-dir> <out-dir> <label>
#
# <artifacts-dir> holds the downloaded package-* artifacts (flattened). Fails if any expected
# package is missing, so a release is never published without all platforms.
set -euo pipefail

src=${1:?artifacts dir}
out=${2:?output dir}
label=${3:?label, e.g. v0.1.0}
name=gpui-cross-platform

targets=(
  x86_64-pc-windows-msvc
  aarch64-apple-darwin
  x86_64-apple-darwin
  x86_64-unknown-linux-gnu
  aarch64-unknown-linux-gnu
)

mkdir -p "$out"
missing=0
expected=()
for t in "${targets[@]}"; do
  case $t in
    *linux*) ext=tar.gz ;;
    *) ext=zip ;;
  esac
  expected+=("$name-$label-$t.$ext")
done
expected+=("$name-$label-web.zip")

for f in "${expected[@]}"; do
  found=$(find "$src" -type f -name "$f" | head -n1)
  if [ -z "$found" ]; then
    echo "MISSING package: $f" >&2
    missing=1
  else
    cp "$found" "$out/$f"
  fi
done
[ "$missing" -eq 0 ] || { echo "Refusing to release: not every platform was built." >&2; exit 1; }

# Checksums are computed over the final files, in a fixed order.
(cd "$out" && sha256sum "${expected[@]}" > SHA256SUMS && sha256sum -c SHA256SUMS)

cat > "$out/release-notes-header.md" <<NOTES
## Downloads

| Platform | File |
|---|---|
| Windows x64 | \`$name-$label-x86_64-pc-windows-msvc.zip\` |
| macOS Apple Silicon | \`$name-$label-aarch64-apple-darwin.zip\` |
| macOS Intel | \`$name-$label-x86_64-apple-darwin.zip\` |
| Linux x64 | \`$name-$label-x86_64-unknown-linux-gnu.tar.gz\` |
| Linux ARM64 | \`$name-$label-aarch64-unknown-linux-gnu.tar.gz\` |
| Web (static site) | \`$name-$label-web.zip\` |

Verify a download with \`sha256sum -c SHA256SUMS --ignore-missing\` (or \`shasum -a 256 -c\` on macOS).

These builds are not code-signed or notarised. See the README for how to open them on macOS and Windows.

NOTES
echo "Collected ${#expected[@]} packages into $out"
