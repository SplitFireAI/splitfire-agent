#!/usr/bin/env node
// Finds the native binary for this platform and runs it. Editors speak ACP over its stdio, so
// the streams are inherited, and signals and the exit status pass straight through.

import { spawn } from "child_process";

function binaryPath(): string {
    const windows = process.platform === "win32";
    const os = windows ? "windows" : process.platform;
    const name = `@splitfireai/agent-${os}-${process.arch}`;
    try {
        return require.resolve(`${name}/bin/splitfire-agent${windows ? ".exe" : ""}`);
    } catch {
        console.error(
            `splitfire-agent: ${name} is not installed. There may be no binary for ${os}-${process.arch}, ` +
                "or npm skipped optional dependencies.",
        );
        process.exit(1);
    }
}

const child = spawn(binaryPath(), process.argv.slice(2), { stdio: "inherit" });
const signals = ["SIGINT", "SIGTERM", "SIGHUP"] as const;
for (const signal of signals) {
    process.on(signal, () => child.kill(signal));
}
child.on("error", (error) => {
    console.error(`splitfire-agent: ${error.message}`);
    process.exit(1);
});
child.on("exit", (code, signal) => {
    if (signal) {
        process.removeAllListeners(signal);
        process.kill(process.pid, signal);
    } else {
        process.exit(code ?? 1);
    }
});
