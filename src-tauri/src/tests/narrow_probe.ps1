# Chuỗi đo hẹp của P-B52 (Quyết định TL 28/12): lặp nhóm b17 và ca release-slot trên một bản dựng.
param(
    [Parameter(Mandatory)][int]$Job,
    [int]$Minutes = 20
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

$artifacts = cargo test -p lilikan --bin lilikan --no-run --message-format=json |
    ForEach-Object { $_ | ConvertFrom-Json }
if ($LASTEXITCODE -ne 0) { throw 'Could not build the Tauri test binary' }
$binary = @(($artifacts | Where-Object {
    $_.reason -eq 'compiler-artifact' -and $_.target.name -eq 'lilikan' -and
    $_.profile.test -and $_.executable
}).executable)
if ($binary.Count -ne 1) { throw 'Expected one Tauri test executable' }
$binary = $binary[0]
$hash = (Get-FileHash -LiteralPath $binary).Hash
Write-Host "B52_NARROW job=$Job sha256=$hash commit=$env:GITHUB_SHA image=$env:ImageOS/$env:ImageVersion"

$env:LILIKAN_MEASURE_TAURI = '1'
$env:LILIKAN_B52_WRITER_TRACE = '1'
$debugger = & (Join-Path $PSScriptRoot 'find_debugger.ps1')
if ($debugger) { $env:LILIKAN_B52_STACK_DEBUGGER = $debugger }
Write-Host "B52_STACK_TOOL path=$debugger"

$filters = @(
    'tests::reopen::b17_'
    'tests::incident::startup_test::b52_release_slot_reports_the_hold_after_recorder_confirmation'
)
$cases = @(& $binary @filters --list | Where-Object { $_ -match ': test$' })
# Bộ lọc sai tên vẫn thoát 0 nên phải thấy đủ hai nhóm trước khi đo.
if ($cases.Count -lt 2 -or -not ($cases -match 'b17_') -or -not ($cases -match 'b52_release_slot')) {
    throw "Unexpected test selection: $($cases -join ', ')"
}
Write-Host "B52_NARROW job=$Job cases=$($cases.Count)"

Set-Location (Join-Path $PSScriptRoot '../..')
$clock = [Diagnostics.Stopwatch]::StartNew()
$round = 0
$failed = 0
while ($clock.Elapsed.TotalMinutes -lt $Minutes) {
    $round++
    Write-Host "B52_NARROW_RUN job=$Job round=$round"
    & $binary @filters
    $result = $LASTEXITCODE
    if ($result -ne 0) { $failed++ }
    Write-Host "B52_NARROW_END job=$Job round=$round exit=$result elapsed_s=$([int]$clock.Elapsed.TotalSeconds)"
}
Write-Host "B52_NARROW_SUMMARY job=$Job rounds=$round failed=$failed"
if ($failed -gt 0) { exit 1 }
exit 0
