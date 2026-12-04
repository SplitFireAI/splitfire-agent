// Finds the native binary bundled for this platform and runs it with this process's arguments,
// standard streams and exit code. Editors speak ACP over those streams.

using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.InteropServices;

const string CommandName = "splitfire-agent";

string operatingSystem = OperatingSystem.IsWindows() ? "windows" : OperatingSystem.IsMacOS() ? "darwin" : "linux";
string architecture = RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();
string runtime = $"{operatingSystem}-{architecture}";
string executable = Path.Combine(
    AppContext.BaseDirectory, "native", runtime, OperatingSystem.IsWindows() ? $"{CommandName}.exe" : CommandName);

if (!File.Exists(executable))
{
    Console.Error.WriteLine($"{CommandName}: this package has no binary for {runtime}.");
    return 1;
}

try
{
    if (!OperatingSystem.IsWindows())
    {
        // NuGet packages don't keep the executable bit.
        UnixFileMode mode = File.GetUnixFileMode(executable);
        UnixFileMode run = UnixFileMode.UserExecute | UnixFileMode.GroupExecute | UnixFileMode.OtherExecute;
        if ((mode & run) != run)
        {
            File.SetUnixFileMode(executable, mode | run);
        }
    }

    ProcessStartInfo start = new(executable) { UseShellExecute = false };
    foreach (string argument in args)
    {
        start.ArgumentList.Add(argument);
    }

    // Ctrl+C reaches the child too; stay alive until it decides what to do with it.
    Console.CancelKeyPress += (_, e) => e.Cancel = true;
    using Process process = Process.Start(start) ?? throw new Win32Exception($"Failed to start {CommandName}.");
    using PosixSignalRegistration terminate = PosixSignalRegistration.Create(PosixSignal.SIGTERM, context =>
    {
        context.Cancel = true;
        process.Kill();
    });
    await process.WaitForExitAsync();
    return process.ExitCode;
}
catch (Exception exception) when (exception is Win32Exception or IOException or UnauthorizedAccessException)
{
    Console.Error.WriteLine($"{CommandName}: {exception.Message}");
    return 1;
}
