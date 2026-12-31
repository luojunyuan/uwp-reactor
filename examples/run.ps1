[CmdletBinding()]
param(
    [ValidatePattern('^[a-z0-9_-]+$')]
    [string] $Sample = 'gallery',
    [ValidateSet('x64','arm64')]
    [string] $Arch = 'x64',
    [switch] $Release,
    [switch] $NoBuild,
    [switch] $StageOnly,
    [switch] $Detach
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$sampleDir = Join-Path $PSScriptRoot $Sample
if (!(Test-Path -LiteralPath (Join-Path $sampleDir 'Cargo.toml'))) {
    throw "Unknown sample '$Sample'. Use an example directory name."
}
$target = if ($Arch -eq 'x64') { 'x86_64-uwp-windows-msvc' } else { 'aarch64-uwp-windows-msvc' }
$profile = if ($Release) { 'release' } else { 'debug' }
$name = 'uwp-' + $Sample
Push-Location -LiteralPath $root
try {
    if (!$NoBuild) {
        $buildArgs = @('build', '--target', $target, '-p', $name)
        if ($Release) { $buildArgs += '--release' }
        cargo @buildArgs
        if ($LASTEXITCODE) { throw "Build failed for $name." }
    }
    $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    $out = Join-Path $targetDir "$target\$profile"
    $stage = Join-Path $out "samples\$name"
    $layout = Join-Path $stage 'layout'
    New-Item -ItemType Directory -Path $layout -Force | Out-Null
    Copy-Item -LiteralPath (Join-Path $out "$name.exe") -Destination $layout -Force
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'Assets') -Destination $layout -Recurse -Force
    $assets = Join-Path $layout 'Samples'
    if (Test-Path -LiteralPath (Join-Path $sampleDir 'assets')) {
        New-Item -ItemType Directory -Path $assets -Force | Out-Null
        Get-ChildItem -File -LiteralPath (Join-Path $sampleDir 'assets') | Copy-Item -Destination $assets -Force
    }
    $manifest = [xml](Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'Package.appxmanifest'))
    $manifest.Package.Identity.SetAttribute('Name', "UwpReactor.$name")
    $manifest.Package.Properties.DisplayName = "UWP Reactor $Sample"
    $app = $manifest.Package.Applications.Application
    $app.SetAttribute('Executable', "$name.exe")
    $app.VisualElements.SetAttribute('DisplayName', "UWP Reactor $Sample")
    $manifestFile = Join-Path (Resolve-Path -LiteralPath $layout).Path 'AppxManifest.xml'
    $manifest.Save($manifestFile)
    if ($StageOnly) {
        Write-Output $manifestFile
        return
    }
    $runArgs = @('run', $layout, '--manifest', $manifestFile, '--executable', "$name.exe")
    if ($Detach) { $runArgs += '--detach' }
    winapp @runArgs
    if ($LASTEXITCODE) { throw "winapp exited with code $LASTEXITCODE." }
}
finally {
    Pop-Location
}
