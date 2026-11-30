#!/usr/bin/env bash
# Fails if the app ever gains a network, shell, broad file-system or updater
# capability. Run from the repository root (CI does), or pass a root dir.
#
# Checked:
#   - direct dependencies in every Cargo.toml and package.json
#   - permissions granted in src-tauri/capabilities/** and tauri.conf.json
#   - capabilities that expose IPC to remote (non-bundled) URLs
set -euo pipefail

root="${1:-.}"
fail=0

report() {
  echo "::error::$1"
  fail=1
}

manifests=("$root/Cargo.toml" "$root/core/Cargo.toml" "$root/src-tauri/Cargo.toml" "$root/package.json")
for f in "${manifests[@]}"; do
  [ -f "$f" ] || continue
  if hits=$(grep -nE 'tauri-plugin-(http|shell|fs|updater)|@tauri-apps/plugin-(http|shell|fs|updater)' "$f"); then
    report "forbidden plugin dependency in $f:"
    echo "$hits"
  fi
done

# Tauri reads every file under capabilities/ (any depth; json/json5/toml) and
# also accepts inline capabilities in tauri.conf.json, so scan all of them.
mapfile -t caps < <(find "$root/src-tauri/capabilities" -type f 2>/dev/null | sort)
if [ ${#caps[@]} -eq 0 ]; then
  report "no capability files found under $root/src-tauri/capabilities"
fi
[ -f "$root/src-tauri/tauri.conf.json" ] && caps+=("$root/src-tauri/tauri.conf.json")
for f in "${caps[@]}"; do
  if hits=$(grep -nE "[\"'](shell|http|fs|updater):[^/]" "$f"); then
    report "forbidden permission in $f:"
    echo "$hits"
  fi
  if hits=$(grep -nE "[\"']?remote[\"']?[[:space:]]*[:=]" "$f"); then
    report "capability in $f grants IPC to remote URLs:"
    echo "$hits"
  fi
done

if [ "$fail" -ne 0 ]; then
  echo "Forbidden plugin/permission check FAILED (see docs/release-checklist.md)."
  exit 1
fi
echo "Forbidden plugin/permission check passed."
