#!/bin/bash
# The official SPM distribution includes both the framework and signing tools.
spellbook_sparkle() {
  local sha cache archive tmp
  sha=a2117a9371eae8058cee212525e16c0613b553ab068e66e70642e3b0a3ef9628
  cache="${HOME}/Library/Caches/com.battersby.Spellbook/build/2.11.1"
  archive="$cache/Sparkle.zip"
  mkdir -p "$cache"
  if [[ ! -f "$archive" ]]; then
    tmp="$(mktemp "$cache/partial.XXXXXX")"
    curl -fsSL --proto '=https' --proto-redir '=https' \
      https://github.com/sparkle-project/Sparkle/releases/download/2.11.1/Sparkle-for-Swift-Package-Manager.zip -o "$tmp"
    mv "$tmp" "$archive"
  fi
  [[ "$(shasum -a 256 "$archive" | awk '{print $1}')" == "$sha" ]] || {
    echo "Unexpected Sparkle checksum in $archive" >&2
    return 1
  }
  # Only cache the archive. Extract all binaries, including signing tools,
  # into a fresh private directory owned and cleaned up by the caller.
  SPARKLE_ROOT="${1:?Provide a fresh extraction path}"
  mkdir -m 700 "$SPARKLE_ROOT"
  /usr/bin/ditto -x -k "$archive" "$SPARKLE_ROOT"
  export SPARKLE_FRAMEWORK_DIR="$SPARKLE_ROOT/Sparkle.xcframework/macos-arm64_x86_64"
  /usr/bin/codesign --verify --deep --strict "$SPARKLE_FRAMEWORK_DIR/Sparkle.framework"
}
