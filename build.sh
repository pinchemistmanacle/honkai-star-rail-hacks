#!/usr/bin/env bash
set -euo pipefail

BUILD="he39-5fda4d"
TOPICS=("core" "utils" "misc")

case "${1:-}" in
  --list|-l) printf '%s\n' "${TOPICS[@]}" ;;
  --build|-b) printf '%s\n' "$BUILD" ;;
  *) printf 'usage: %s {--list|--build}\n' "$(basename "$0")" >&2; exit 64 ;;
esac
# page-he39-5fda4d
# 6n9vfs
