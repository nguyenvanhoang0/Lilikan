$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]
$owner = [System.Windows.Automation.PropertyCondition]::new(
    $element::ProcessIdProperty, [int]$env:LILIKAN_TEST_DIALOG_PID)
$title = [System.Windows.Automation.PropertyCondition]::new(
    $element::NameProperty, $env:LILIKAN_TEST_DIALOG_TITLE)
$dialog = $element::RootElement.FindFirst(
    $scope::Children, [System.Windows.Automation.AndCondition]::new($owner, $title))
if ($null -eq $dialog) { exit 2 }
$name = [System.Windows.Automation.PropertyCondition]::new(
    $element::NameProperty, $env:LILIKAN_TEST_DIALOG_BUTTON)
$button = [System.Windows.Automation.PropertyCondition]::new(
    $element::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)
$control = $dialog.FindFirst(
    $scope::Descendants, [System.Windows.Automation.AndCondition]::new($name, $button))
if ($null -eq $control) { exit 2 }
$invoke = $null
if ($control.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$invoke)) {
    $invoke.Invoke()
    exit 0
}

# Nút native có thể được tìm thấy qua UI Automation nhưng không cấp InvokePattern.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class DialogButton {
    [DllImport("user32.dll")]
    public static extern int GetDlgCtrlID(IntPtr button);
    [DllImport("user32.dll")]
    public static extern bool PostMessageW(IntPtr window, uint message, IntPtr parameter, IntPtr button);
}
'@
$handle = [IntPtr]$control.Current.NativeWindowHandle
if ($handle -eq [IntPtr]::Zero) { exit 2 }
$id = [DialogButton]::GetDlgCtrlID($handle)
if ($id -eq 0) { exit 2 }
# WM_COMMAND với thông báo BN_CLICKED của chính nút đã tìm thấy.
if (-not [DialogButton]::PostMessageW(
    [IntPtr]$dialog.Current.NativeWindowHandle, 0x0111, [IntPtr]$id, $handle)) { exit 2 }
