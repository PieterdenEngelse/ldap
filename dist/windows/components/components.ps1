# The MSI's component checkboxes: the servers and tools the ldap app talks to
# or starts, set up on this PC. Each is downloaded from its own project,
# checked against the sha256 pinned in components.json, and installed.
#
#   components.ps1 install <step>    one step (the MSI runs them one by one,
#                                    so each gets its own progress line)
#   components.ps1 remove <feature>  opendj | phpldapadmin | studio | jxplorer
#   components.ps1 rollback <feature>  remove, and the data a failed install made
#   components.ps1 cleanup           drop Java / PHP / WinSW once nothing needs
#                                    them, and rewrite the machine settings
#
# Steps: jre  opendj  opendj-setup  opendj-service  php  phpldapadmin  winsw
#        pla-setup  studio  jxplorer  ldapadmin  connect
#
# Run by the MSI as SYSTEM (custom actions in dist/windows/ldap.wxs); also by
# hand from an Administrator PowerShell. Every step is idempotent: a program
# whose version matches stays, an existing directory is kept, passwords are
# made once and read back from credentials.txt.
#
# Where things go:
#   <install folder>\components\      this script, components.json (the MSI's),
#                                     and the programs: jre, php, phpldapadmin,
#                                     winsw, studio, jxplorer, ldapadmin
#   %ProgramData%\ldap\opendj\        OpenDJ: program AND its directory data.
#                                     SYSTEM/Administrators only. Kept on remove.
#   %ProgramData%\ldap\env            machine-wide settings for every user of
#                                     the app (envfile.rs): never a password
#   %ProgramData%\ldap\credentials.txt  the passwords, SYSTEM/Administrators only
#   %ProgramData%\ldap\logs\setup.log
#
# Services:
#   OpenDJ             OpenDJ's own Windows service, LocalSystem, 127.0.0.1:389
#                      (LDAP) and 127.0.0.1:4444 (its admin port)
#   ldap-phpldapadmin  PHP's built-in web server under WinSW, account
#                      NT SERVICE\ldap-phpldapadmin, 127.0.0.1:8090
param(
    [Parameter(Position = 0, Mandatory)] [ValidateSet('install', 'remove', 'rollback', 'cleanup')] [string] $Action,
    [Parameter(Position = 1)] [string] $Name = ''
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Console]::OutputEncoding = New-Object Text.UTF8Encoding $false

$Here = $PSScriptRoot
$Data = Join-Path $env:ProgramData 'ldap'
$OpenDJ = Join-Path $Data 'opendj'
$Manifest = Get-Content -Raw (Join-Path $Here 'components.json') | ConvertFrom-Json

$BaseDN = 'dc=example,dc=com'
$RootDN = 'cn=Directory Manager'
$LdapPort = 389
$AdminPort = 4444
$PlaPort = 8090
$PlaService = 'ldap-phpldapadmin'
$Steps = @('jre', 'opendj', 'opendj-setup', 'opendj-service', 'php', 'phpldapadmin', 'winsw', 'pla-setup',
           'studio', 'jxplorer', 'ldapadmin', 'connect')

# ------------------------------------------------------------------ helpers

$LogFile = $null
# To stdout (the MSI log, through WixQuietExec) and setup.log - not to the
# pipeline. Never fatal: a reader of setup.log once made a write throw.
function Log([string] $msg) {
    $line = "$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') $msg"
    [Console]::Out.WriteLine($line)
    if (-not $script:LogFile) { return }
    try {
        $fs = New-Object IO.FileStream($script:LogFile, [IO.FileMode]::Append, [IO.FileAccess]::Write, [IO.FileShare]::ReadWrite)
        try { $b = [Text.Encoding]::UTF8.GetBytes("$line`r`n"); $fs.Write($b, 0, $b.Length) } finally { $fs.Dispose() }
    } catch { }
}

# Run a program; throw with its output if it fails. $Secret values are masked.
function Exec([string] $exe, [string[]] $argList, [string[]] $Secret = @(), [int[]] $OkCodes = @(0), [hashtable] $Env = @{}) {
    $mask = { param($s) foreach ($x in $Secret) { if ($x) { $s = $s.Replace($x, '***') } }; $s }
    Log "> $(Split-Path -Leaf $exe) $(& $mask ($argList -join ' '))"
    $saved = @{}
    foreach ($k in $Env.Keys) { $saved[$k] = [Environment]::GetEnvironmentVariable($k); [Environment]::SetEnvironmentVariable($k, $Env[$k]) }
    # Windows PowerShell 5.1 turns a native program's stderr into error
    # records, which 'Stop' would throw on - the exit code decides instead.
    $ErrorActionPreference = 'Continue'
    try {
        $out = & $exe @argList 2>&1 | ForEach-Object { "$_" }
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = 'Stop'
        foreach ($k in $saved.Keys) { [Environment]::SetEnvironmentVariable($k, $saved[$k]) }
    }
    foreach ($l in $out) { if ($l.Trim()) { Log "  $(& $mask $l)" } }
    if ($OkCodes -notcontains $code) { throw "$(Split-Path -Leaf $exe) exited $code" }
    return $out
}

function New-Password {
    $b = New-Object byte[] 18
    [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($b)
    # hex: nothing to quote in a command line, an LDIF or a .env file
    return -join ($b | ForEach-Object { $_.ToString('x2') })
}

function Write-Utf8([string] $path, [string] $text) {
    [IO.File]::WriteAllText($path, $text, (New-Object Text.UTF8Encoding $false))
}

function Wait-Port([int] $port, [int] $seconds) {
    $until = (Get-Date).AddSeconds($seconds)
    while ((Get-Date) -lt $until) {
        $c = New-Object Net.Sockets.TcpClient
        try { $c.Connect('127.0.0.1', $port); return } catch { Start-Sleep -Milliseconds 500 } finally { $c.Dispose() }
    }
    throw "nothing is listening on 127.0.0.1:$port after $seconds s"
}

# Who holds a port, or $null. $mine: a path prefix that counts as ours.
function Get-PortOwner([int] $port) {
    $l = Get-NetTCPConnection -State Listen -LocalPort $port -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $l) { return $null }
    $p = Get-Process -Id $l.OwningProcess -ErrorAction SilentlyContinue
    if ($p -and $p.Path) { return $p.Path } else { return "pid $($l.OwningProcess)" }
}

# icacls by SID: group names are localised. SYSTEM and Administrators full,
# and (unless -AdminsOnly) Users read: nothing inherited from above.
function Set-BaseAcl([string] $path, [switch] $AdminsOnly) {
    # (OI)(CI) only on a folder: on a file they leave an ACE that grants nothing.
    $inh = if (Test-Path $path -PathType Container) { '(OI)(CI)' } else { '' }
    $grants = @("*S-1-5-18:${inh}F", "*S-1-5-32-544:${inh}F")
    if (-not $AdminsOnly) { $grants += "*S-1-5-32-545:${inh}RX" }
    $args2 = @($path, '/inheritance:r')
    foreach ($g in $grants) { $args2 += '/grant:r'; $args2 += $g }
    Exec icacls.exe $args2 | Out-Null
}

function Read-Credentials {
    $h = [ordered]@{}
    $f = Join-Path $Data 'credentials.txt'
    if (Test-Path $f) { foreach ($l in Get-Content $f) { if ($l -match '^([A-Z0-9_]+)=(.*)$') { $h[$Matches[1]] = $Matches[2] } } }
    return $h
}

function Save-Credentials($h) {
    $f = Join-Path $Data 'credentials.txt'
    $lines = @(
        '# Written by the ldap installer. Only SYSTEM and Administrators can read it.',
        '# Keep it: a repair or upgrade reads it back.',
        '#',
        "# OPENDJ_ADMIN_PASSWORD  uid=admin,$BaseDN - every right on the directory. The",
        "#                        login for phpLDAPadmin (http://127.0.0.1:$PlaPort/): user 'admin'.",
        "# OPENDJ_ROOT_PASSWORD   OpenDJ's '$RootDN' (ldap://127.0.0.1:$LdapPort): its",
        "#                        configuration too; for emergencies.",
        ''
    )
    foreach ($k in $h.Keys) { $lines += "$k=$($h[$k])" }
    if (-not (Test-Path $f)) { New-Item -ItemType File $f | Out-Null; Set-BaseAcl $f -AdminsOnly }
    Write-Utf8 $f (($lines -join "`r`n") + "`r`n")
}

function Start-Log([string] $what) {
    if (-not (Test-Path $Data)) { New-Item -ItemType Directory $Data | Out-Null; Set-BaseAcl $Data }
    New-Item -ItemType Directory -Force (Join-Path $Data 'logs') | Out-Null
    $script:LogFile = Join-Path $Data 'logs\setup.log'
    Log "=== components $what (script in $Here)"
}

# ------------------------------------------------------------- the programs

function Get-Component([string] $name) {
    $c = $Manifest.components | Where-Object { $_.name -eq $name }
    if (-not $c) { throw "no component '$name' in components.json" }
    return $c
}

# Download, check, unpack into $dest (its one top folder flattened). A
# folder whose .version stamp matches is kept. Returns $true if it was new.
function Install-Component([string] $name, [string] $dest = (Join-Path $Here $name)) {
    $c = Get-Component $name
    $stamp = Join-Path $dest '.version'
    if ((Test-Path $stamp) -and ((Get-Content $stamp -Raw).Trim() -eq "$($c.version) $($c.sha256)")) {
        Log "$($c.title) $($c.version) already present"
        return $false
    }
    $tmp = Join-Path $env:TEMP "ldap-components-$name-$PID"
    if (Test-Path $tmp) { Remove-Item -Recurse -Force $tmp }
    New-Item -ItemType Directory $tmp | Out-Null
    try {
        $file = Join-Path $tmp ([IO.Path]::GetFileName([Uri]::UnescapeDataString(([Uri]$c.urls[0]).AbsolutePath)))
        $got = $false
        foreach ($u in $c.urls) {
            Log "downloading $u"
            & curl.exe -fsSL --retry 3 --connect-timeout 30 -o $file $u
            if ($LASTEXITCODE -eq 0) { $got = $true; break }
            Log "  failed (curl $LASTEXITCODE)"
        }
        if (-not $got) { throw "could not download $($c.title) $($c.version) - is this PC online?" }
        $hash = (Get-FileHash -Algorithm SHA256 $file).Hash.ToLower()
        if ($hash -ne $c.sha256) { throw "$($c.title): sha256 $hash does not match the pinned $($c.sha256) - refusing it" }
        Log '  sha256 ok'

        $new = "$dest.new"
        if (Test-Path $new) { Remove-Item -Recurse -Force $new }
        New-Item -ItemType Directory $new | Out-Null
        if ($file -like '*.exe') {
            Copy-Item $file $new
        } else {
            Exec tar.exe @('-xf', $file, '-C', $new) | Out-Null
            $top = @(Get-ChildItem -Force $new)
            if ($top.Count -eq 1 -and $top[0].PSIsContainer) {
                Get-ChildItem -Force $top[0].FullName | Move-Item -Destination $new
                Remove-Item $top[0].FullName
            }
        }
        Set-Content -Path (Join-Path $new '.version') -Value "$($c.version) $($c.sha256)" -Encoding ASCII
        if (Test-Path $dest) { Remove-Item -Recurse -Force $dest }
        Move-Item $new $dest
        Log "$($c.title) $($c.version) installed in $dest"
        return $true
    } finally {
        Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
    }
}

function Assert-VcRuntime {
    # PHP's vs17 build needs the Visual C++ 2015-2022 runtime, 14.40 or newer.
    $k = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64' -ErrorAction SilentlyContinue
    if ($k -and $k.Installed -eq 1 -and [version]($k.Version.TrimStart('v')) -ge [version]'14.40') {
        Log "Visual C++ runtime $($k.Version) present"
        return
    }
    $exe = Join-Path $env:TEMP "vc_redist.x64-$PID.exe"
    Log 'installing the Visual C++ 2015-2022 runtime (aka.ms/vs/17/release/vc_redist.x64.exe)'
    & curl.exe -fsSL --retry 3 -o $exe 'https://aka.ms/vs/17/release/vc_redist.x64.exe'
    if ($LASTEXITCODE -ne 0) { throw 'could not download the Visual C++ runtime' }
    # Not pinned by hash - Microsoft replaces it in place - so its signature is checked.
    $sig = Get-AuthenticodeSignature $exe
    if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') {
        throw "vc_redist.x64.exe is not validly signed by Microsoft ($($sig.Status))"
    }
    $p = Start-Process -FilePath $exe -ArgumentList '/install', '/quiet', '/norestart' -Wait -PassThru
    Remove-Item $exe -ErrorAction SilentlyContinue
    if (@(0, 1638, 3010) -notcontains $p.ExitCode) { throw "vc_redist exited $($p.ExitCode)" }
}

function Test-ServiceExists([string] $name) { [bool](Get-Service -Name $name -ErrorAction SilentlyContinue) }

function Stop-Svc([string] $name) {
    $svc = Get-Service -Name $name -ErrorAction SilentlyContinue
    if ($svc -and $svc.Status -ne 'Stopped') {
        Log "stopping $name"
        Stop-Service -Name $name -Force -ErrorAction SilentlyContinue
        try { $svc.WaitForStatus('Stopped', [TimeSpan]::FromSeconds(60)) } catch { Log "  $name did not stop in 60 s" }
    }
}

function Remove-Svc([string] $name) {
    Stop-Svc $name
    if (Test-ServiceExists $name) {
        Log "removing service $name"
        & sc.exe delete $name | Out-Null
        for ($i = 0; $i -lt 20 -and (Test-ServiceExists $name); $i++) { Start-Sleep -Milliseconds 500 }
    }
}

# ------------------------------------------------------------------- OpenDJ

$Jre = Join-Path $Here 'jre'
function Get-OpenDJService { Get-Service | Where-Object { $_.Name -like 'OpenDJ*' } | Select-Object -First 1 }
function Test-OpenDJConfigured { Test-Path (Join-Path $OpenDJ 'config\config.ldif') }

function Step-OpenDJ {
    if (Test-OpenDJConfigured) {
        # The directory data lives in the same folder as the program: an
        # existing instance is kept as it is, never replaced by a download.
        Log "OpenDJ already set up in $OpenDJ - kept (its data is there)"
        return
    }
    if (Install-Component 'opendj' $OpenDJ) {
        Set-Content -Path (Join-Path $OpenDJ '.created-by-this-install') -Value 'removed when the install succeeds'
    }
    Set-BaseAcl $OpenDJ -AdminsOnly
}

function Step-OpenDJSetup {
    if (Test-OpenDJConfigured) { Log 'OpenDJ is already set up - kept'; return }
    foreach ($p in $LdapPort, $AdminPort) {
        $o = Get-PortOwner $p
        if ($o) { throw "port $p is already in use by $o - OpenDJ needs it" }
    }
    $cred = Read-Credentials
    if (-not $cred.OPENDJ_ROOT_PASSWORD) { $cred.OPENDJ_ROOT_PASSWORD = New-Password; Save-Credentials $cred }
    $pw = $cred.OPENDJ_ROOT_PASSWORD
    # A few example people, so the app and the browsers have something to show.
    Exec (Join-Path $OpenDJ 'setup.bat') @('--cli', '--no-prompt', '--acceptLicense',
        '--rootUserDN', $RootDN, '--rootUserPassword', $pw,
        '--hostname', 'localhost', '--ldapPort', "$LdapPort", '--adminConnectorPort', "$AdminPort",
        '--baseDN', $BaseDN, '--sampleData', '20', '--doNotStart') -Secret @($pw) -Env @{ OPENDJ_JAVA_HOME = $Jre } | Out-Null
    # Loopback only, like the app: nothing on the network reaches it. Every
    # listener (LDAP, the admin port, and the disabled ones) says 0.0.0.0;
    # this dsconfig has no --offline, and the server has never run, so its
    # config.ldif is edited directly - the supported way while it is stopped.
    $cfg = Join-Path $OpenDJ 'config\config.ldif'
    $text = [IO.File]::ReadAllText($cfg)
    $n = ([regex]::Matches($text, '(?m)^ds-cfg-listen-address: 0\.0\.0\.0\r?$')).Count
    Write-Utf8 $cfg ([regex]::Replace($text, '(?m)^ds-cfg-listen-address: 0\.0\.0\.0(?=\r?$)', 'ds-cfg-listen-address: 127.0.0.1'))
    Log "OpenDJ listens on 127.0.0.1 only ($n listeners changed)"
    Log "OpenDJ set up: $BaseDN with 20 example entries, root user '$RootDN' (password in $Data\credentials.txt)"
}

# The everyday admin: a real entry, uid=admin under the base. phpLDAPadmin
# cannot log in as the root DN (cn=Directory Manager lives in cn=config, and
# it refuses a DN that is not in the tree), and the root DN is for emergencies
# anyway. An ACI on the base gives it every right on the data. Once: kept if
# it exists. Through .NET's LDAP client, so no password is on a command line.
function Set-OpenDJAdmin {
    Add-Type -AssemblyName System.DirectoryServices.Protocols
    $P = 'System.DirectoryServices.Protocols'
    $cred = Read-Credentials
    $c = New-Object "$P.LdapConnection" "127.0.0.1:$LdapPort"
    $c.AuthType = 'Basic'; $c.SessionOptions.ProtocolVersion = 3
    $c.Bind((New-Object Net.NetworkCredential($RootDN, $cred.OPENDJ_ROOT_PASSWORD)))
    $admin = "uid=admin,$BaseDN"
    $exists = $true
    try { $null = $c.SendRequest((New-Object "$P.SearchRequest" $admin, '(objectClass=*)', 'Base', @('1.1'))) }
    catch [System.DirectoryServices.Protocols.DirectoryOperationException] { $exists = $false }
    if (-not $exists) {
        if (-not $cred.OPENDJ_ADMIN_PASSWORD) { $cred.OPENDJ_ADMIN_PASSWORD = New-Password; Save-Credentials $cred }
        # Attributes one by one: given as a list, PowerShell picks the
        # AddRequest(dn, objectClass) constructor and sends only that.
        $add = New-Object "$P.AddRequest"
        $add.DistinguishedName = $admin
        foreach ($a in @(
            (New-Object "$P.DirectoryAttribute" 'objectClass', ([object[]]@('top', 'person', 'organizationalPerson', 'inetOrgPerson'))),
            (New-Object "$P.DirectoryAttribute" 'uid', 'admin'),
            (New-Object "$P.DirectoryAttribute" 'cn', 'Directory admin'),
            (New-Object "$P.DirectoryAttribute" 'sn', 'admin'),
            (New-Object "$P.DirectoryAttribute" 'description', 'Made by the ldap installer: every right on this directory (see the ACI on the base).'),
            (New-Object "$P.DirectoryAttribute" 'userPassword', $cred.OPENDJ_ADMIN_PASSWORD))) { [void]$add.Attributes.Add($a) }
        $null = $c.SendRequest($add)
        $aci = "(targetattr=`"*||+`")(version 3.0; acl `"ldap installer: admin`"; allow (all) userdn=`"ldap:///$admin`";)"
        $mod = New-Object "$P.ModifyRequest" $BaseDN, 'Add', 'aci', $aci
        $null = $c.SendRequest($mod)
        Log "OpenDJ: created $admin (password in $Data\credentials.txt) with every right on $BaseDN"
    } else {
        Log "OpenDJ: $admin exists - kept"
    }
    $c.Dispose()
}

# The Java beside it, for every start - the service's too, which has no
# OPENDJ_JAVA_HOME: without one, start-ds.bat stops at "Press any key".
# Written on every install: kept data may point at an older install folder.
# java.properties ends without a newline: the line must get its own.
function Set-OpenDJJava {
    $jp = Join-Path $OpenDJ 'config\java.properties'
    $jt = ([regex]::Replace([IO.File]::ReadAllText($jp), '(?m)^default\.java-home=.*\r?\n?', '')).TrimEnd("`r", "`n")
    Write-Utf8 $jp "$jt`r`ndefault.java-home=$Jre`r`n"
}

# StartTLS on the LDAP port, with a certificate for localhost, 127.0.0.1
# and ::1 that this script makes (20 years, never in a Windows store), so
# the app's connection is encrypted and its certificate checked: the app
# gets the public half, $CertPem, as LDAP_APP_CA_FILE (Step-Connect). It
# goes in OpenDJ's own disabled PKCS12 key manager (config\keystore.p12,
# pin in config\keystore.pin - the folder is admins-only), switched on
# with dsconfig over the admin port. Plain LDAP keeps working: StartTLS
# is offered, not required (phpLDAPadmin and Studio's "No encryption" use
# it, all on 127.0.0.1). Once: an instance with StartTLS on is kept.
$CertPem = Join-Path $Data 'opendj-cert.pem'
function Set-OpenDJTls([string] $service) {
    $cfg = Join-Path $OpenDJ 'config'
    $on = Select-String (Join-Path $cfg 'config.ldif') -Pattern '^ds-cfg-allow-start-tls: true' -Quiet
    if ($on -and (Test-Path $CertPem) -and (Test-Path (Join-Path $cfg 'keystore.p12'))) {
        Log 'OpenDJ: StartTLS already on - kept'
        return
    }
    $pin = New-Password
    $cert = New-SelfSignedCertificate -Subject 'CN=localhost' -FriendlyName 'ldap-tls' `
        -TextExtension @('2.5.29.17={text}DNS=localhost&IPAddress=127.0.0.1&IPAddress=::1', '2.5.29.37={text}1.3.6.1.5.5.7.3.1') `
        -KeyAlgorithm RSA -KeyLength 2048 -KeyUsage DigitalSignature, KeyEncipherment -KeyExportPolicy Exportable `
        -NotAfter (Get-Date).AddYears(20) -CertStoreLocation Cert:\LocalMachine\My
    try {
        Export-PfxCertificate -Cert $cert -FilePath (Join-Path $cfg 'keystore.p12') -CryptoAlgorithmOption TripleDES_SHA1 `
            -Password (ConvertTo-SecureString $pin -AsPlainText -Force) | Out-Null
        [IO.File]::WriteAllText((Join-Path $cfg 'keystore.pin'), $pin)
        $b64 = [Convert]::ToBase64String($cert.RawData, 'InsertLineBreaks') -replace "`r`n", "`n"
        Write-Utf8 $CertPem "-----BEGIN CERTIFICATE-----`n$b64`n-----END CERTIFICATE-----`n"
    } finally {
        Remove-Item "Cert:\LocalMachine\My\$($cert.Thumbprint)" -DeleteKey -ErrorAction SilentlyContinue
    }
    $pw = (Read-Credentials).OPENDJ_ROOT_PASSWORD
    $conn = @('-h', '127.0.0.1', '-p', "$AdminPort", '-D', $RootDN, '-w', $pw, '-X', '-n')
    $ds = Join-Path $OpenDJ 'bat\dsconfig.bat'
    Exec $ds (@('set-key-manager-provider-prop', '--provider-name', 'PKCS12', '--set', 'enabled:true') + $conn) -Secret @($pw) | Out-Null
    Exec $ds (@('set-connection-handler-prop', '--handler-name', 'LDAP Connection Handler',
        '--set', 'allow-start-tls:true', '--set', 'key-manager-provider:PKCS12') + $conn) -Secret @($pw) | Out-Null
    # The handler takes its new key manager at a restart.
    Restart-Service $service
    Wait-Port $LdapPort 120
    Log "OpenDJ: StartTLS on, certificate for localhost and 127.0.0.1 until $($cert.NotAfter.ToString('yyyy-MM-dd')); public half in $CertPem"
}

function Step-OpenDJService {
    Set-OpenDJJava
    $svc = Get-OpenDJService
    if (-not $svc) {
        Exec (Join-Path $OpenDJ 'bat\windows-service.bat') @('--enableService') -Env @{ OPENDJ_JAVA_HOME = $Jre } -OkCodes @(0, 2) | Out-Null
        $svc = Get-OpenDJService
        if (-not $svc) { throw 'windows-service.bat made no OpenDJ service' }
    }
    Exec sc.exe @('config', $svc.Name, 'start=', 'auto') | Out-Null
    if ((Get-Service $svc.Name).Status -ne 'Running') {
        $o = Get-PortOwner $LdapPort
        if ($o) { throw "port $LdapPort is already in use by $o - OpenDJ needs it" }
        Start-Service $svc.Name
    }
    Wait-Port $LdapPort 120
    Set-OpenDJAdmin
    Set-OpenDJTls $svc.Name
    Remove-Item (Join-Path $OpenDJ '.created-by-this-install') -ErrorAction SilentlyContinue
    Log "OpenDJ running as service '$($svc.Name)' on 127.0.0.1:$LdapPort"
}

# ------------------------------------------------------------- phpLDAPadmin

$Php = Join-Path $Here 'php'
$Pla = Join-Path $Here 'phpldapadmin'

function Step-Php {
    Assert-VcRuntime
    Install-Component 'php' | Out-Null
    $ini = @"
; Written by components.ps1 on every install - edits here are overwritten.
; PHP for phpLDAPadmin only (PHP's built-in web server, 127.0.0.1:$PlaPort).
extension_dir = "$Php\ext"
extension = fileinfo
extension = ldap
extension = mbstring
extension = openssl
extension = sodium
zend_extension = opcache
memory_limit = 256M
opcache.enable = 1
opcache.enable_cli = 1
expose_php = Off
session.cookie_httponly = 1
session.cookie_samesite = "Lax"
"@
    Write-Utf8 (Join-Path $Php 'php.ini') $ini
}

function Step-PlaSetup {
    $envFile = Join-Path $Pla '.env'
    $key = $null
    if (Test-Path $envFile) { foreach ($l in Get-Content $envFile) { if ($l -match '^APP_KEY=(base64:.+)$') { $key = $Matches[1] } } }
    if (-not $key) {
        $b = New-Object byte[] 32; [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($b)
        $key = 'base64:' + [Convert]::ToBase64String($b)
    }
    $base = if (Get-OpenDJService) { $BaseDN } else { '' }
    Write-Utf8 $envFile (@(
        '# Written by the ldap installer (components.ps1) on every install.',
        'APP_NAME=phpLDAPadmin', 'APP_ENV=production', "APP_KEY=$key", 'APP_DEBUG=false',
        "APP_URL=http://127.0.0.1:$PlaPort", 'LOG_CHANNEL=daily', 'CACHE_DRIVER=file', 'SESSION_DRIVER=file',
        'LDAP_HOST=127.0.0.1', "LDAP_PORT=$LdapPort", "LDAP_BASE_DN=$base",
        '# Log in as admin (uid=admin under the base; password in credentials.txt)',
        'LDAP_LOGIN_ATTR=uid', 'LDAP_LOGIN_ATTR_DESC="User ID"', 'LDAP_LOGIN_OBJECTCLASS=inetOrgPerson',
        'LDAP_UPDATE_ENABLED=false', 'LDAP_CACHE=false'
    ) -join "`r`n")

    # The service: PHP's built-in web server with Laravel's router, as its
    # own virtual account, which may write only storage\ and bootstrap\cache.
    $o = Get-PortOwner $PlaPort
    if ($o -and $o -notlike "$Php*") { throw "port $PlaPort is already in use by $o - phpLDAPadmin needs it" }
    Remove-Svc $PlaService
    $svcDir = Join-Path $Here 'services'
    New-Item -ItemType Directory -Force $svcDir | Out-Null
    Copy-Item (Join-Path $Here 'winsw\WinSW-x64.exe') (Join-Path $svcDir "$PlaService.exe") -Force
    $esc = { param($s) [Security.SecurityElement]::Escape($s) }
    $router = Join-Path $Pla 'vendor\laravel\framework\src\Illuminate\Foundation\resources\server.php'
    $argLine = "-c `"$Php\php.ini`" -S 127.0.0.1:$PlaPort -t `"$Pla\public`" `"$router`""
    $logs = Join-Path $Data 'logs'
    Write-Utf8 (Join-Path $svcDir "$PlaService.xml") (@(
        '<service>', "  <id>$PlaService</id>", '  <name>ldap phpLDAPadmin</name>',
        "  <description>phpLDAPadmin for the ldap app, on http://127.0.0.1:$PlaPort/ (PHP's built-in web server)</description>",
        "  <executable>$(& $esc (Join-Path $Php 'php.exe'))</executable>", "  <arguments>$(& $esc $argLine)</arguments>",
        "  <workingdirectory>$(& $esc (Join-Path $Pla 'public'))</workingdirectory>",
        '  <startmode>Automatic</startmode>', '  <onfailure action="restart" delay="10 sec" />',
        "  <logpath>$(& $esc $logs)</logpath>", '  <log mode="roll-by-size"><sizeThreshold>10240</sizeThreshold><keepFiles>3</keepFiles></log>',
        '</service>', '') -join "`r`n")
    Exec (Join-Path $svcDir "$PlaService.exe") @('install') | Out-Null
    Exec sc.exe @('config', $PlaService, 'obj=', "NT SERVICE\$PlaService", 'start=', 'auto') | Out-Null
    $acct = "NT SERVICE\$PlaService"
    foreach ($d in (Join-Path $Pla 'storage'), (Join-Path $Pla 'bootstrap\cache')) {
        Exec icacls.exe @($d, '/grant', "${acct}:(OI)(CI)M") | Out-Null
    }
    Exec icacls.exe @($envFile, '/inheritance:r', '/grant:r', '*S-1-5-18:F', '/grant:r', '*S-1-5-32-544:F', '/grant:r', "${acct}:R") | Out-Null
    Exec icacls.exe @($logs, '/grant', "${acct}:(OI)(CI)M") | Out-Null
    Exec icacls.exe @($Data, '/grant', "${acct}:(RX)") | Out-Null

    Start-Service $PlaService
    Wait-Port $PlaPort 60
    $code = & curl.exe -s -o NUL -w '%{http_code}' "http://127.0.0.1:$PlaPort/"
    Log "phpLDAPadmin answers HTTP $code at http://127.0.0.1:$PlaPort/"
    if ($code -notmatch '^(200|302)$') {
        $f = Join-Path $Pla 'storage\logs'
        Get-ChildItem $f -Filter *.log -ErrorAction SilentlyContinue | Sort-Object LastWriteTime | Select-Object -Last 1 |
            ForEach-Object { Log "last lines of $($_.FullName):"; Get-Content $_.FullName -Tail 8 | ForEach-Object { Log "  $_" } }
        throw "phpLDAPadmin answered HTTP $code"
    }
}

# --------------------------------------------------------- desktop programs

function Step-Studio {
    Install-Component 'studio' | Out-Null
    # Its own Java: -vm must come before -vmargs in the .ini.
    $ini = Join-Path $Here 'studio\ApacheDirectoryStudio.ini'
    $lines = @(Get-Content $ini | Where-Object { $_ -notmatch '^-vm$' -and $_ -notlike '*\jre\bin\javaw.exe' })
    $i = [array]::IndexOf($lines, '-vmargs'); if ($i -lt 0) { $i = $lines.Count }
    $lines = $lines[0..($i - 1)] + @('-vm', (Join-Path $Jre 'bin\javaw.exe')) + $(if ($i -lt $lines.Count) { $lines[$i..($lines.Count - 1)] } else { @() })
    Write-Utf8 $ini (($lines -join "`r`n") + "`r`n")
}

function Step-JXplorer {
    Install-Component 'jxplorer' | Out-Null
    # Its own jxplorer.bat wants java on PATH and to be started in its folder.
    $bat = @"
@echo off
rem Written by the ldap installer: JXplorer with the Java installed beside it.
cd /d "%~dp0"
start "" "%~dp0..\jre\bin\javaw.exe" -classpath ".;jars/*" -Dfile.encoding=utf-8 %JXOPTS% com.ca.directory.jxplorer.JXplorer %*
"@
    Set-Content -Path (Join-Path $Here 'jxplorer\jxplorer.bat') -Value $bat -Encoding ASCII
}

# ------------------------------------------------------------------ connect

# %ProgramData%\ldap\env: what the app should know about what is installed,
# for every user (envfile.rs reads it after the user's own file).
function Step-Connect {
    $lines = @()
    if (Get-OpenDJService) {
        $lines += "LDAP_APP_URL=ldap://127.0.0.1:$LdapPort"
        $lines += "LDAP_APP_BASE_DN=$BaseDN"
        # Encrypted and the certificate checked: the Encryption status check is green.
        if (Test-Path $CertPem) { $lines += 'LDAP_APP_STARTTLS=1'; $lines += "LDAP_APP_CA_FILE=$CertPem" }
    }
    if (Test-ServiceExists $PlaService) { $lines += "LDAP_APP_PHPLDAPADMIN_URL=http://127.0.0.1:$PlaPort/" }
    $tools = @()
    foreach ($t in 'studio', 'jxplorer', 'ldapadmin') { $d = Join-Path $Here $t; if (Test-Path $d) { $tools += $d } }
    if ($tools) { $lines += "LDAP_APP_TOOLS_PATH=$($tools -join ';')" }
    $f = Join-Path $Data 'env'
    if ($lines) {
        $head = @('# Written by the ldap installer on every install, change or repair: what it',
                  '# set up for every user of this PC. Readable by every user - no passwords.',
                  '# Your own %APPDATA%\ldap\env wins over anything here.', '')
        Write-Utf8 $f ((($head + $lines) -join "`r`n") + "`r`n")
        Log "machine settings ($f): $($lines -join ', ')"
    } elseif (Test-Path $f) {
        Remove-Item $f; Log "removed $f (nothing installed)"
    }
}

# ------------------------------------------------------------------- remove

function Remove-Folder([string] $d) {
    if (Test-Path $d) {
        Remove-Item -Recurse -Force $d -ErrorAction SilentlyContinue
        if (Test-Path $d) { Log "could not remove all of $d (a file in use?)" } else { Log "removed $d" }
    }
}

function Remove-Feature([string] $f, [bool] $fresh) {
    switch ($f) {
        'opendj' {
            $svc = Get-OpenDJService
            if ($svc) {
                Stop-Svc $svc.Name
                if (Test-Path (Join-Path $OpenDJ 'bat\windows-service.bat')) {
                    Exec (Join-Path $OpenDJ 'bat\windows-service.bat') @('--disableService') -Env @{ OPENDJ_JAVA_HOME = $Jre } -OkCodes @(0, 1, 2, 3) | Out-Null
                }
                Remove-Svc $svc.Name
            }
            if ($fresh -and (Test-Path (Join-Path $OpenDJ '.created-by-this-install'))) {
                Remove-Folder $OpenDJ
                Remove-Item $CertPem -ErrorAction SilentlyContinue
            } elseif (Test-Path $OpenDJ) {
                Log "kept $OpenDJ - OpenDJ with its directory data. Delete it by hand to drop them."
            }
        }
        'phpldapadmin' {
            Remove-Svc $PlaService
            Remove-Folder (Join-Path $Here 'services')
            Remove-Folder $Pla
        }
        'studio' { Remove-Folder (Join-Path $Here 'studio') }
        'jxplorer' { Remove-Folder (Join-Path $Here 'jxplorer'); Remove-Folder (Join-Path $Here 'ldapadmin') }
        default { throw "unknown feature '$f'" }
    }
}

# Shared parts nothing needs any more; then the machine settings.
function Do-Cleanup {
    $javaUsers = (Get-OpenDJService) -or (Test-Path (Join-Path $Here 'studio')) -or (Test-Path (Join-Path $Here 'jxplorer'))
    if (-not $javaUsers) { Remove-Folder $Jre }
    if (-not (Test-Path $Pla)) { Remove-Folder $Php; Remove-Folder (Join-Path $Here 'winsw') }
    Step-Connect
}

try {
    switch ($Action) {
        'install' {
            if ($Steps -notcontains $Name) { throw "unknown step '$Name' (one of: $($Steps -join ', '))" }
            Start-Log "install $Name"
            switch ($Name) {
                'jre' { Install-Component 'jre' | Out-Null }
                'opendj' { Step-OpenDJ }
                'opendj-setup' { Step-OpenDJSetup }
                'opendj-service' { Step-OpenDJService }
                'php' { Step-Php }
                'phpldapadmin' { Install-Component 'phpldapadmin' | Out-Null }
                'winsw' { Install-Component 'winsw' | Out-Null }
                'pla-setup' { Step-PlaSetup }
                'studio' { Step-Studio }
                'jxplorer' { Step-JXplorer }
                'ldapadmin' { Install-Component 'ldapadmin' | Out-Null }
                'connect' { Step-Connect }
            }
        }
        'remove' { Start-Log "remove $Name"; Remove-Feature $Name $false }
        'rollback' { Start-Log "rollback $Name"; Remove-Feature $Name $true; Do-Cleanup }
        'cleanup' { Start-Log 'cleanup'; Do-Cleanup }
    }
    exit 0
} catch {
    Log "FAILED: $($_.Exception.Message)"
    Log "  at $($_.InvocationInfo.PositionMessage -replace '\r?\n', ' ')"
    exit 1
}
