using System;
using System.Collections.Concurrent;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace QuietAgent
{
    /// <summary>
    /// Connects to the app's two pipes and retries while it is closed. Uses Win32 directly
    /// because Unity's Mono pipe classes are unreliable. Reads only when data is waiting,
    /// so the thread never blocks and cannot hold up the game when it quits.
    /// This file has no Unity references so it can be tested outside the game.
    /// </summary>
    public sealed class Pipes
    {
        const int MaxLine = 1024 * 1024; // A notification sound is about 180 KB.
        const int MaxQueued = 256;

        readonly ConcurrentQueue<string> incoming = new ConcurrentQueue<string>();
        readonly ConcurrentQueue<string> outgoing = new ConcurrentQueue<string>();
        readonly string commandName, telemetryName;
        volatile bool stopping, connected;
        volatile int session;

        public bool Connected => connected;
        /// <summary>Changes on every new connection.</summary>
        public int Session => session;

        public Pipes()
        {
            int pid = Process.GetCurrentProcess().Id;
            commandName = $@"\\.\pipe\quiet-loader-{pid}-cmd";
            telemetryName = $@"\\.\pipe\quiet-loader-{pid}-out";
            new Thread(Run) { IsBackground = true, Name = "QuietAgent pipes" }.Start();
        }

        public bool TryReceive(out string line) => incoming.TryDequeue(out line);

        public void Send(string line)
        {
            if (connected && outgoing.Count < MaxQueued) outgoing.Enqueue(line);
        }

        /// <summary>Sends what is queued, then disconnects.</summary>
        public void Stop() => stopping = true;

        void Run()
        {
            while (!stopping)
            {
                IntPtr commands = Open(commandName, GenericRead);
                if (commands != Invalid)
                {
                    IntPtr telemetry = Open(telemetryName, GenericWrite);
                    if (telemetry != Invalid)
                    {
                        Serve(commands, telemetry);
                        CloseHandle(telemetry);
                    }
                    CloseHandle(commands);
                }
                for (int i = 0; i < 10 && !stopping; i++) Thread.Sleep(50);
            }
        }

        void Serve(IntPtr commands, IntPtr telemetry)
        {
            while (outgoing.TryDequeue(out _)) { }
            while (incoming.TryDequeue(out _)) { }
            session++;
            connected = true;
            var buffer = new byte[4096];
            var pending = new System.IO.MemoryStream();
            while (true)
            {
                bool last = stopping;
                while (outgoing.TryDequeue(out var line))
                {
                    var bytes = Encoding.UTF8.GetBytes(line + "\n");
                    if (!WriteAll(telemetry, bytes)) { connected = false; return; }
                }
                if (last) break;
                if (!PeekNamedPipe(commands, IntPtr.Zero, 0, IntPtr.Zero, out uint available, IntPtr.Zero)) break;
                if (available == 0) { Thread.Sleep(15); continue; }
                if (!ReadFile(commands, buffer, Math.Min(available, (uint)buffer.Length), out uint read, IntPtr.Zero)) break;
                for (int i = 0; i < read; i++)
                {
                    if (buffer[i] != (byte)'\n') { pending.WriteByte(buffer[i]); continue; }
                    incoming.Enqueue(Encoding.UTF8.GetString(pending.ToArray()));
                    pending.SetLength(0);
                }
                if (pending.Length > MaxLine) break;
            }
            connected = false;
        }

        static bool WriteAll(IntPtr pipe, byte[] bytes)
        {
            int sent = 0;
            while (sent < bytes.Length)
            {
                var chunk = new byte[Math.Min(4096, bytes.Length - sent)];
                Buffer.BlockCopy(bytes, sent, chunk, 0, chunk.Length);
                if (!WriteFile(pipe, chunk, (uint)chunk.Length, out uint written, IntPtr.Zero) || written == 0) return false;
                sent += (int)written;
            }
            return true;
        }

        const uint GenericRead = 0x80000000, GenericWrite = 0x40000000;
        static readonly IntPtr Invalid = new IntPtr(-1);

        // SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION: the server cannot act as this process.
        static IntPtr Open(string name, uint access) =>
            CreateFileW(name, access, 0, IntPtr.Zero, 3, 0x00100000 | 0x00010000, IntPtr.Zero);

        [DllImport("kernel32", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern IntPtr CreateFileW(string name, uint access, uint share, IntPtr security, uint disposition, uint flags, IntPtr template);
        [DllImport("kernel32")]
        static extern bool PeekNamedPipe(IntPtr pipe, IntPtr buffer, uint size, IntPtr read, out uint available, IntPtr left);
        [DllImport("kernel32")]
        static extern bool ReadFile(IntPtr file, byte[] buffer, uint size, out uint read, IntPtr overlapped);
        [DllImport("kernel32")]
        static extern bool WriteFile(IntPtr file, byte[] buffer, uint size, out uint written, IntPtr overlapped);
        [DllImport("kernel32")]
        static extern bool CloseHandle(IntPtr handle);
    }
}
