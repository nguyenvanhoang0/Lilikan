# Chạy bộ cài im lặng trên máy ảo CI và so tổng kiểm vùng dữ liệu (P-C29, Bảng ca 2–6).
# Không mở app thật: mở app là ghi thêm dòng chẩn đoán vào vùng dữ liệu.
param(
  [Parameter(Mandatory)] [string] $OldInstaller,
  [Parameter(Mandatory)] [string] $NewInstaller,
  [Parameter(Mandatory)] [string] $OldVersion,
  [Parameter(Mandatory)] [string] $NewVersion
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

# Kịch bản đặt dữ liệu giả vào đúng chỗ của dữ liệu thật, nên không chạy trên máy cá nhân.
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Run this script on a disposable CI machine only' }

$identifier = (Get-Content -Raw "$PSScriptRoot/../tauri.conf.json" | ConvertFrom-Json).identifier
$installDir = Join-Path $env:LOCALAPPDATA 'Lilikan'
$uninstaller = Join-Path $installDir 'uninstall.exe'
$uninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\Lilikan'
$dataDirs = @(
  (Join-Path $env:LOCALAPPDATA $identifier)
  (Join-Path $env:APPDATA $identifier)
  (Join-Path $env:USERPROFILE 'Documents\Lilikan sample vault')
  # Tác giả chọn thư mục kho nằm trong chính thư mục cài.
  (Join-Path $installDir 'Sample vault')
)
$webviewInstaller = Join-Path $env:TEMP 'MicrosoftEdgeWebView2RuntimeInstaller.exe'
$webviewKey = 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'

function Assert-Equal($actual, $expected, [string] $what) {
  if ($actual -ne $expected) { throw "${what}: expected '$expected', got '$actual'" }
}

function Get-Snapshot([string[]] $roots) {
  $lines = foreach ($root in $roots) {
    if (-not (Test-Path $root)) { "missing $root"; continue }
    Get-ChildItem $root -Recurse -File -Force | Sort-Object FullName |
      ForEach-Object { "$((Get-FileHash $_.FullName -Algorithm SHA256).Hash) $($_.FullName)" }
  }
  $lines -join "`n"
}

function Get-InstalledVersion {
  $entry = Get-ItemProperty "HKCU:\$uninstallKey" -ErrorAction SilentlyContinue
  if ($entry) { $entry.DisplayVersion } else { '' }
}

function Invoke-Program([string] $file, [string] $arguments) {
  $process = Start-Process $file -ArgumentList $arguments -PassThru
  # Giữ handle thì mới đọc được mã thoát.
  $null = $process.Handle
  if (-not $process.WaitForExit(120000)) {
    $process.Kill()
    throw "Timed out: $file $arguments"
  }
  $process.ExitCode
}

# Bộ gỡ tự chép ra thư mục tạm rồi chạy bản chép; tiến trình đầu thoát ngay.
function Wait-UninstallerCopy {
  Start-Sleep -Seconds 2
  foreach ($attempt in 1..60) {
    if (-not (Get-Process | Where-Object Name -Match '^(Au_|Un(_.)?|uninstall)$')) { return }
    Start-Sleep -Seconds 1
  }
  throw 'Uninstaller did not finish'
}

function Assert-Data([string] $step) {
  Assert-Equal (Get-Snapshot $dataDirs) $script:dataBefore "$step, data"
  Write-Host "ok: $step"
}

function Install([string] $installer, [string] $version, [string] $step) {
  Assert-Equal (Invoke-Program $installer '/S') 0 "$step, exit code"
  Assert-Equal (Get-InstalledVersion) $version "$step, registered version"
  $productVersion = (Get-Item (Join-Path $installDir 'lilikan.exe')).VersionInfo.ProductVersion
  Assert-Equal $productVersion $version "$step, app version"
  Assert-Data $step
}

function Uninstall([string] $step) {
  $null = Invoke-Program $uninstaller '/S'
  Wait-UninstallerCopy
  Assert-Equal (Get-InstalledVersion) '' "$step, registered version"
  Assert-Equal (Test-Path (Join-Path $installDir 'lilikan.exe')) $false "$step, app present"
  Assert-Data $step
}

foreach ($path in $dataDirs + $installDir) {
  if (Test-Path $path) { throw "Already exists: $path" }
}
$files = @{
  "$($dataDirs[0])\vaults.json"                 = '{"sample":true}'
  "$($dataDirs[0])\vaults\sample\assets\a.bin"  = 'asset'
  "$($dataDirs[0])\diagnostics\sample.jsonl"    = '{}'
  "$($dataDirs[1])\sample.json"                 = '{}'
  "$($dataDirs[2])\package\manifest.json"       = '{}'
  "$($dataDirs[3])\package\manifest.json"       = '{}'
}
foreach ($file in $files.GetEnumerator()) {
  $null = New-Item $file.Key -ItemType File -Value $file.Value -Force
}
$bytes = [byte[]]::new(1MB)
[Random]::new(29).NextBytes($bytes)
[IO.File]::WriteAllBytes("$($dataDirs[0])\vaults\sample\workspace.sqlite3", $bytes)
$dataBefore = Get-Snapshot $dataDirs

# Ca 6: máy ảo đã có WebView2, bộ cài không được giải nén trình cài kèm theo.
$webviewVersion = (Get-ItemProperty $webviewKey).pv
Remove-Item $webviewInstaller -ErrorAction SilentlyContinue

Install $OldInstaller $OldVersion 'first install'
$entry = Get-ItemProperty "HKCU:\$uninstallKey"
Assert-Equal $entry.Publisher 'Lilikan' 'publisher'
Assert-Equal (Test-Path "HKLM:\$uninstallKey") $false 'machine-wide registration'
Install $OldInstaller $OldVersion 'reinstall over same version'
Install $NewInstaller $NewVersion 'upgrade in place'
Install $OldInstaller $OldVersion 'older installer over newer version'
Uninstall 'uninstall old version'
Install $NewInstaller $NewVersion 'install new version after uninstall'
Uninstall 'uninstall new version'
Install $NewInstaller $NewVersion 'install same version after uninstall'

Assert-Equal (Test-Path $webviewInstaller) $false 'bundled WebView2 installer extracted'
Assert-Equal (Get-ItemProperty $webviewKey).pv $webviewVersion 'WebView2 version'

# Ca 4: tiến trình cùng tên với app, không ghi gì. Windows PowerShell 5.1 mới dựng được tệp .exe.
$fakeDir = Join-Path $env:RUNNER_TEMP 'running-app'
$null = New-Item $fakeDir -ItemType Directory -Force
$fakeApp = Join-Path $fakeDir 'lilikan.exe'
powershell.exe -NoProfile -Command "Add-Type -OutputType ConsoleApplication -OutputAssembly '$fakeApp' -TypeDefinition 'class App { static void Main() { System.Threading.Thread.Sleep(600000); } }'"
Assert-Equal $LASTEXITCODE 0 'build stand-in app'
$app = Start-Process $fakeApp -PassThru -WindowStyle Hidden
try {
  $installBefore = Get-Snapshot @($installDir)
  $cases = @(
    @{ File = $OldInstaller; Arguments = '/S'; Refuses = $true }
    @{ File = $OldInstaller; Arguments = '/P'; Refuses = $true }
    @{ File = $uninstaller; Arguments = "/S _?=$installDir"; Refuses = $true }
    @{ File = $uninstaller; Arguments = "/P _?=$installDir"; Refuses = $true }
    # Không có `_?=` thì NSIS trả mã của tiến trình đầu, không phải của bản chép: chỉ xét việc không đổi gì.
    @{ File = $uninstaller; Arguments = '/S'; Refuses = $false }
  )
  foreach ($case in $cases) {
    $step = "app running, $(Split-Path $case.File -Leaf) $($case.Arguments)"
    $exitCode = Invoke-Program $case.File $case.Arguments
    Wait-UninstallerCopy
    if ($case.Refuses -and $exitCode -eq 0) { throw "${step}: exit code is 0" }
    Assert-Equal $app.HasExited $false "$step, app killed"
    Assert-Equal (Get-Snapshot @($installDir)) $installBefore "$step, installed files"
    Assert-Equal (Get-InstalledVersion) $NewVersion "$step, registered version"
    Assert-Data $step
  }
} finally {
  if (-not $app.HasExited) { $app.Kill(); $app.WaitForExit() }
}
Install $OldInstaller $OldVersion 'install after app closed'
