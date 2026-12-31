# Restore the metadata and deployment packages used by the opt-in winui2 feature.
[CmdletBinding()]
param(
    [string] $PackagePath,
    [string] $Destination
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$destination = if ($Destination) {
    $Destination
} elseif ($env:UWP_REACTOR_WINUI2_DIR) {
    $env:UWP_REACTOR_WINUI2_DIR
} else {
    Join-Path $root '.packages\Microsoft.UI.Xaml.2.8.7'
}
$hash = '79207B10FE243EB1A8DCDC29BECEBA2F472F145ED31F147F7AE3F43B0659C9F7'
$download = !$PackagePath
try {
    if ($download) {
        $PackagePath = [IO.Path]::GetTempFileName()
        $uri = 'https://api.nuget.org/v3-flatcontainer/microsoft.ui.xaml/2.8.7/microsoft.ui.xaml.2.8.7.nupkg'
        Invoke-WebRequest -UseBasicParsing -Uri $uri -OutFile $PackagePath
    }
    if ((Get-FileHash -LiteralPath $PackagePath -Algorithm SHA256).Hash -ne $hash) {
        throw 'Expected the published Microsoft.UI.Xaml 2.8.7 NuGet package (SHA-256 mismatch).'
    }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [IO.Compression.ZipFile]::OpenRead((Resolve-Path -LiteralPath $PackagePath).Path)
    try {
        foreach ($file in @(
            'license.txt',
            'tools/AppX/x64/Release/Microsoft.UI.Xaml.2.8.appx',
            'tools/AppX/arm64/Release/Microsoft.UI.Xaml.2.8.appx',
            'lib/uap10.0/Microsoft.UI.Xaml.winmd'
        )) {
            $path = Join-Path $destination $file
            $parent = New-Item -ItemType Directory -Path (Split-Path -Parent $path) -Force
            $target = Join-Path $parent.FullName (Split-Path -Leaf $path)
            [IO.Compression.ZipFileExtensions]::ExtractToFile($archive.GetEntry($file), $target, $true)
        }
    } finally {
        $archive.Dispose()
    }
    Write-Output (Resolve-Path -LiteralPath $destination).Path
} finally {
    if ($download -and $PackagePath) { Remove-Item -LiteralPath $PackagePath -Force }
}
