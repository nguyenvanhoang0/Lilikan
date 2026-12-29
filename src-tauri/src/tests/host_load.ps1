# Ghi tải của máy chạy CI trong lúc bộ thử Tauri chạy, mỗi mẫu một dòng JSON (P-B89).
# Dùng để đối chiếu với giờ của ca đỏ: lúc trang tải chậm, tiến trình nào đang chiếm CPU hay đĩa.
param(
    [Parameter(Mandatory)][string]$Output,
    [int]$IntervalSeconds = 5
)
$ErrorActionPreference = 'Stop'

function Read-Processes {
    $rows = @{}
    foreach ($row in Get-CimInstance Win32_PerfRawData_PerfProc_Process) {
        if ($row.Name -ne '_Total') { $rows["$($row.IDProcess) $($row.Name)"] = $row }
    }
    $rows
}

$before = Read-Processes
while ($true) {
    Start-Sleep -Seconds $IntervalSeconds
    try {
        $now = Read-Processes
        $deltas = foreach ($key in $now.Keys) {
            $old = $before[$key]
            if (-not $old) { continue }
            [pscustomobject]@{
                name   = $now[$key].Name
                cpu_ms = [math]::Round(($now[$key].PercentProcessorTime - $old.PercentProcessorTime) / 1e4)
                io_kb  = [math]::Round(($now[$key].IODataBytesPersec - $old.IODataBytesPersec) / 1kb)
            }
        }
        $before = $now
        $busy = @($deltas | Where-Object name -ne 'Idle')
        $disk = Get-CimInstance Win32_PerfFormattedData_PerfDisk_PhysicalDisk -Filter "Name='_Total'"
        $memory = Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory
        [ordered]@{
            at           = [DateTime]::UtcNow.ToString('HH:mm:ss.fff')
            uptime_s     = [math]::Round([Environment]::TickCount64 / 1000)
            idle_ms      = ($deltas | Where-Object name -eq 'Idle').cpu_ms
            disk_queue   = $disk.CurrentDiskQueueLength
            available_mb = $memory.AvailableMBytes
            top_cpu      = @($busy | Sort-Object cpu_ms -Descending | Select-Object -First 6 name, cpu_ms)
            top_io       = @($busy | Sort-Object io_kb -Descending | Select-Object -First 4 name, io_kb)
        } | ConvertTo-Json -Compress -Depth 4 | Add-Content -Path $Output
    }
    catch {
        # Mất một mẫu không được làm hỏng lượt đo; dòng lỗi cho biết chỗ thiếu.
        @{ at = [DateTime]::UtcNow.ToString('HH:mm:ss.fff'); error = "$_" } |
            ConvertTo-Json -Compress | Add-Content -Path $Output
    }
}
