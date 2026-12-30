param([switch]$SkipTests)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$source = Join-Path $root 'platform\windows-shell'
$output = Join-Path $root 'src-tauri\target\windows-shell'
$package = Join-Path $output 'package'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (!(Test-Path -LiteralPath $vswhere)) { throw 'Install Visual Studio C++ Build Tools and the Windows SDK first.' }
$visualStudio = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (!$visualStudio) { throw 'The x64 Visual Studio C++ compiler is missing.' }
$developerCommand = Join-Path $visualStudio 'Common7\Tools\VsDevCmd.bat'
New-Item -ItemType Directory -Force -Path $output, (Join-Path $package 'Assets') | Out-Null
$compilerOptions = '/nologo /std:c++17 /EHsc /W4 /WX /MT /DUNICODE /D_UNICODE'
$libraries = 'shell32.lib shlwapi.lib ole32.lib user32.lib'
$command = "call `"$developerCommand`" -arch=x64 -host_arch=x64 >nul && cl $compilerOptions /LD `"$source\BitPackShell.cpp`" /Fo`"$output\BitPackShell.obj`" /link /DEF:`"$source\BitPackShell.def`" /IMPLIB:`"$output\BitPackShell.lib`" /OUT:`"$output\BitPackShell.dll`" $libraries"
& $env:ComSpec /d /s /c $command
if ($LASTEXITCODE -ne 0) { throw 'Explorer extension compilation failed.' }
if (!$SkipTests) {
    $command = "call `"$developerCommand`" -arch=x64 -host_arch=x64 >nul && cl $compilerOptions /DBITPACK_SHELL_TEST `"$source\BitPackShell.cpp`" /Fo`"$output\ShellTests.obj`" /Fe`"$output\ShellTests.exe`" /link $libraries"
    & $env:ComSpec /d /s /c $command
    if ($LASTEXITCODE -ne 0) { throw 'Explorer extension test compilation failed.' }
    & (Join-Path $output 'ShellTests.exe')
    if ($LASTEXITCODE -ne 0) { throw 'Explorer extension tests failed.' }
}
Copy-Item -LiteralPath (Join-Path $source 'AppxManifest.xml') -Destination $package
# Existing generated application assets; no new branding or image dependency.
Copy-Item -LiteralPath (Join-Path $root 'src-tauri\icons\Square150x150Logo.png') -Destination (Join-Path $package 'Assets\Square150x150Logo.png')
Copy-Item -LiteralPath (Join-Path $root 'src-tauri\icons\Square44x44Logo.png') -Destination (Join-Path $package 'Assets\Square44x44Logo.png')
Copy-Item -LiteralPath (Join-Path $root 'src-tauri\icons\StoreLogo.png') -Destination (Join-Path $package 'Assets\StoreLogo.png')
# Both the EXE and DLL live at ExternalLocation, outside this identity package.
$oldDll = Join-Path $package 'BitPackShell.dll'
if (Test-Path -LiteralPath $oldDll) { Remove-Item -LiteralPath $oldDll }
$sdkBin = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
$makeAppx = Get-ChildItem -LiteralPath $sdkBin -Directory | Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName 'x64\makeappx.exe' } | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
if (!$makeAppx) { throw 'Windows SDK MakeAppx.exe is missing.' }
# /nv is required for sparse packages with externally installed binaries.
& $makeAppx pack /o /nv /d $package /p (Join-Path $output 'BitPack.Explorer.msix')
if ($LASTEXITCODE -ne 0) { throw 'Explorer identity packaging failed.' }
Write-Host "Explorer extension built: $output"
Write-Host 'BitPack.Explorer.msix is unsigned. Development registration uses the unpacked manifest; distribution requires trusted signing.'
