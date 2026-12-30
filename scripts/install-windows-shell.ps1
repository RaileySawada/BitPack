param([Parameter(Mandatory = $true)][string]$Executable, [string]$SignedPackage)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$package = Join-Path $root 'src-tauri\target\windows-shell\package'
$manifest = Join-Path $package 'AppxManifest.xml'
$app = (Resolve-Path -LiteralPath $Executable).Path
if ((Split-Path -Leaf $app) -ne 'bitpack.exe') { throw 'Select the current BitPack bitpack.exe executable.' }
if (!(Test-Path -LiteralPath $manifest)) { throw 'Run npm run shell:build first.' }
# An unpacked development identity avoids installing certificates or changing
# default archive associations. Windows Developer Mode must already be enabled.
if (!$SignedPackage) {
    $developerMode = Get-ItemProperty -LiteralPath 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock' -ErrorAction SilentlyContinue
    if (!$developerMode -or $developerMode.AllowDevelopmentWithoutDevLicense -ne 1) { throw 'Enable Windows Developer Mode in Settings, then retry. For distribution, use -SignedPackage with a trusted signed identity package.' }
}
$installation = Split-Path -Parent $app
Copy-Item -LiteralPath (Join-Path $root 'src-tauri\target\windows-shell\BitPackShell.dll') -Destination (Join-Path $installation 'BitPackShell.dll')
# The package remains at this stable path; the executable and DLL are external.
if ($SignedPackage) {
    Add-AppxPackage -Path (Resolve-Path -LiteralPath $SignedPackage).Path -ExternalLocation $installation
} else {
    Add-AppxPackage -Register $manifest -ExternalLocation $installation
}
$registered = Get-AppxPackage -Name 'BitPack.Explorer'
if (!$registered) { throw 'Windows did not report a registered BitPack Explorer package.' }
Write-Host "Registered $($registered.PackageFullName) for the current user."
Write-Host 'Right-click one supported archive in Windows File Explorer. Windows controls menu placement and may require a sign-out to refresh it.'
