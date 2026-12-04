#!/usr/bin/env node
// Fails when a file disagrees with the version in Cargo.toml, or with `--tag vX.Y.Z`.

import { crateVersion, places, versionsAt } from "./release-manifests.mjs";

const version = crateVersion();
const problems = [];

const flag = process.argv.indexOf("--tag");
if (flag !== -1 && process.argv[flag + 1] !== `v${version}`) {
  problems.push(`tag ${process.argv[flag + 1]} does not match Cargo.toml ${version}`);
}
for (const place of places) {
  for (const found of versionsAt(place)) {
    if (found !== version) problems.push(`${place.path} has ${found}, Cargo.toml has ${version}`);
  }
}
if (problems.length) {
  console.error([...new Set(problems)].join("\n"));
  process.exit(1);
}
console.log(`All release manifests are at ${version}.`);
