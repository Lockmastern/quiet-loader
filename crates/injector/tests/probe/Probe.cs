using System;
using System.IO;

namespace InjectProbe
{
    public static class Entry
    {
        static int calls;
        // Appends to the file named by QUIET_PROBE so the test can see it ran.
        public static void Load() =>
            File.AppendAllText(Environment.GetEnvironmentVariable("QUIET_PROBE"), $"call {++calls};");

        public static void Fail() => throw new InvalidOperationException("probe failure");
    }
}
