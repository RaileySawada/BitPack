# Windows File Explorer integration

This native x64 `IExplorerCommand` extension adds a BitPack flyout to the Windows 11 context menu for one supported archive:

1. Open with BitPack
2. Extract files...
3. Extract to "ArchiveName\"
4. Extract Here

Windows renders the flyout, icon, hover states and placement. BitPack retains its own branding. Unsupported files, directories, and multiple selections hide the command. RAR remains unsupported.

The extension runs as a packaged COM surrogate. It only inspects the selection and starts the sibling `bitpack.exe`; it does not parse or extract archives inside Explorer. Process arguments are quoted directly for `CreateProcessW`, without a shell interpreter. The Rust app accepts only four explicit actions, canonicalizes the selected archive, and grants its parent for that launch. Existing archive extraction limits and no-overwrite rules still apply. Every invocation opens a separate BitPack window so independent jobs cannot replace another window's selection.

## Build and local registration

Requires Windows 11 x64, Visual Studio C++ Build Tools and the Windows SDK (the existing Tauri build prerequisites). No additional npm or Rust library is installed.

```powershell
npm run tauri build -- --no-bundle
npm run shell:build
# Enable Windows Developer Mode yourself in Windows Settings first.
npm run shell:install -- -Executable .\src-tauri\target\release\bitpack.exe
```

The install script registers an unpacked development identity for the current user and copies `BitPackShell.dll` beside the chosen executable. It does not enable Developer Mode, create/trust certificates, change default file associations, or restart Explorer. Keep `src-tauri/target/windows-shell/package` available while development registration is installed. Unregister before cleaning that directory, moving the executable, or changing its installation path. After an update, close BitPack and context menus, unregister, rebuild and re-register. If a COM surrogate still holds the DLL, sign out and back in before replacing it.

```powershell
npm run shell:uninstall
```

Uninstall removes the current-user package registration. It leaves the DLL and build artifacts; these can be removed after Windows releases them. Windows controls menu grouping/placement and may require signing out and back in to refresh the registration. No automatic Explorer termination is performed.

## Distribution

Build outputs are under `src-tauri/target/windows-shell`:

- `BitPackShell.dll`: native extension, statically linked C++ runtime.
- `ShellTests.exe`: menu, enumeration, filtering, argument quoting and COM lifetime tests.
- `package/AppxManifest.xml` and assets: development identity.
- `BitPack.Explorer.msix`: unsigned sparse identity package.

The EXE and extension DLL are external to the identity package. The main EXE stays an ordinary Win32 executable and remains usable without registration; no package-dependent identity is embedded in its application manifest.

For distribution, sign the MSIX with an appropriately trusted certificate whose subject matches `CN=BitPack` (or update the package publisher), then install using:

```powershell
npm run shell:install -- -Executable C:\Path\To\BitPack\bitpack.exe -SignedPackage C:\Path\To\BitPack.Explorer.msix
```

Windows validates package trust. No certificate private keys or trust-store changes are included. Integrating signed identity registration/removal into NSIS/MSI release installers remains a packaging step; current installers do not automatically add this menu.

References: [Microsoft Explorer command integration](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/integrate-packaged-app-with-file-explorer), [package identity and external content](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/grant-identity-to-nonpackaged-apps).

## Testing

`npm run shell:build` compiles with MSVC `/W4 /WX` and runs native menu, selection, quoting and COM lifetime tests. `scripts/verify-desktop-shell.py` checks the two immediate extraction actions using temporary fixture archives. These checks do not register the package or verify the flyout inside Explorer; test registration and activation on the intended Windows installation separately.
