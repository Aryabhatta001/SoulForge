using System;
using System.IO;
using Newtonsoft.Json;

namespace SoulForge.Fixture;

public class SampleWorker {
    [DllImport("kernel32.dll")]
    public static extern uint GetCurrentProcessId();

    public async Task ExecuteAsync() {
        File.Exists("input.txt");
        Environment.GetEnvironmentVariable("SOULFORGE_MODE");
    }
}
