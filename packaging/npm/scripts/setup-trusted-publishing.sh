#!/usr/bin/env bash
# Bootstrap npm trusted publishing for the splitfire-agent packages.
#
# For each package: publish a 0.0.0 placeholder if it does not exist yet (a trusted publisher can
# only be attached to an existing package), then attach the GitHub Actions publisher for
# release-npm.yml. Safe to re-run: packages that already trust the workflow are skipped, and a
# package that fails does not stop the ones after it.
#
# The packages are the wrapper plus one per entry in packaging/npm/platforms.cjs, so a new
# platform needs no edit here.
#
# Run locally as a @splitfireai org member, never from CI. npm asks for an OTP per write; export
# NPM_CONFIG_OTP to pass one up front.
#
#   packaging/npm/scripts/setup-trusted-publishing.sh [--dry-run]
set -euo pipefail

# `npm trust` needs a newer npm than the one bundled with Node, so pin one through npx.
NPM="${NPM:-npx -y npm@11.21.1}"
REPO="SplitFireAI/splitfire-agent"
WORKFLOW="release-npm.yml"
SCOPE="@splitfireai"

dry_run=()
case "${1:-}" in
  "") ;;
  --dry-run) dry_run=(--dry-run) ;;
  *) echo "usage: $0 [--dry-run]" >&2; exit 2 ;;
esac

# $NPM is deliberately unquoted: it holds a command plus arguments.
# shellcheck disable=SC2086
npm_cmd() { $NPM "$@"; }

if ! npm_cmd whoami >/dev/null 2>&1; then
  echo "Not logged in to npm. Run 'npm login' first." >&2
  exit 1
fi

platforms=$(node -e 'console.log(require(process.argv[1]).map((p) => p.suffix).join(" "))' \
  "$(cd "$(dirname "$0")/.." && pwd)/platforms.cjs")
packages=(agent)
for suffix in $platforms; do packages+=("agent-${suffix}"); done

failed=()
for name in "${packages[@]}"; do
  pkg="${SCOPE}/${name}"
  echo "== ${pkg}"

  # Only an E404 means "does not exist"; any other failure could be a registry problem.
  if view_output=$(npm_cmd view "${pkg}" version 2>&1); then
    echo "exists (latest ${view_output})"
  elif grep -q "E404" <<<"${view_output}"; then
    echo "not on npm yet, publishing a 0.0.0 placeholder"
    tmp=$(mktemp -d)
    printf '{\n  "name": "%s",\n  "version": "0.0.0",\n  "description": "Placeholder so a Trusted Publisher can be attached.",\n  "license": "Apache-2.0"\n}\n' "${pkg}" > "${tmp}/package.json"
    if ! (cd "${tmp}" && npm_cmd publish --access public --tag placeholder ${dry_run[@]+"${dry_run[@]}"}); then
      echo "placeholder publish failed for ${pkg}" >&2
      failed+=("${pkg}")
      rm -rf "${tmp}"
      continue
    fi
    rm -rf "${tmp}"
  else
    echo "npm view failed for ${pkg}:" >&2
    echo "${view_output}" >&2
    exit 1
  fi

  trust_output=$(npm_cmd trust list "${pkg}" --json 2>/dev/null || true)
  if grep -q "${REPO}" <<<"${trust_output}" && grep -q "${WORKFLOW}" <<<"${trust_output}"; then
    echo "already trusts ${REPO} ${WORKFLOW}, skipping"
    continue
  fi

  if ! npm_cmd trust github "${pkg}" --repo "${REPO}" --file "${WORKFLOW}" --allow-publish --yes \
    ${dry_run[@]+"${dry_run[@]}"}; then
    echo "trust github failed for ${pkg} (E409 means it is already set up; check 'trust list')" >&2
    failed+=("${pkg}")
  fi
done

if [ "${#failed[@]}" -gt 0 ]; then
  echo "Failed: ${failed[*]}" >&2
  exit 1
fi
echo "Done."
