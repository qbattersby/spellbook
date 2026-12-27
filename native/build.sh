#!/bin/bash
set -euo pipefail

if (( $# < 1 || $# > 2 )); then
  echo "Usage: $0 <output directory> [built spellbook executable]" >&2
  exit 2
fi

src="$(cd "$(dirname "$0")" && pwd)"
out="$1"
app="$out/Spellbook.app"
icons="$out/Spellbook.iconset"
if [[ -e "$app" || -e "$icons" ]]; then
  echo "Use a fresh destination. Spellbook.app or Spellbook.iconset already exists in $out." >&2
  exit 1
fi

source "$src/sparkle.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
spellbook_sparkle "$work/sdk"
if (( $# == 2 )); then
  binary="$2"
else
  target="${CARGO_TARGET_DIR:-$src/target}"
  cargo rustc --manifest-path "$src/Cargo.toml" --locked --release --features updates \
    --bin spellbook --target-dir "$target" -- -C link-arg=-Wl,-rpath,@executable_path/../Frameworks
  binary="$target/release/spellbook"
fi
if [[ ! -f "$binary" || ! -x "$binary" ]]; then
  echo "Missing executable at $binary" >&2
  exit 1
fi

if ! otool -L "$binary" | grep -F '@rpath/Sparkle.framework/' >/dev/null; then
  echo 'This executable lacks the Sparkle updater. Run ./build.sh with just the output folder.' >&2
  exit 1
fi
/usr/bin/plutil -lint "$src/Info.plist"
mkdir -p "$out"
mkdir "$icons"
/usr/bin/xcrun swift "$src/render-icon.swift" "$src/src/skull.svg" "$icons"
mkdir "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$src/Info.plist" "$app/Contents/"
mkdir "$app/Contents/Frameworks"
/usr/bin/ditto "$SPARKLE_FRAMEWORK_DIR/Sparkle.framework" "$app/Contents/Frameworks/Sparkle.framework"
/usr/bin/install -m 755 "$binary" "$app/Contents/MacOS/Spellbook"
/usr/bin/iconutil --convert icns "$icons" --output "$app/Contents/Resources/Spellbook.icns"
cp "$src"/fonts/*-OFL.txt "$app/Contents/Resources/"
mkdir "$app/Contents/Resources/Notices"
cp "$SPARKLE_ROOT/LICENSE" "$app/Contents/Resources/Notices/SPARKLE.txt"
cp "$src"/../notices/{DEPENDENCIES.txt,KIT-SKILLS.txt,SOURCES.md} "$app/Contents/Resources/Notices/"
# Only published card IDs can enter the signed bundle. Personal recordings
# live in Application Support and are never read by the packaging step.
if [[ -d "$src/voices" && ! -L "$src/voices" ]]; then
  python3 - "$src" "$app/Contents/Resources/Voices" <<'VOICES'
import json, re, shutil, sys
from pathlib import Path

src, dest = map(Path, sys.argv[1:])
catalog = (src.parent / "catalog.js").read_text(encoding="utf-8")
cards = json.loads(catalog.split("const spellbookCards = ", 1)[1].strip().rstrip(";"))
for card in cards:
    key = card["id"]
    if key.startswith("personal-"):
        continue
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", key) or len(key) > 64:
        raise SystemExit(f"Invalid card ID: {key!r}")
    clip = src / "voices" / f"{key}.mp3"
    if not clip.is_symlink() and clip.is_file():
        dest.mkdir(exist_ok=True)
        shutil.copyfile(clip, dest / clip.name)
VOICES
fi
/usr/bin/codesign --force --sign - --timestamp=none "$app"
/usr/bin/codesign --verify --deep --strict --verbose "$app"
printf 'Built %s\n' "$app"
