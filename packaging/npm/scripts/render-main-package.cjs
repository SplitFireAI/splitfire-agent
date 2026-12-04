#!/usr/bin/env node
// Adds the platform packages to the wrapper's package.json. They're left out of the committed
// file so `npm ci` works before the version being released exists on npm.

const fs = require("fs");
const path = require("path");
const platforms = require("../platforms.cjs");

const file = path.resolve(__dirname, "..", "agent", "package.json");
const manifest = JSON.parse(fs.readFileSync(file, "utf8"));
manifest.optionalDependencies = Object.fromEntries(
    platforms.map((p) => [`@splitfireai/agent-${p.suffix}`, manifest.version]),
);
fs.writeFileSync(file, `${JSON.stringify(manifest, null, 2)}\n`);
