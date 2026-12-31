[CmdletBinding()]
param(
    [ValidatePattern('^[a-z0-9_-]+$')]
    [string] $Sample = 'gallery',
    [ValidateSet('x64','arm64')]
    [string] $Arch = 'x64',
    [switch] $WinUI2,
    [ValidateSet('System', 'Version1', 'Version2')]
    [string] $Resources = 'System',
    [switch] $Release,
    [switch] $NoBuild,
    [switch] $StageOnly,
    [switch] $Detach
)

$ErrorActionPreference = 'Stop'
if (!$WinUI2 -and $Resources -ne 'System') {
    throw 'Version1 and Version2 require -WinUI2.'
}
$root = Split-Path -Parent $PSScriptRoot
$sampleDir = Join-Path $PSScriptRoot $Sample
if (!(Test-Path -LiteralPath (Join-Path $sampleDir 'Cargo.toml'))) {
    throw "Unknown sample '$Sample'. Use an example directory name."
}
$target = if ($Arch -eq 'x64') { 'x86_64-uwp-windows-msvc' } else { 'aarch64-uwp-windows-msvc' }
$profile = if ($Release) { 'release' } else { 'debug' }
$name = 'uwp-' + $Sample
$variant = if ($WinUI2) { "winui2-$Resources" } else { 'system' }
$previousResources = $env:UWP_REACTOR_SAMPLE_RESOURCES
Push-Location -LiteralPath $root
try {
    $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    $out = Join-Path $targetDir "$target\$profile"
    $stage = Join-Path $out "samples\$name\$variant"
    $layout = Join-Path $stage 'layout'
    $binary = Join-Path $layout "$name.exe"
    if (!$NoBuild) {
        $buildArgs = @('build', '--target', $target, '-p', $name)
        if ($WinUI2) {
            $buildArgs += @('--features', 'winui2')
            $env:UWP_REACTOR_SAMPLE_RESOURCES = $Resources
        }
        if ($Release) { $buildArgs += '--release' }
        cargo @buildArgs
        if ($LASTEXITCODE) { throw "Build failed for $name." }
        New-Item -ItemType Directory -Path $layout -Force | Out-Null
        Copy-Item -LiteralPath (Join-Path $out "$name.exe") -Destination $binary -Force
    } elseif (!(Test-Path -LiteralPath $binary -PathType Leaf)) {
        throw "No $variant binary staged for $name ($Arch $profile). Run once without -NoBuild."
    }
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'Assets') -Destination $layout -Recurse -Force
    $assets = Join-Path $layout 'Samples'
    if (Test-Path -LiteralPath (Join-Path $sampleDir 'assets')) {
        New-Item -ItemType Directory -Path $assets -Force | Out-Null
        Get-ChildItem -File -LiteralPath (Join-Path $sampleDir 'assets') | Copy-Item -Destination $assets -Force
    }
    $manifest = [xml](Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'Package.appxmanifest'))
    $manifest.Package.Identity.SetAttribute('Name', "UwpReactor.$name")
    $manifest.Package.Identity.SetAttribute('ProcessorArchitecture', $Arch.ToLowerInvariant())
    if ($WinUI2) {
        $framework = 'Microsoft.UI.Xaml.2.8'
        $minVersion = '8.2501.31001.0'
        $publisher = 'CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US'
        $dependency = $manifest.CreateElement('PackageDependency', $manifest.Package.NamespaceURI)
        $dependency.SetAttribute('Name', $framework)
        $dependency.SetAttribute('MinVersion', $minVersion)
        $dependency.SetAttribute('Publisher', $publisher)
        $manifest.Package.Dependencies.AppendChild($dependency) | Out-Null
        $manifest.Package.Identity.SetAttribute('Name', "UwpReactor.$name.WinUI2")
    }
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
    if ($WinUI2) {
        $installed = Get-AppxPackage -Name $framework -PackageTypeFilter Framework | Where-Object {
            $_.Architecture.ToString() -eq $Arch -and [version]$_.Version -ge [version]$minVersion -and
            $_.Publisher -eq $publisher
        }
        if (!$installed) {
            $package = if ($env:UWP_REACTOR_WINUI2_DIR) {
                $env:UWP_REACTOR_WINUI2_DIR
            } else {
                Join-Path $root '.packages\Microsoft.UI.Xaml.2.8.7'
            }
            $appx = Join-Path $package "tools\AppX\$Arch\Release\$framework.appx"
            throw "Missing $framework $Arch $minVersion or later. After restoring, run Add-AppxPackage -Path '$appx'."
        }
    }
    # Keep the winapp development registration out of the portable package layout.
    $runArgs = @(
        'run', $layout, '--manifest', $manifestFile, '--executable', "$name.exe",
        '--output-appx-directory', (Join-Path $stage 'AppX')
    )
    if ($Detach) { $runArgs += '--detach' }
    winapp @runArgs
    if ($LASTEXITCODE) { throw "winapp exited with code $LASTEXITCODE." }
}
finally {
    $env:UWP_REACTOR_SAMPLE_RESOURCES = $previousResources
    Pop-Location
}
