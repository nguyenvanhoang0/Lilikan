$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

$artifacts = cargo test -p lilikan --bin lilikan --no-run --message-format=json |
    ForEach-Object { $_ | ConvertFrom-Json }
if ($LASTEXITCODE -ne 0) {
    throw 'Could not build the Tauri test binary'
}
$binary = ($artifacts | Where-Object {
    $_.reason -eq 'compiler-artifact' -and $_.target.name -eq 'lilikan' -and
    $_.profile.test -and $_.executable
}).executable
if (@($binary).Count -ne 1 -or -not (Test-Path -LiteralPath $binary -PathType Leaf)) {
    throw 'Expected one Tauri test executable'
}
$hash = (Get-FileHash -LiteralPath $binary).Hash
Write-Host "B52_BINARY sha256=$hash commit=$env:GITHUB_SHA runner=$env:RUNNER_NAME image=$env:ImageOS/$env:ImageVersion"

# Dùng bộ gỡ lỗi có sẵn. CDB lấy stack không xâm nhập, ưu tiên trước LLVM.
$candidates = @(
    (Get-Command cdb.exe -CommandType Application -ErrorAction SilentlyContinue).Source
    (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits/10/Debuggers/x64/cdb.exe')
    (Get-Command lldb.exe -CommandType Application -ErrorAction SilentlyContinue).Source
    (Join-Path $env:ProgramFiles 'LLVM/bin/lldb.exe')
)
$debugger = $candidates | Where-Object { $_ -and (Test-Path -LiteralPath $_ -PathType Leaf) } |
    Select-Object -First 1
$env:LILIKAN_MEASURE_TAURI = '1'
$env:LILIKAN_B52_WRITER_TRACE = '1'
Remove-Item Env:RUST_TEST_THREADS -ErrorAction SilentlyContinue
Set-Location (Join-Path $PSScriptRoot '../..')

if ($debugger) {
    $env:LILIKAN_B52_STACK_DEBUGGER = $debugger
    Write-Host "B52_STACK_TOOL path=$debugger"
    $env:LILIKAN_B52_STACK_CONTROL = '1'
    try {
        & $binary --exact tests::reopen::fixture::startup_test::b52_b34_5d_reports_the_hold_after_enrollment 2>&1 |
            Tee-Object -Variable control
        if ($LASTEXITCODE -eq 0 -and ($control -match 'B52_STACK .*"outcome":"captured"') -and
            ($control -match 'hold_stage')) {
            Write-Host 'B52_STACK_CONTROL outcome=symbolized'
        } else {
            Write-Host 'B52_STACK_CONTROL outcome=missing_stack_or_symbols'
        }
    } finally {
        Remove-Item Env:LILIKAN_B52_STACK_CONTROL
    }
} else {
    Write-Host 'B52_STACK_TOOL outcome=unavailable'
}

# Hai cặp đảo thứ tự, giữ nguyên tập ca và binary. Thu cả bốn kết quả nếu có ca đỏ.
$orders = @('default', 'serial', 'serial', 'default')
$failed = 0
for ($i = 0; $i -lt $orders.Count; $i++) {
    $trial = $i + 1
    $mode = $orders[$i]
    $threadArgs = @()
    if ($mode -eq 'serial') { $threadArgs = @('--test-threads=1') }
    Write-Host "B52_THREAD_RUN trial=$trial mode=$mode"
    & $binary @threadArgs
    $result = $LASTEXITCODE
    Write-Host "B52_THREAD_END trial=$trial mode=$mode exit=$result"
    if ($result -ne 0) { $failed++ }
}
if ((Get-FileHash -LiteralPath $binary).Hash -ne $hash) {
    throw 'The test executable changed between trials'
}
if ($failed -gt 0) { exit 1 }
exit 0
