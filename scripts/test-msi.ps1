# The MSI on real Windows, silently: install to a chosen folder with every
# component (OpenDJ, phpLDAPadmin, Directory Studio, JXplorer + LDAP Admin -
# downloaded by components.ps1, so this needs internet), upgrade to patch+1
# (which must keep that folder and the servers' setup), untick one
# component, uninstall. Run by the GitHub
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
# The components: what each must look like once installed.
$data = "$env:ProgramData\ldap"
function Comp([string] $name) { Join-Path $folder "components\$name" }
function Ldap-Search([string] $base) {
    Add-Type -AssemblyName System.DirectoryServices.Protocols
    $c = New-Object System.DirectoryServices.Protocols.LdapConnection '127.0.0.1:389'
    $c.AuthType = 'Anonymous'; $c.SessionOptions.ProtocolVersion = 3
    try { $c.SendRequest((New-Object System.DirectoryServices.Protocols.SearchRequest $base, '(objectClass=*)', 'Subtree', @('1.1'))).Entries.Count } finally { $c.Dispose() }
}
function Credential([string] $key) { ((Get-Content "$data\credentials.txt") | Where-Object { $_ -like "$key=*" }) -replace '^[^=]+=', '' }
# phpLDAPadmin's own login form, as a browser fills it: admin and its password.
function Pla-Login {
    $jar = Join-Path $env:TEMP "ldap-pla-$PID.cookies"
    Remove-Item $jar -ErrorAction SilentlyContinue
    $page = & curl.exe -s -c $jar -b $jar -L http://127.0.0.1:8090/
    $tok = ([regex]::Match(($page -join "`n"), 'name="_token" value="([^"]+)"')).Groups[1].Value
    $null = & curl.exe -s -c $jar -b $jar -o NUL --data-urlencode "_token=$tok" --data-urlencode 'uid=admin' --data-urlencode "password=$(Credential OPENDJ_ADMIN_PASSWORD)" http://127.0.0.1:8090/login
    $landing = & curl.exe -s -c $jar -b $jar -L http://127.0.0.1:8090/
    Remove-Item $jar -ErrorAction SilentlyContinue
    ($landing -join "`n").Contains('Directory admin')
}
function Listening([int] $port) { @(Get-NetTCPConnection -State Listen -LocalPort $port -ErrorAction SilentlyContinue | ForEach-Object LocalAddress) }
function Servers-Up {
    Check 'OpenDJ service running, on 127.0.0.1 only' { (Get-Service 'OpenDJ Server').Status -eq 'Running' -and ((Listening 389) -join ',') -eq '127.0.0.1' -and ((Listening 4444) -join ',') -eq '127.0.0.1' }
    Check 'OpenDJ holds dc=example,dc=com with the example entries' { (Ldap-Search 'dc=example,dc=com') -ge 20 }
    Check 'phpLDAPadmin service running, on 127.0.0.1 only' { (Get-Service 'ldap-phpldapadmin').Status -eq 'Running' -and ((Listening 8090) -join ',') -eq '127.0.0.1' }
    Check 'phpLDAPadmin: admin logs in' { Pla-Login }
    # The app the installer started reads the machine settings: StartTLS with
    # the installer's certificate, checked - the status light's Encryption.
    Check 'the app reaches OpenDJ with StartTLS, certificate checked' {
        $e = (Invoke-RestMethod 'http://127.0.0.1:3300/api/status').checks | Where-Object { $_.name -eq 'Encryption' }
        $e.state -eq 'ok' -and $e.detail -match 'starttls'
    }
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
Servers-Up
Check 'desktop programs in place' { (Test-Path (Comp 'studio\ApacheDirectoryStudio.exe')) -and (Test-Path (Comp 'jxplorer\jxplorer.bat')) -and (Test-Path (Comp 'ldapadmin\LdapAdmin.exe')) }
Check 'Studio runs on the Java beside it' { (Get-Content (Comp 'studio\ApacheDirectoryStudio.ini')) -contains (Comp 'jre\bin\javaw.exe') }
Check 'machine settings name the servers and tools' {
    $e = Get-Content "$data\env"
    ($e -contains 'LDAP_APP_BASE_DN=dc=example,dc=com') -and ($e -contains 'LDAP_APP_STARTTLS=1') -and
        ($e -contains "LDAP_APP_CA_FILE=$data\opendj-cert.pem") -and ($e -contains 'LDAP_APP_PHPLDAPADMIN_URL=http://127.0.0.1:8090/') -and
        ($e -contains "LDAP_APP_TOOLS_PATH=$(Comp 'studio');$(Comp 'jxplorer');$(Comp 'ldapadmin')")
}
Check 'machine settings readable by users, without a password' { ((Get-Acl "$data\env").Access | Where-Object { $_.IdentityReference -eq 'BUILTIN\Users' }) -and -not (Select-String "$data\env" -Pattern '^[A-Z_]*PASSWORD[A-Z_]*=' -CaseSensitive -Quiet) }
Check 'passwords file: SYSTEM and Administrators only' {
    $ids = @((Get-Acl "$data\credentials.txt").Access | ForEach-Object { "$($_.IdentityReference)" })
    $ids.Count -eq 2 -and $ids -contains 'NT AUTHORITY\SYSTEM' -and $ids -contains 'BUILTIN\Administrators'
}
Check 'OpenDJ folder: SYSTEM and Administrators only' { -not ((Get-Acl "$data\opendj").Access | Where-Object { $_.IdentityReference -match 'Users' }) }
$adminPassword = Credential OPENDJ_ADMIN_PASSWORD

Write-Host "== upgrade to $Up"
Check 'upgrades (running copy stopped first)' { Msi "/i `"$msiUp`"" }
Check 'kept the folder' { (Test-Path "$folder\ldap-backend.exe") -and -not (Test-Path 'C:\Program Files\ldap') }
Check 'one product registered, the new one' { $p = @(Products); $p.Count -eq 1 -and $p[0] -eq $Up }
Check 'serving after the upgrade' { Serving }
Servers-Up
Check 'same directory and passwords (set up once, kept)' { (Credential OPENDJ_ADMIN_PASSWORD) -eq $adminPassword }

Write-Host '== untick Directory Studio (Change)'
$code = (Get-ChildItem 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall' | Where-Object { $_.GetValue('DisplayName') -eq 'ldap' } | Select-Object -First 1).PSChildName
Check 'removes the feature' { Msi "/i $code REMOVE=Studio" }
Check 'Studio gone, Java kept for the others' { -not (Test-Path (Comp 'studio')) -and (Test-Path (Comp 'jre\bin\java.exe')) }
Check 'machine settings no longer name it' { -not (Select-String "$data\env" -Pattern 'studio' -Quiet) }

Write-Host '== uninstall'
Check 'uninstalls' { Msi "/x `"$msiUp`"" }
Check 'stopped' { -not (Get-Process ldap-backend -ErrorAction SilentlyContinue) }
Check 'files, Run value and folder record gone' { -not (Test-Path $folder) -and -not (Get-ItemProperty $runKey).ldap -and -not (Test-Path 'HKLM:\Software\ldap-app\ldap') }
Check 'no product registered' { @(Products).Count -eq 0 }
Check 'settings kept' { Test-Path "$env:APPDATA\ldap\env" }
Check 'services gone, ports free' { -not (Get-Service 'OpenDJ Server', 'ldap-phpldapadmin' -ErrorAction SilentlyContinue) -and -not (Listening 389) -and -not (Listening 8090) }
Check 'machine settings gone; OpenDJ data and passwords kept' { -not (Test-Path "$data\env") -and (Test-Path "$data\opendj\db") -and (Test-Path "$data\credentials.txt") }

if ($failed) { throw "$failed check(s) failed" }
Write-Host 'all passed'
