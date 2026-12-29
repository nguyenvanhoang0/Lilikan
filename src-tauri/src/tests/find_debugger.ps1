# Dùng bộ gỡ lỗi có sẵn. CDB lấy stack không xâm nhập, ưu tiên trước LLVM.
$candidates = @(
    (Get-Command cdb.exe -CommandType Application -ErrorAction SilentlyContinue).Source
    (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits/10/Debuggers/x64/cdb.exe')
    (Get-Command lldb.exe -CommandType Application -ErrorAction SilentlyContinue).Source
    (Join-Path $env:ProgramFiles 'LLVM/bin/lldb.exe')
)
$candidates | Where-Object { $_ -and (Test-Path -LiteralPath $_ -PathType Leaf) } |
    Select-Object -First 1
