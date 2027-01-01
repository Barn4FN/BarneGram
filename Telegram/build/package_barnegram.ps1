[CmdletBinding()]
param(
    [string] $ReleasePath = (Join-Path $PSScriptRoot '..\..\out\Release'),
    [string] $Iscc = 'ISCC.exe'
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$ReleasePath = (Resolve-Path -LiteralPath $ReleasePath).Path
$Setup = Join-Path $PSScriptRoot 'setup.iss'
$Compiler = (Get-Command $Iscc -CommandType Application).Source

& python (Join-Path $PSScriptRoot 'check_barnegram.py')
if ($LASTEXITCODE -ne 0) { throw 'BarneGram resource checks failed.' }

$Match = [regex]::Match((Get-Content -Raw -LiteralPath $Setup),
    '#define MyBarneGramVersion "(\d+\.\d+\.\d+(?:-b\d+)?)"')
if (!$Match.Success) { throw 'Missing BarneGram version in setup.iss.' }
$Version = $Match.Groups[1].Value
$NumericMatch = [regex]::Match((Get-Content -Raw -LiteralPath $Setup),
    '#define MyBarneGramNumericVersion "(\d+\.\d+\.\d+)"')
if (!$NumericMatch.Success) { throw 'Missing numeric BarneGram version in setup.iss.' }
$NumericVersion = $NumericMatch.Groups[1].Value
$DisplayName = "BarneGram v$Version"

foreach ($Name in @('BarneGram.exe', 'modules\x64\TelegramWidgetHelper.exe',
                    'modules\x64\d3d\d3dcompiler_47.dll')) {
    $Path = Join-Path $ReleasePath $Name
    if (!(Test-Path -LiteralPath $Path -PathType Leaf)) { throw "Missing $Path" }
    $Stream = [IO.File]::OpenRead($Path)
    try {
        $Reader = [IO.BinaryReader]::new($Stream)
        if ($Reader.ReadUInt16() -ne 0x5a4d) { throw "Invalid executable: $Name" }
        $Stream.Position = 0x3c
        $Stream.Position = $Reader.ReadUInt32()
        if ($Reader.ReadUInt32() -ne 0x4550 -or $Reader.ReadUInt16() -ne 0x8664) {
            throw "Expected an x64 PE file: $Name"
        }
    } finally {
        $Stream.Dispose()
    }
}

$App = [Diagnostics.FileVersionInfo]::GetVersionInfo((Join-Path $ReleasePath 'BarneGram.exe'))
if ($App.FileVersion -ne "$NumericVersion.0" -or $App.ProductVersion -ne "$NumericVersion.0" -or
    $App.FileDescription -ne $DisplayName -or $App.ProductName -ne $DisplayName) {
    throw "Rebuild BarneGram.exe for $DisplayName before packaging."
}

$Installer = Join-Path $ReleasePath "BarneGram-$Version-x64-setup.exe"
& $Compiler "/dReleasePath=$ReleasePath" '/dMyBuildTarget=win64' $Setup
if ($LASTEXITCODE -ne 0) { throw "Inno Setup exited with $LASTEXITCODE." }
$Info = [Diagnostics.FileVersionInfo]::GetVersionInfo($Installer)
if ($Info.ProductName.Trim() -ne $DisplayName -or $Info.FileVersion.Trim() -ne "$NumericVersion.0") {
    throw "Unexpected metadata in $Installer"
}
Get-FileHash -LiteralPath $Installer -Algorithm SHA256
