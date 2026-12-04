#!/usr/bin/env node
// Renders packaging/npm/dist/agent-<suffix>/ around one platform's binary.

const fs = require("fs");
const path = require("path");
const platforms = require("../platforms.cjs");

const [suffix, version, binary] = process.argv.slice(2);
const platform = platforms.find((p) => p.suffix === suffix);
if (!platform || !version || !binary) {
    throw new Error("Usage: render-platform-package.cjs <suffix> <version> <binary-path>");
}

const name = `@splitfireai/agent-${suffix}`;
const directory = path.resolve(__dirname, "..", "dist", `agent-${suffix}`);
const executable = platform.os === "win32" ? "splitfire-agent.exe" : "splitfire-agent";

fs.mkdirSync(path.join(directory, "bin"), { recursive: true });
fs.copyFileSync(binary, path.join(directory, "bin", executable));
fs.chmodSync(path.join(directory, "bin", executable), 0o755);

const manifest = {
    name,
    version,
    description: `The ${suffix} binary of SplitFire AI Agent.`,
    license: "Apache-2.0",
    repository: { type: "git", url: "git+https://github.com/SplitFireAI/splitfire-agent.git" },
    os: [platform.os],
    cpu: [platform.cpu],
    ...(platform.os === "linux" ? { libc: ["glibc"] } : {}),
    files: ["bin"],
};
fs.writeFileSync(path.join(directory, "package.json"), `${JSON.stringify(manifest, null, 2)}\n`);
fs.writeFileSync(
    path.join(directory, "README.md"),
    `# ${name}

This package only holds the ${suffix} binary for [\`@splitfireai/agent\`](https://www.npmjs.com/package/@splitfireai/agent).
Install that one instead:

\`\`\`sh
npm install -g @splitfireai/agent
\`\`\`
`,
);
console.log(directory);
