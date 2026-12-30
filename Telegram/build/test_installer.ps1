[CmdletBinding()]
param([Parameter(Mandatory)][string]$Installer)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($env:BARNEGRAM_RUNNER -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows') {
    throw 'The installation test requires a clean GitHub-hosted Windows runner.'
}

$AppId = '{C1FF2358-427C-4B5B-80CE-146A7FA298C9}_is1'
$Paths = @("HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$AppId",
           "HKCU:\Software\Wow6432Node\Microsoft\Windows\CurrentVersion\Uninstall\$AppId")
$Destination = Join-Path $env:RUNNER_TEMP 'BarneGramTest'
if ((Test-Path -LiteralPath $Destination) -or (Test-Path -LiteralPath $Paths[0]) -or
    (Test-Path -LiteralPath $Paths[1])) {
    throw 'The test requires an empty install location and registry.'
}

function Invoke-InstallerTest([string]$File, [string[]]$Switches) {
    $Process = Start-Process -FilePath $File -ArgumentList $Switches -Wait -PassThru
    if ($Process.ExitCode -ne 0) { throw "Installer exit code was $($Process.ExitCode)" }
}

$Quiet = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')
$Version = [Diagnostics.FileVersionInfo]::GetVersionInfo((Resolve-Path $Installer).Path)
$Number = "$($Version.FileMajorPart).$($Version.FileMinorPart).$($Version.FileBuildPart)"
$Exe = Join-Path $Destination 'BarneGram.exe'
foreach ($Pass in 1, 2) {
    Invoke-InstallerTest $Installer ($Quiet + @('/NOICONS', "/DIR=`"$Destination`""))
    $Keys = @($Paths | Where-Object { Test-Path -LiteralPath $_ })
    if ($Keys.Count -ne 1) { throw "Pass $Pass expected exactly one uninstall entry." }
    $Entry = Get-ItemProperty -LiteralPath $Keys[0]
    if ($Entry.DisplayName -ne "BarneGram v$Number" -or $Entry.DisplayVersion -ne $Number -or
        $Entry.DisplayIcon -notlike "*$Exe*" -or !(Test-Path -LiteralPath $Exe -PathType Leaf)) {
        throw "Pass $Pass found incorrect Windows application metadata."
    }
    Write-Host "Verified $($Entry.DisplayName) on pass $Pass"
}
$Uninstaller = Join-Path $Destination 'unins000.exe'
Invoke-InstallerTest $Uninstaller $Quiet
if ((Test-Path -LiteralPath $Keys[0]) -or (Test-Path -LiteralPath $Exe)) {
    throw 'The uninstaller left the client or its registration behind.'
}
