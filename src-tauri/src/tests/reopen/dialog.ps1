$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
$element = [Windows.Automation.AutomationElement]
$scope = [Windows.Automation.TreeScope]
$owner = [Windows.Automation.PropertyCondition]::new(
    $element::ProcessIdProperty, [int]$env:LILIKAN_TEST_DIALOG_PID)
$title = [Windows.Automation.PropertyCondition]::new(
    $element::NameProperty, $env:LILIKAN_TEST_DIALOG_TITLE)
$dialog = $element::RootElement.FindFirst(
    $scope::Children, [Windows.Automation.AndCondition]::new($owner, $title))
if ($null -eq $dialog) { exit 2 }
$name = [Windows.Automation.PropertyCondition]::new(
    $element::NameProperty, $env:LILIKAN_TEST_DIALOG_BUTTON)
$control = $dialog.FindFirst($scope::Descendants, $name)
if ($null -eq $control) { exit 2 }
$control.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
