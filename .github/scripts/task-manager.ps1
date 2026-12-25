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

function Read-TaskManager {
  $process = Start-Process taskmgr.exe -ArgumentList '/0', '/startup' -PassThru
  Start-Sleep 12
  $root = [Windows.Automation.AutomationElement]::RootElement
  $all = [Windows.Automation.Condition]::TrueCondition
  $window = $root.FindAll('Children', $all) | Where-Object { $_.Current.Name -eq 'Task Manager' }
  if (-not $window) { throw 'Task Manager has no window here' }
  $window.FindAll('Descendants', $all) | ForEach-Object {
    "$($_.Current.ControlType.ProgrammaticName) | $($_.Current.Name)" }
  Get-Process taskmgr -ErrorAction SilentlyContinue | Stop-Process -Force
  Start-Sleep 2
}

& $Phu startup
Write-Output '== Task Manager, everything on'
Read-TaskManager
foreach ($name in 'phu-test-user', 'phu-test-all', 'phu-test-32', 'phu-test-link') {
  & $Phu startup --off $name
}
& $Phu startup
Write-Output '== Task Manager, four items off'
Read-TaskManager
