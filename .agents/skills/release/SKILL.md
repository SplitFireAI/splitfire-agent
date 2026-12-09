---
name: release
description: Cut a tagged release of the splitfire-agent crate. Covers the version-bump checklist, the gate (fmt/clippy/test), fast-forwarding main, the annotated tag that fires the cross-platform release and crates.io workflows, and verifying the published GitHub release and crate. Use whenever the user asks to release, cut, tag, or publish a new splitfire-agent version.
allowed-tools: Read, Write, Edit, Glob, Grep, Bash
user-invocable: true
---

# Release

How to cut a `splitfire-agent` release. Releases are driven by git tags. Pushing a `v*` tag
starts one workflow, **CLI Release Crates.io** (`release-crates.yml`), which publishes the crate
and then dispatches the rest:

```text
release-crates.yml ─┬─ release-github.yml ── release-homebrew.yml, release-scoop.yml, release-winget.yml
                    ├─ release-npm.yml
                    ├─ release-pypi.yml
                    └─ release-nuget.yml
```

Homebrew, Scoop and winget wait for the GitHub release's `checksums.txt`. Every channel takes a
`tag` input, checks out that tag, and skips a version that is already published, so a failed one
can be re-run on its own: `gh workflow run release-<channel>.yml --ref <tag> -f tag=<tag>`.
A run uses the workflow file from its `--ref`; to pick up a workflow fix, pass the fixed branch
as `--ref` and keep the tag in `-f tag=`. Dispatching needs the workflow file on `main`.

crates.io, npm, PyPI and NuGet use **trusted publishing** (OIDC), so there is no token to rotate,
and each registry's policy names the workflow file: renaming one breaks its channel. The secrets
are `HOMEBREW_TAP_TOKEN`, `SCOOP_BUCKET_TOKEN`, `WINGET_ISSUE_TOKEN`, `WINGET_PR_TOKEN` and
`NUGET_USER` (the nuget.org profile name of the person who created the policy, not the
`SplitFireAI` organization; the organization name fails at `NuGet/login`).

Branch model: work lands on `development` (via PRs); `main` is the release branch;
every tag points at a commit that is on `main`. Previous tags were plain annotated
(not GPG-signed) tags authored by the maintainer, message `Release vX.Y.Z`.

---

## 0. One-time setup: the trusted publisher

Trusted publishing needs a publisher registered on crates.io **before** the first
tagged run. The crate must already be on crates.io (a first-ever publish still
needs a manual `cargo login` + `cargo publish`), and you must be a crate owner.
Then: crate page → **Settings → Trusted Publishing → Add → GitHub**:

- Repository owner: `SplitFireAI`
- Repository name: `splitfire-agent`
- Workflow filename: `release-crates.yml` (the bare filename, not a path)
- Environment: leave blank unless the job also declares `environment:`

The workflow filename is part of the trust claim, so renaming the workflow breaks
publishing until the crates.io config is updated to match — keep the two in sync.

The other channels, once each:

- **PyPI:** a (pending) trusted publisher for `splitfire-agent`, workflow `release-pypi.yml`.
- **NuGet:** a trusted publishing policy for `release-nuget.yml` with the glob `SplitFireAI.*`,
  and the `NUGET_USER` secret.
- **npm:** a trusted publisher can only be attached to a package that exists. Log in to the
  `splitfireai` org (`npm login`) and run `packaging/npm/scripts/setup-trusted-publishing.sh`
  (`--dry-run` first if you like). It publishes a `0.0.0` placeholder for any missing package and
  attaches a publisher for `release-npm.yml` with publish permission to the wrapper and every
  platform package listed in `packaging/npm/platforms.cjs`. It needs your OTP, so it runs from
  your machine, not CI. Run it again after adding a platform. Until every package has a
  publisher, the npm workflow fails with `E404 PUT`; re-run it afterwards and it skips what is
  published. `publish-first.sh <tag>` is the fallback that publishes real versions by hand.
- **Homebrew and Scoop:** `SplitFireAI/homebrew-tap` and `SplitFireAI/scoop-bucket`, and a token
  for each with write access to that repository only.

---

## 1. Confirm the version is bumped

The version bump often already landed with the feature PR, so check before adding a bump commit.

```sh
node scripts/check-release-versions.mjs
```

To bump: edit `version` in `Cargo.toml`, run `cargo build` to refresh `Cargo.lock`, then
`node scripts/sync-release-version.mjs`, which writes it into `packaging/registry/agent.json`, the npm
wrapper and the NuGet project (PyPI reads Cargo.toml). Commit on `development` (or the release
branch) before continuing.

The sync script doesn't touch the docs. Look for notes and version pins that this release makes
stale, such as "ships with the release after X.Y.Z", and fix them in the same commit:

```sh
git grep -nE 'release after|Until then|version = "[0-9]' -- README.md docs
```

## 2. Run the gate

CI runs exactly these three; run them locally and get them green before tagging. Use
`cargo` directly — this is a Rust crate, the global `rv` rule is Ruby-only.

```sh
cargo fmt -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## 3. Get the release commit onto main

`main` must fast-forward to the commit you're releasing (no merge commit, matching
history). Verify there is nothing on `main` that isn't on your source branch:

```sh
git log --oneline main..origin/main        # expect empty (main not ahead)
git log --oneline origin/main..development  # the commits you're about to release
```

Fast-forward `main` to the release commit (works without checking it out), then push:

```sh
git branch -f main development
git push origin main
```

## 4. Tag and push

Confirm your git identity and gh account are the maintainer's before tagging — the
`git-commit-signing` skill governs identity selection. Match the previous tag's
style: plain annotated, message `Release vX.Y.Z`. Pushing the tag is what fires the
release workflow, so push it last.

```sh
git tag -a vX.Y.Z -m "Release vX.Y.Z"
git push origin vX.Y.Z
```

## 5. Verify the published release

```sh
gh run list --limit 10                  # one "CLI Release ..." run per channel
gh release view vX.Y.Z
```

A green GitHub release has seven assets:
`splitfire-agent-{darwin-arm64,darwin-x64,linux-arm64,linux-x64}.tar.gz`,
`splitfire-agent-windows-{x64,arm64}.zip` and `checksums.txt`. Then check each registry:

```sh
curl -s -A splitfire-agent-release https://crates.io/api/v1/crates/splitfire-agent | jq -r .crate.max_version
npm view @splitfireai/agent version     # can lag a few minutes; check the platform packages too
curl -s https://pypi.org/pypi/splitfire-agent/json | jq -r .info.version
curl -s https://api.nuget.org/v3-flatcontainer/splitfireai.agent/index.json | jq -r '.versions[-1]'
gh api repos/SplitFireAI/homebrew-tap/commits --jq '.[0].commit.message'
gh api repos/SplitFireAI/scoop-bucket/commits --jq '.[0].commit.message'
```

winget goes through Microsoft's review, so its pull request can stay open for days.

---

## Notes

- A release is outward-facing and hard to reverse (public binaries, cached/indexed).
  The user asking to "release vX.Y.Z" authorizes it; still report faithfully if a
  gate step fails rather than tagging anyway.
- The GitHub release is created by `github-actions[bot]`, not the tagger. That's
  expected — the workflow uses `GITHUB_TOKEN`.
- Release notes are auto-generated from merged PRs since the previous tag
  (`--generate-notes`). There is no hand-written CHANGELOG file in this repo.
- crates.io is immutable and append-only: a version can be published exactly once,
  then only *yanked* (hidden from new resolves, existing lockfiles keep working) —
  never replaced or deleted. So the tag's `Cargo.toml` version must not already be on
  crates.io; any re-release needs a fresh version bump. The `ed-*` dependencies are
  already on crates.io, so no dependency needs publishing first. To publish manually
  instead of via CI: `cargo login` once (token from crates.io/settings/tokens), then
  `cargo publish --locked` from the tagged commit.
- `crates-io-auth-action` is pinned to `v1.0.5` deliberately: the action repo has
  no moving `v1` tag (only `v1.0.x`), so the `@v1` shown in the crates.io docs
  example fails to resolve. Bump the pin when a newer release lands.
- If a channel fails after the tag is pushed on something transient or on a secret or
  registry setting, re-run the failed jobs (`gh run rerun <run-id> --failed`). If the fix
  is in a workflow file, a re-run still uses the old file: merge the fix, bring it to
  `main`, and start a new run with
  `gh workflow run release-<channel>.yml --ref main -f tag=vX.Y.Z`. The tag still selects
  the sources, so a fix outside the workflow files does not reach that tag. The
  release-create step tolerates an existing release and `--clobber`s assets.
