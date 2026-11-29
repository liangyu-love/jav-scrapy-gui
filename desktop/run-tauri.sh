#!/bin/zsh
# Auto-detect external toolchain if cargo/node aren't already on PATH.
if [[ -z "${RUSTUP_HOME}" && -d "/Volumes/fanxiang2T/tools/rustup" ]]; then
  export RUSTUP_HOME="/Volumes/fanxiang2T/tools/rustup"
fi
if [[ -z "${CARGO_HOME}" && -d "/Volumes/fanxiang2T/tools/cargo" ]]; then
  export CARGO_HOME="/Volumes/fanxiang2T/tools/cargo"
fi
if [[ -d "${CARGO_HOME:-/Volumes/fanxiang2T/tools/cargo}/bin" ]]; then
  export PATH="${CARGO_HOME:-/Volumes/fanxiang2T/tools/cargo}/bin:${PATH}"
fi
if [[ -d "/Volumes/fanxiang2T/tools/nodejs/bin" ]]; then
  export PATH="/Volumes/fanxiang2T/tools/nodejs/bin:${PATH}"
fi
# On ExFAT, macOS writes AppleDouble sidecars next to source files, and Tauri
# treats every file under capabilities/ as JSON. Harmless on APFS.
find "${0:A:h}/src-tauri" -name '._*' -delete
exec "${0:A:h}/node_modules/.bin/tauri" "$@"
