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
$control = $dialog.FindFirst($scope::Descendants, $name)
if ($null -eq $control) { exit 2 }
$control.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
