// The platform packages, one per release target. `asset` is the GitHub release archive's suffix.
module.exports = [
    { suffix: "darwin-arm64", os: "darwin", cpu: "arm64", asset: "darwin-arm64" },
    { suffix: "darwin-x64", os: "darwin", cpu: "x64", asset: "darwin-x64" },
    { suffix: "linux-arm64", os: "linux", cpu: "arm64", asset: "linux-arm64" },
    { suffix: "linux-x64", os: "linux", cpu: "x64", asset: "linux-x64" },
    { suffix: "windows-x64", os: "win32", cpu: "x64", asset: "windows-x64" },
    { suffix: "windows-arm64", os: "win32", cpu: "arm64", asset: "windows-arm64" },
];
