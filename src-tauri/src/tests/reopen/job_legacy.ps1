$started = [System.Diagnostics.Stopwatch]::GetTimestamp()
$ErrorActionPreference = 'Stop'

function Write-JobMarker([string]$name, [long]$ticks) {
    $frequency = [System.Diagnostics.Stopwatch]::Frequency
    [long]$remainder = 0
    $wholeSeconds = [Math]::DivRem($ticks, $frequency, [ref]$remainder)
    $fractionNs = [Math]::DivRem(($remainder * 1000000000L), $frequency, [ref]$remainder)
    $ns = $wholeSeconds * 1000000000L + $fractionNs
    $path = [IO.Path]::Combine($env:LILIKAN_REOPEN_JOB_DATA, $name)
    [IO.File]::WriteAllText($path + '.mark-tmp', $ns.ToString([Globalization.CultureInfo]::InvariantCulture))
    [IO.File]::Move($path + '.mark-tmp', $path)
}

Write-JobMarker 'job-started' $started
Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;

public static class ReopenJob {
    [StructLayout(LayoutKind.Sequential)]
    struct Limits {
        public long PerProcessTime, PerJobTime;
        public uint Flags;
        public UIntPtr MinWorkingSet, MaxWorkingSet;
        public uint ProcessLimit;
        public UIntPtr Affinity;
        public uint PriorityClass, SchedulingClass;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct ExtendedLimits {
        public Limits Basic;
        public ulong ReadOps, WriteOps, OtherOps, ReadBytes, WriteBytes, OtherBytes;
        public UIntPtr ProcessMemory, JobMemory, PeakProcessMemory, PeakJobMemory;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct Accounting {
        public long UserTime, KernelTime, PeriodUserTime, PeriodKernelTime;
        public uint PageFaults, TotalProcesses, ActiveProcesses, TerminatedProcesses;
    }

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateJobObject(IntPtr attributes, string name);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool SetInformationJobObject(IntPtr job, int kind, ref ExtendedLimits limits, uint size);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool QueryInformationJobObject(IntPtr job, int kind, out Accounting info, uint size, IntPtr returned);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool TerminateJobObject(IntPtr job, uint code);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool CloseHandle(IntPtr handle);

    static void Check(bool success) {
        if (!success) throw new Win32Exception();
    }

    static void Mark(string folder, string name) {
        long ticks = Stopwatch.GetTimestamp(), frequency = Stopwatch.Frequency;
        long ns = ticks / frequency * 1000000000L + ticks % frequency * 1000000000L / frequency;
        string path = Path.Combine(folder, name);
        File.WriteAllText(path + ".mark-tmp", ns.ToString(System.Globalization.CultureInfo.InvariantCulture));
        File.Move(path + ".mark-tmp", path);
    }

    public static void Run(string folder, int limitMs, int pollMs) {
        const int ExtendedLimitInformation = 9, BasicAccountingInformation = 1;
        const uint KillOnClose = 0x2000, SetQuotaAndTerminate = 0x101;
        IntPtr job = CreateJobObject(IntPtr.Zero, null);
        Check(job != IntPtr.Zero);
        try {
            ExtendedLimits limits = new ExtendedLimits();
            limits.Basic.Flags = KillOnClose;
            Check(SetInformationJobObject(job, ExtendedLimitInformation, ref limits,
                (uint)Marshal.SizeOf(typeof(ExtendedLimits))));
            Mark(folder, "job-ready");
            string line;
            while ((line = Console.ReadLine()) != null) {
                uint pid = UInt32.Parse(line);
                IntPtr process = OpenProcess(SetQuotaAndTerminate, false, pid);
                Check(process != IntPtr.Zero);
                try {
                    Check(AssignProcessToJobObject(job, process));
                } finally {
                    CloseHandle(process);
                }
                Mark(folder, "job-enrolled-" + pid);
            }
            Check(TerminateJobObject(job, 1));
            Stopwatch deadline = Stopwatch.StartNew();
            for (;;) {
                Accounting counts;
                Check(QueryInformationJobObject(job, BasicAccountingInformation, out counts,
                    (uint)Marshal.SizeOf(typeof(Accounting)), IntPtr.Zero));
                if (counts.ActiveProcesses == 0) break;
                if (deadline.ElapsedMilliseconds >= limitMs)
                    throw new TimeoutException("the test job still has active processes");
                Thread.Sleep(pollMs);
            }
        } finally {
            CloseHandle(job);
        }
    }
}
'@
Write-JobMarker 'job-compiled' ([System.Diagnostics.Stopwatch]::GetTimestamp())
[ReopenJob]::Run($env:LILIKAN_REOPEN_JOB_DATA, [int]$env:LILIKAN_REOPEN_JOB_LIMIT, [int]$env:LILIKAN_REOPEN_JOB_POLL)
