# The MSI on real Windows, silently: install to a chosen folder, upgrade to
# patch+1 (which must keep that folder), uninstall. Run by the GitHub
# workflow on its Windows runner, after build-msi.ps1 built both MSIs:
#
#   scripts\build-msi.ps1; scripts\build-msi.ps1 -Version <patch+1>
#   scripts\test-msi.ps1 -Version <v> -Up <patch+1>
#
# Needs an elevated shell, and changes the machine (it installs ldap and
# starts it on 127.0.0.1:3300): meant for a throwaway runner, not a PC in
# use. The wizard's pages are not tested here; silent installs skip them.
param(
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [string] $Up,
    [string] $Out = 'dist\out'
)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$folder = 'C:\ldap-test\'
$runKey = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Run'
$failed = 0

function Check([string] $what, [scriptblock] $test) {
    $ok = try { [bool](& $test) } catch { $false }
    if ($ok) { Write-Host "  PASS $what" } else { Write-Host "  FAIL $what"; $script:failed++ }
}
function Msi([string] $arguments) {
    $log = Join-Path $env:TEMP "ldap-msi-$([guid]::NewGuid()).log"
    $p = Start-Process msiexec.exe -ArgumentList "$arguments /qn /l*v `"$log`"" -Wait -PassThru
    if ($p.ExitCode -ne 0) { Get-Content $log -Tail 60 | Write-Host }
    $p.ExitCode -eq 0
}
# The page, not /api/status: that answers 502 with no LDAP server on 389, as here.
function Serving {
    for ($k = 0; $k -lt 30; $k++) {
        try { if ((Invoke-WebRequest 'http://127.0.0.1:3300/' -UseBasicParsing -TimeoutSec 2).StatusCode -eq 200) { return $true } } catch {}
        Start-Sleep 1
    }
    $false
}
# GetValue, not Get-ItemProperty: one malformed entry of another program makes that throw.
function Products { @(Get-ChildItem 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall' | Where-Object { $_.GetValue('DisplayName') -eq 'ldap' } | ForEach-Object { $_.GetValue('DisplayVersion') }) }

$msi = (Resolve-Path "$Out\ldap-$Version-x64.msi").Path
$msiUp = (Resolve-Path "$Out\ldap-$Up-x64.msi").Path

Write-Host "== install $Version to $folder"
Check 'installs' { Msi "/i `"$msi`" INSTALLFOLDER=$folder" }
Check 'files in the chosen folder' { (Test-Path "$folder\ldap-backend.exe") -and (Test-Path "$folder\web\index.html") -and (Test-Path "$folder\install.md") }
Check 'Start menu link' { Test-Path "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\ldap\LDAP.url" }
Check 'Run value starts it from there, without opening the page' { (Get-ItemProperty $runKey).ldap -eq "`"${folder}ldap-backend.exe`" serve" }
Check 'folder remembered' { (Get-ItemProperty 'HKLM:\Software\ldap-app\ldap').InstallFolder -eq $folder }
Check "folder has Program Files' rights, not C:\'s" {
    $acl = Get-Acl $folder
    $users = $acl.Access | Where-Object { $_.IdentityReference -eq 'BUILTIN\Users' }
    $acl.AreAccessRulesProtected -and $users -and -not ($users | Where-Object { $_.FileSystemRights -match 'Write|Modify|FullControl|CreateFiles' }) -and
        -not ($acl.Access | Where-Object { $_.IdentityReference -match 'Authenticated Users' })
}
Check 'started after install' { Serving }

Write-Host "== upgrade to $Up"
Check 'upgrades (running copy stopped first)' { Msi "/i `"$msiUp`"" }
Check 'kept the folder' { (Test-Path "$folder\ldap-backend.exe") -and -not (Test-Path 'C:\Program Files\ldap') }
Check 'one product registered, the new one' { $p = @(Products); $p.Count -eq 1 -and $p[0] -eq $Up }
Check 'serving after the upgrade' { Serving }

Write-Host '== uninstall'
Check 'uninstalls' { Msi "/x `"$msiUp`"" }
Check 'stopped' { -not (Get-Process ldap-backend -ErrorAction SilentlyContinue) }
Check 'files, Run value and folder record gone' { -not (Test-Path $folder) -and -not (Get-ItemProperty $runKey).ldap -and -not (Test-Path 'HKLM:\Software\ldap-app\ldap') }
Check 'no product registered' { @(Products).Count -eq 0 }
Check 'settings kept' { Test-Path "$env:APPDATA\ldap\env" }

if ($failed) { throw "$failed check(s) failed" }
Write-Host 'all passed'
