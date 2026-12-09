#!/usr/bin/env bash
# Fallback: publish real versions of every package by hand, from the binaries of a finished
# GitHub release. Normally use setup-trusted-publishing.sh instead, which publishes a placeholder
# and attaches the trusted publisher so CI can publish the real versions. Needs `gh`, `npm`
# (logged in to the splitfireai org) and Node.
#
#   packaging/npm/scripts/publish-first.sh v1.4.0            # publishes
#   packaging/npm/scripts/publish-first.sh v1.4.0 --dry-run  # packs only
set -euo pipefail

tag="${1:?usage: publish-first.sh <tag> [--dry-run]}"
version="${tag#v}"
dry_run="${2:-}"
cd "$(dirname "$0")/.."
node ../../scripts/check-release-versions.mjs --tag "$tag"

work=$(mktemp -d)
trap 'rm -rf "$work"; git checkout -q -- agent/package.json' EXIT
gh release download "$tag" --repo SplitFireAI/splitfire-agent --dir "$work" \
  --pattern 'splitfire-agent-*' --pattern checksums.txt
(cd "$work" && shasum -a 256 -c checksums.txt)

publish() {
  if npm view "$1@$version" version >/dev/null 2>&1; then
    echo "$1@$version is already on npm, skipping"
  else
    (cd "$2" && npm publish --access public ${dry_run:+--dry-run})
  fi
}

for suffix in $(node -e 'console.log(require("./platforms.cjs").map((p) => p.suffix).join(" "))'); do
  mkdir -p "$work/$suffix"
  if [ "$suffix" = "windows-x64" ]; then
    unzip -q "$work/splitfire-agent-$suffix.zip" -d "$work/$suffix"
    binary="$work/$suffix/splitfire-agent.exe"
  else
    tar -xzf "$work/splitfire-agent-$suffix.tar.gz" -C "$work/$suffix"
    binary="$work/$suffix/splitfire-agent"
  fi
  node scripts/render-platform-package.cjs "$suffix" "$version" "$binary" >/dev/null
  publish "@splitfireai/agent-$suffix" "dist/agent-$suffix"
done

(cd agent && npm ci && node ../scripts/render-main-package.cjs && npm run build)
publish "@splitfireai/agent" agent
