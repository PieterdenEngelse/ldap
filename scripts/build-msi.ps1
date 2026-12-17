# Build the ldap MSI with WiX v5 - on Windows, because of the setup wizard
# (wixl, which builds on Linux, cannot make dialogs).
#
#   scripts\build-msi.ps1 [-Version 0.1.1] [-Zip path\to\ldap-<v>-windows-x64.zip] [-Out dist\out]
#
# Needs the Windows zip `just dist-windows` makes on Linux (the exe and its
# web/ come from there, never rebuilt here) - by default
# dist\out\ldap-<version>-windows-x64.zip - and the .NET SDK (8 or newer).
# WiX itself is installed on first use as a dotnet global tool, pinned to
# 5.0.2, with the UI extension.
#
# -Version sets the MSI's ProductVersion only (an upgrade test builds a
# patch+1 MSI from the same zip); without it, the version is Cargo.toml's,
# the MSI is also copied to ldap-x64.msi (the README's link name) and both
# are added to dist\out\SHA256SUMS if `just dist` wrote one.
#
# Writes dist\out\ldap-<version>-x64.msi. Run from Windows PowerShell or
# pwsh; an elevated shell is not needed.
param(
    [string] $Version = '',
    [string] $Zip = '',
    [string] $Out = 'dist\out'
)
$ErrorActionPreference = 'Stop'
$WixVersion = '5.0.2'
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$cargoVersion = (Select-String -Path Cargo.toml -Pattern '^version = "(.*)"$' | Select-Object -First 1).Matches[0].Groups[1].Value
$release = -not $Version
if (-not $Version) { $Version = $cargoVersion }
if (-not $Zip) { $Zip = "$Out\ldap-$cargoVersion-windows-x64.zip" }
if (-not (Test-Path $Zip)) { throw "$Zip is missing - run ``just dist-windows`` (Linux) and copy it here, or pass -Zip" }

# --- WiX v5, pinned. v6 and later require accepting the OSMF EULA.
$env:PATH += ";$env:USERPROFILE\.dotnet\tools"
$wix = Get-Command wix -ErrorAction SilentlyContinue
$have = if ($wix) { (& wix --version) -replace '\+.*$', '' } else { '' }
if ($have -ne $WixVersion) {
    # nuget.org named explicitly: a fresh .NET SDK may have no feed configured
    $feed = @('--add-source', 'https://api.nuget.org/v3/index.json')
    if ($have) { & dotnet tool update --global wix --version $WixVersion @feed } else { & dotnet tool install --global wix --version $WixVersion @feed }
    if ($LASTEXITCODE -ne 0) { throw 'installing WiX failed' }
}
# UI: the wizard's dialogs. Util: WixQuietExec, which runs the components
# script (dist/windows/components) with no console window.
$exts = @('WixToolset.UI.wixext', 'WixToolset.Util.wixext')
foreach ($ext in $exts) {
if (-not ((& wix extension list --global) -match "^$([regex]::Escape($ext)) $([regex]::Escape($WixVersion))")) {
    # `wix extension add` reads only NuGet config files: give it one naming
    # nuget.org, in a scratch folder, rather than changing the user's.
    $cfg = Join-Path $env:TEMP "ldap-nuget-$PID"
    New-Item -ItemType Directory -Force $cfg | Out-Null
    Set-Content -Path (Join-Path $cfg 'nuget.config') -Encoding UTF8 -Value @'
<?xml version="1.0" encoding="utf-8"?>
<configuration><packageSources><add key="nuget.org" value="https://api.nuget.org/v3/index.json" /></packageSources></configuration>
'@
    Push-Location $cfg
    try { & wix extension add --global "$ext/$WixVersion" } finally { Pop-Location; Remove-Item -Recurse -Force $cfg }
    if ($LASTEXITCODE -ne 0) { throw "adding $ext failed" }
}
}

# --- the exe and web/ from the zip; install.md and LDAP.url from the repo
$stage = Join-Path $Root 'dist\stage\windows-msi'
Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
Expand-Archive -Path $Zip -DestinationPath $stage
foreach ($f in 'ldap-backend.exe', 'web\index.html') {
    if (-not (Test-Path (Join-Path $stage $f))) { throw "$Zip has no $f" }
}
Remove-Item (Join-Path $stage 'install.md'), (Join-Path $stage 'LDAP.url') -ErrorAction SilentlyContinue

New-Item -ItemType Directory -Force $Out | Out-Null
$msi = Join-Path $Out "ldap-$Version-x64.msi"
# Sources by bind path: the stage (exe), docs (install.md), dist\windows
# (LDAP.url, components\*); `web` names the bundle for <Files Include="!(bindpath.web)**">.
& wix build -arch x64 -d "Version=$Version" -ext $exts[0] -ext $exts[1] `
    -bindpath $stage -bindpath "web=$(Join-Path $stage 'web')" `
    -bindpath (Join-Path $Root 'docs') -bindpath (Join-Path $Root 'dist\windows') `
    -o $msi dist\windows\ldap.wxs dist\windows\ldap-ui.wxs
if ($LASTEXITCODE -ne 0) { throw 'wix build failed' }
Remove-Item ($msi -replace '\.msi$', '.wixpdb') -ErrorAction SilentlyContinue
if ($release) {
    $plain = Join-Path $Out 'ldap-x64.msi'
    Copy-Item $msi $plain
    # `just dist` wrote SHA256SUMS on Linux, without the MSI: add it (sha256sum's format, LF).
    $sums = Join-Path $Out 'SHA256SUMS'
    if (Test-Path $sums) {
        $names = @((Split-Path -Leaf $msi), 'ldap-x64.msi')
        $lines = @(Get-Content $sums | Where-Object { $names -notcontains ($_ -replace '^\S+\s+\*?', '') })
        foreach ($f in $msi, $plain) { $lines += '{0}  {1}' -f (Get-FileHash -Algorithm SHA256 $f).Hash.ToLower(), (Split-Path -Leaf $f) }
        [IO.File]::WriteAllText((Resolve-Path $sums), (($lines | Sort-Object { $_ -replace '^\S+\s+', '' }) -join "`n") + "`n")
    }
}
Get-Item $msi | Select-Object FullName, Length
