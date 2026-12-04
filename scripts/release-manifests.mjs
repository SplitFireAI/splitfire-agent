// The files that repeat the version from Cargo.toml, shared by the sync and check scripts.

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

export const root = join(dirname(fileURLToPath(import.meta.url)), "..");
export const read = (path) => readFileSync(join(root, path), "utf8");

export function crateVersion() {
  const match = read("Cargo.toml").match(/^version = "([^"]+)"/m);
  if (!match) throw new Error("Cargo.toml has no package version");
  return match[1];
}

/** Each place a version is written. `pattern` captures what comes before and after it. */
export const places = [
  { path: "Cargo.lock", pattern: /(name = "splitfire-agent"\r?\nversion = ")([^"]+)(")/g, count: 1 },
  { path: "packaging/registry/agent.json", pattern: /("version": ")([^"]+)(")/g, count: 1 },
  { path: "packaging/registry/agent.json", pattern: /(releases\/download\/v)([^/]+)(\/)/g, count: 5 },
  { path: "packaging/npm/agent/package.json", pattern: /("version": ")([^"]+)(")/g, count: 1 },
  {
    path: "packaging/npm/agent/package-lock.json",
    pattern: /("name": "@splitfireai\/agent",\s+"version": ")([^"]+)(")/g,
    count: 2,
  },
  {
    path: "packaging/nuget/splitfire-agent/SplitFireAI.Agent.csproj",
    pattern: /(<PackageVersion>)([^<]+)(<\/PackageVersion>)/g,
    count: 1,
  },
];

/** The versions found at `place`, after checking the pattern still matches as often as expected. */
export function versionsAt(place, text = read(place.path)) {
  const found = [...text.matchAll(place.pattern)].map((match) => match[2]);
  if (found.length !== place.count) {
    throw new Error(`${place.path}: expected ${place.count} matches of ${place.pattern}, found ${found.length}`);
  }
  return found;
}
