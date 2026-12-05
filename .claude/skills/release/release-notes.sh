#!/usr/bin/env bash
# Release notes for every version since the last published release, newest first,
# built from the CHANGELOG.md sections with `node scripts/version.mjs notes`.
# Used by the release skill (SKILL.md next to this file).
#
#   bash .claude/skills/release/release-notes.sh X.Y.Z [LAST]
#
# X.Y.Z is the version being released. LAST is the last published version; by
# default, the newest non-draft release on GitHub. Prints Markdown to stdout.
set -eo pipefail
cd "$(git rev-parse --show-toplevel)"

version=$1
if [ -z "$version" ]; then
  echo "usage: release-notes.sh X.Y.Z [LAST]" >&2
  exit 1
fi
last=${2:-$(gh release list --exclude-drafts --limit 1 --json tagName -q '.[0].tagName // ""')}
last=${last#v}

# CHANGELOG versions from X.Y.Z down to LAST (not included), newest first.
versions=()
started=
for v in $(sed -nE 's/^## \[([0-9]+\.[0-9]+\.[0-9]+)\].*/\1/p' CHANGELOG.md); do
  [ "$v" = "$last" ] && break
  [ -n "$started" ] || [ "$v" = "$version" ] || continue
  started=1
  versions+=("$v")
done
if [ ${#versions[@]} -eq 0 ]; then
  echo "missing \"## [$version]\" section in CHANGELOG.md" >&2
  exit 1
fi

# Only one version: its section as it is, like scripts/release.mjs writes it.
if [ ${#versions[@]} -eq 1 ]; then
  node scripts/version.mjs notes "$version"
  exit 0
fi

# Several versions: a first line that lists the older ones (oldest first), then one
# "## X.Y.Z" heading per version, with its "### Added"… headings one level down.
older=""
for ((i = ${#versions[@]} - 1; i >= 1; i--)); do
  v=${versions[$i]}
  if [ -z "$older" ]; then
    older=$v
  elif [ "$i" -eq 1 ]; then
    older="$older and $v"
  else
    older="$older, $v"
  fi
done
if [ -n "$last" ]; then
  echo "First published version since $last: it also includes the changes in $older."
else
  echo "It also includes the changes in $older."
fi

for v in "${versions[@]}"; do
  printf '\n## %s\n\n' "$v"
  node scripts/version.mjs notes "$v" | sed 's/^### /#### /'
done
