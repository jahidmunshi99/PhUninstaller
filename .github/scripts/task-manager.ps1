# Switches startup items with PhUninstaller and reads their state from the window of Task Manager.
# Only for the throwaway machines of the CI.
param([Parameter(Mandatory)][string] $Phu)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
  throw 'This switches startup items, so it runs only on the machines of GitHub.'
}
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

# Task Manager shows the description of the program, so each item starts another one.
$run = 'SOFTWARE\Microsoft\Windows\CurrentVersion\Run'
$items = @(
  @{ Name = 'phu-test-user'; Key = "HKCU:\$run"; Program = "$env:SystemRoot\System32\calc.exe" }
  @{ Name = 'phu-test-all'; Key = "HKLM:\$run"; Program = "$env:SystemRoot\System32\charmap.exe" }
  @{ Name = 'phu-test-32'; Key = 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run'
     Program = "$env:SystemRoot\System32\mspaint.exe" }
)
foreach ($it in $items) {
  if (-not (Test-Path $it.Key)) { New-Item $it.Key -Force | Out-Null }
  Set-ItemProperty $it.Key $it.Name "`"$($it.Program)`""
}
$link = (New-Object -ComObject WScript.Shell).CreateShortcut(
  "$([Environment]::GetFolderPath('Startup'))\phu-test-link.lnk")
$link.TargetPath = "$env:SystemRoot\System32\notepad.exe"
$link.Save()

# Returns what the page says: the name of each program, and if it is enabled.
function Read-TaskManager {
  $process = Start-Process taskmgr.exe -ArgumentList '/0', '/startup' -PassThru
  Start-Sleep 12
  $root = [Windows.Automation.AutomationElement]::RootElement
  $all = [Windows.Automation.Condition]::TrueCondition
  $window = $root.FindAll('Children', $all) | Where-Object { $_.Current.Name -eq 'Task Manager' }
  if (-not $window) { throw 'Task Manager has no window here' }
  $states = @{}
  $program = ''
  foreach ($element in $window.FindAll('Descendants', $all)) {
    $name = $element.Current.Name
    if ($element.Current.ControlType.ProgrammaticName -eq 'ControlType.TreeItem') {
      $program = $name
    } elseif ($program -and $name -in 'Enabled', 'Disabled') {
      $states[$program] = $name
    }
  }
  Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
  Start-Sleep 2
  $states
}

# Fails if Task Manager does not say the same about all four items.
function Assert-State([string] $Expected) {
  $states = Read-TaskManager
  $states | Format-Table | Out-String | Write-Output
  foreach ($program in 'calc', 'charmap', 'mspaint', 'notepad') {
    if ($states[$program] -ne $Expected) {
      throw "Task Manager says '$($states[$program])' for $program, and not '$Expected'"
    }
  }
}

$names = 'phu-test-user', 'phu-test-all', 'phu-test-32', 'phu-test-link'
& $Phu startup
Assert-State Enabled
foreach ($name in $names) { & $Phu startup --off $name }
Assert-State Disabled
foreach ($name in $names) { & $Phu startup --on $name }
Assert-State Enabled
