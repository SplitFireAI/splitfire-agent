#!/usr/bin/env node
// Writes the version in Cargo.toml into every other file that repeats it. Run after a bump.

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { crateVersion, places, read, root, versionsAt } from "./release-manifests.mjs";

const version = crateVersion();
for (const place of places) {
  const text = read(place.path);
  versionsAt(place, text); // throws rather than silently leaving a stale version behind
  writeFileSync(join(root, place.path), text.replace(place.pattern, `$1${version}$3`));
}
console.log(`Synced ${version}.`);
