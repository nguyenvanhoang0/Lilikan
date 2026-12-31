# Liệt kê tiến trình WebView2 thuộc cây của A khi ca quá hạn (P-B89).
$ErrorActionPreference = 'Stop'
$all = @(Get-CimInstance Win32_Process)
$tree = @([uint32]$env:LILIKAN_B89_ROOT_PID)
for ($index = 0; $index -lt $tree.Count; $index++) {
    $tree += @($all | Where-Object { $_.ParentProcessId -eq $tree[$index] -and $_.ProcessId -notin $tree } |
        ForEach-Object { $_.ProcessId })
}
$all | Where-Object { $_.ProcessId -in $tree -and $_.Name -eq 'msedgewebview2.exe' } | ForEach-Object {
    # Chỉ in loại tiến trình, không in cả dòng lệnh vì có đường dẫn của máy.
    $kind = if ($_.CommandLine -match '--type=([\w-]+)') { $Matches[1] } else { 'browser' }
    $cpu = [math]::Round(($_.KernelModeTime + $_.UserModeTime) / 10000)
    "pid=$($_.ProcessId) parent=$($_.ParentProcessId) type=$kind threads=$($_.ThreadCount) cpu_ms=$cpu"
}
