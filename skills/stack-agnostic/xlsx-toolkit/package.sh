#!/usr/bin/env bash
# Package the skill as a distributable .skill file (zip archive).
# Excludes cargo build output, .git, and any prior .skill.
#
# Usage:
#   ./package.sh [output-dir]    # defaults to current directory
set -euo pipefail

SKILL_DIR="$(cd "$(dirname "$0")" && pwd)"
SKILL_NAME="$(basename "$SKILL_DIR")"
OUT_DIR="${1:-$PWD}"
OUT_FILE="$OUT_DIR/$SKILL_NAME.skill"

# Sanity: SKILL.md and at least one prebuilt must exist.
if [ ! -f "$SKILL_DIR/SKILL.md" ]; then
  echo "error: $SKILL_DIR/SKILL.md missing" >&2
  exit 1
fi
if ! ls "$SKILL_DIR"/bin/*/xlsx-toolkit >/dev/null 2>&1; then
  echo "warning: no prebuilt binaries under bin/<target>/ — packaging source-only" >&2
fi

rm -f "$OUT_FILE"

# zip with the skill folder name as the archive root, mirroring the official packager.
cd "$(dirname "$SKILL_DIR")"
zip -qr "$OUT_FILE" "$SKILL_NAME" \
  -x "$SKILL_NAME/target/*" \
  -x "$SKILL_NAME/.git/*" \
  -x "$SKILL_NAME/*.skill" \
  -x "$SKILL_NAME/.DS_Store" \
  -x "$SKILL_NAME/**/.DS_Store" \
  -x "$SKILL_NAME/**/__pycache__/*" \
  -x "$SKILL_NAME/**/*.pyc"

size="$(du -h "$OUT_FILE" | cut -f1)"
echo "wrote $OUT_FILE ($size)"
echo
echo "contents:"
unzip -l "$OUT_FILE" | awk 'NR>3 && $NF != "" && $1 ~ /^[0-9]+$/ {print "  " $NF}' | sort
