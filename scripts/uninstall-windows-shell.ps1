$ErrorActionPreference = 'Stop'
Get-AppxPackage -Name 'BitPack.Explorer' | Remove-AppxPackage
Write-Host 'Removed the current user BitPack Explorer registration. Default archive associations were not changed.'
