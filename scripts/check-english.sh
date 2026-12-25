#!/usr/bin/env bash
set -euo pipefail

# Enforce English-only policy across code, docs, and specs.
# Cyrillic is allowed only inside locales/ru.* translation packs.
if rg -n --pcre2 '[\x{0400}-\x{04FF}]' \
  --glob '!.git/**' \
  --glob '!target/**' \
  --glob '!locales/ru.*' \
  .; then
  echo "ERROR: Cyrillic text found outside locales/ru.*" >&2
  exit 1
fi

echo "OK: English-only check passed."
