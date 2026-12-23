//! The tiles on each SSO tile's own page (/sso/:os/:topic), and the page
//! each of those opens (/sso/:os/:topic/:part): practical, step by step.
//! A part belongs to one topic of sso.rs; topics shared by both OS pages
//! have parts that cover Linux and Windows alike. Commands use example.org
//! names throughout.

/// One step on a part's page: heading, what it does, commands ("" = none).
pub(super) type Step = (&'static str, &'static str, &'static str);

pub(super) struct Part {
    pub topic: &'static str,
    pub slug: &'static str,
    pub title: &'static str,
    /// The line on the tile.
    pub summary: &'static str,
    /// The tile's modal.
    pub about: &'static str,
    /// Its page.
    pub steps: &'static [Step],
}

pub(super) fn parts(topic: &str) -> impl Iterator<Item = &'static Part> + '_ {
    PARTS.iter().filter(move |p| p.topic == topic)
}

pub(super) fn part(topic: &str, slug: &str) -> Option<&'static Part> {
    PARTS.iter().find(|p| p.topic == topic && p.slug == slug)
}

pub(super) static PARTS: &[Part] = &[
    // ---- Linux: running the identity provider
    Part {
        topic: "running-the-idp",
        slug: "keycloak-nixos",
        title: "Keycloak on NixOS",
        summary: "services.keycloak sets up Keycloak with its own PostgreSQL database; one rebuild and the admin console answers.",
        about: r#"NixOS has a module for Keycloak: it installs it, creates a local PostgreSQL database for it, and runs it as a systemd service. The settings are Keycloak's own options, written as Nix. The first admin account is made from initialAdminPassword at the first start only; change it in the console afterwards."#,
        steps: &[
            ("1. Turn it on", r#"In configuration.nix. Keycloak normally sits behind a reverse proxy that does TLS; proxy-headers tells it to trust the proxy's X-Forwarded headers."#,
             r#"services.keycloak = {
  enable = true;
  initialAdminPassword = "change-me";   # first start only
  database.passwordFile = "/run/secrets/keycloak-db";
  settings = {
    hostname = "sso.example.org";
    http-enabled = true;
    http-port = 8080;
    proxy-headers = "xforwarded";
  };
};"#),
            ("2. Put a proxy with TLS in front", r#"Any reverse proxy works; with nginx on NixOS and a certificate from ACME:"#,
             r#"services.nginx.virtualHosts."sso.example.org" = {
  forceSSL = true;
  enableACME = true;
  locations."/".proxyPass = "http://127.0.0.1:8080";
};"#),
            ("3. Rebuild and check", r#"The admin console is at /admin; log in as admin with the initial password and change it at once."#,
             r#"sudo nixos-rebuild switch
systemctl status keycloak
journalctl -u keycloak -e
curl -s https://sso.example.org/realms/master/.well-known/openid-configuration | head -c 200"#),
        ],
    },
    Part {
        topic: "running-the-idp",
        slug: "keycloak-container",
        title: "Keycloak in a container",
        summary: "On Debian, Ubuntu, RHEL or Fedora: the official image with podman or docker, start-dev to try, start with a hostname for real use.",
        about: r#"Keycloak has no Debian package, and the Red Hat build needs a subscription, so on most distributions the official container image is the easy way. start-dev runs with an in-memory database and plain HTTP - for trying only. start needs a hostname, TLS (or a proxy) and a real database."#,
        steps: &[
            ("1. Try it", r#"The bootstrap admin variables create the first admin account; they are read only when no admin exists yet."#,
             r#"podman run -d --name keycloak -p 8080:8080 \
  -e KC_BOOTSTRAP_ADMIN_USERNAME=admin \
  -e KC_BOOTSTRAP_ADMIN_PASSWORD=change-me \
  quay.io/keycloak/keycloak:26.0 start-dev
# open http://localhost:8080/admin"#),
            ("2. Run it for real", r#"With PostgreSQL and a hostname, behind a TLS proxy:"#,
             r#"podman run -d --name keycloak -p 127.0.0.1:8080:8080 \
  -e KC_DB=postgres -e KC_DB_URL=jdbc:postgresql://db.example.org/keycloak \
  -e KC_DB_USERNAME=keycloak -e KC_DB_PASSWORD=... \
  -e KC_HOSTNAME=https://sso.example.org -e KC_PROXY_HEADERS=xforwarded \
  -e KC_HTTP_ENABLED=true \
  quay.io/keycloak/keycloak:26.0 start"#),
            ("3. Keep it running", r#"Let systemd start the container at boot: podman writes the unit for you."#,
             r#"podman generate systemd --new --name keycloak > ~/.config/systemd/user/keycloak.service
systemctl --user enable --now keycloak
podman logs -f keycloak"#),
        ],
    },
    Part {
        topic: "running-the-idp",
        slug: "authelia",
        title: "Authelia",
        summary: "A small login portal in front of a reverse proxy, with LDAP as its user store and its own OIDC provider.",
        about: r#"Authelia is lighter than Keycloak: one Go binary with a YAML file. It sits beside nginx, Traefik or Caddy, which ask it before passing a request on; it can also act as an OpenID Connect provider for applications that speak OIDC. Its users come from a file or from LDAP."#,
        steps: &[
            ("1. Run it", r#"NixOS has services.authelia.instances.<name>; elsewhere use the authelia/authelia container or the Debian/RPM packages from Authelia's own repository."#,
             r#"services.authelia.instances.main = {
  enable = true;
  secrets.jwtSecretFile = "/run/secrets/authelia-jwt";
  secrets.storageEncryptionKeyFile = "/run/secrets/authelia-storage";
  settings = { /* as in step 2 */ };
};"#),
            ("2. Point it at LDAP", r#"In configuration.yml (or settings in Nix). The service account's password goes in AUTHELIA_AUTHENTICATION_BACKEND_LDAP_PASSWORD_FILE, not in the file."#,
             r#"authentication_backend:
  ldap:
    address: ldaps://ldap.example.org
    implementation: custom
    base_dn: dc=example,dc=org
    additional_users_dn: ou=people
    users_filter: (&({username_attribute}={input})(objectClass=inetOrgPerson))
    additional_groups_dn: ou=groups
    groups_filter: (member={dn})
    user: cn=authelia,ou=services,dc=example,dc=org
    attributes:
      username: uid
      mail: mail
      group_name: cn"#),
            ("3. Check it", r#"Authelia checks its configuration at start and refuses to run with an error; the log says whether the LDAP bind worked."#,
             r#"authelia validate-config --config /etc/authelia/configuration.yml
journalctl -u authelia-main -e | grep -i ldap"#),
        ],
    },
    // ---- Linux: desktop SSO with Kerberos
    Part {
        topic: "kerberos-desktop",
        slug: "sssd-krb5",
        title: "SSSD with Kerberos passwords",
        summary: "id_provider = ldap for who the user is, auth_provider = krb5 for the password: the login then leaves a ticket behind.",
        about: r#"When SSSD checks the password with Kerberos instead of an LDAP bind, the login gets a ticket-granting ticket from the KDC and stores it for the session. That ticket is what makes desktop SSO work: the browser, ssh and other tools hand it on instead of asking for the password. Against FreeIPA or Active Directory, the ipa or ad provider does the same by itself."#,
        steps: &[
            ("1. Install", r#"SSSD with its Kerberos part and the Kerberos client tools."#,
             r#"# Debian, Ubuntu
sudo apt install sssd-ldap sssd-krb5 krb5-user
# Fedora, RHEL
sudo dnf install sssd-ldap sssd-krb5 krb5-workstation
sudo authselect select sssd --force
# NixOS: services.sssd.enable = true; security.krb5.enable = true;"#),
            ("2. Configure", r#"/etc/sssd/sssd.conf, owned by root, mode 600 - SSSD refuses to start otherwise. On NixOS the same text goes in services.sssd.config."#,
             r#"[sssd]
services = nss, pam
domains = example.org

[domain/example.org]
id_provider = ldap
auth_provider = krb5
ldap_uri = ldaps://ldap.example.org
ldap_search_base = dc=example,dc=org
krb5_server = kdc.example.org
krb5_realm = EXAMPLE.ORG
cache_credentials = true
krb5_store_password_if_offline = true"#),
            ("3. Check the ticket", r#"Log in as a directory user - console, ssh with a password, or the desktop - and list the tickets. A krbtgt line means the login got its ticket."#,
             r#"klist
# Default principal: jdoe@EXAMPLE.ORG
#   krbtgt/EXAMPLE.ORG@EXAMPLE.ORG
sudo sssctl domain-status example.org"#),
        ],
    },
    Part {
        topic: "kerberos-desktop",
        slug: "browsers",
        title: "Browsers that pass the ticket",
        summary: "Firefox and Chrome send the ticket only to hosts they are told to trust: a policy file per browser.",
        about: r#"A browser never offers a Kerberos ticket to just any site: it would hand out who you are. It does so only for hosts on its list, when the site answers WWW-Authenticate: Negotiate. On a managed machine the list is a policy file, the same for every user; a single user can also set it in Firefox's about:config."#,
        steps: &[
            ("1. Firefox", r#"System-wide: /etc/firefox/policies/policies.json (NixOS: programs.firefox.policies). Per user: about:config, network.negotiate-auth.trusted-uris."#,
             r#"{
  "policies": {
    "Authentication": {
      "SPNEGO": ["sso.example.org"]
    }
  }
}"#),
            ("2. Chrome and Chromium", r#"A JSON file in /etc/opt/chrome/policies/managed/ (Chromium: /etc/chromium/policies/managed/; NixOS: programs.chromium.extraOpts)."#,
             r#"{ "AuthServerAllowlist": "sso.example.org" }"#),
            ("3. Check", r#"Each browser shows the policies it read; then open the identity provider's login and watch for the form not appearing."#,
             r#"# Firefox: about:policies     Chrome: chrome://policy
klist    # after the visit: a ticket for HTTP/sso.example.org@EXAMPLE.ORG"#),
        ],
    },
    Part {
        topic: "kerberos-desktop",
        slug: "keytab",
        title: "The identity provider's keytab",
        summary: "A service principal HTTP/sso.example.org and its key in a file, so the identity provider can read the tickets browsers send.",
        about: r#"A browser's ticket is encrypted for one service: HTTP/ followed by the host name in the address bar. The identity provider needs that principal's key, in a keytab file, to decrypt it and learn who the user is. The host name must be the one users type; a CNAME is resolved first, so the principal must match the name it resolves to."#,
        steps: &[
            ("1. Make the principal and keytab", r#"On an MIT KDC with kadmin, or on FreeIPA:"#,
             r#"# MIT Kerberos
sudo kadmin.local -q "addprinc -randkey HTTP/sso.example.org"
sudo kadmin.local -q "ktadd -k /etc/keycloak/http.keytab HTTP/sso.example.org"
# FreeIPA
ipa service-add HTTP/sso.example.org
ipa-getkeytab -s ipa.example.org -p HTTP/sso.example.org -k /etc/keycloak/http.keytab"#),
            ("2. Give it to Keycloak", r#"User federation > your LDAP provider > Kerberos integration: Allow Kerberos authentication on, Kerberos realm EXAMPLE.ORG, Server principal HTTP/sso.example.org@EXAMPLE.ORG, KeyTab /etc/keycloak/http.keytab. The file must be readable by the Keycloak user only."#,
             r#"sudo chown keycloak: /etc/keycloak/http.keytab
sudo chmod 600 /etc/keycloak/http.keytab"#),
            ("3. Check", r#"The keytab lists the principal; curl with --negotiate sends a ticket the way a browser does."#,
             r#"sudo klist -k /etc/keycloak/http.keytab
kinit jdoe
curl --negotiate -u : -I https://sso.example.org/realms/example/protocol/openid-connect/auth"#),
        ],
    },
    // ---- Linux: SSH without a password
    Part {
        topic: "ssh",
        slug: "server",
        title: "The server: sshd and its keytab",
        summary: "GSSAPIAuthentication in sshd_config and a host/ principal in /etc/krb5.keytab.",
        about: r#"sshd accepts a Kerberos ticket when GSSAPI is on and it has the key of host/<its own name> in /etc/krb5.keytab. A machine joined with ipa-client-install, realm join or net ads join already has that keytab. The user logs in as the account whose name matches the principal; ~/.k5login can list other principals allowed in."#,
        steps: &[
            ("1. The keytab", r#"Only needed when the machine was not joined to a domain or FreeIPA:"#,
             r#"sudo kadmin -q "addprinc -randkey host/server.example.org"
sudo kadmin -q "ktadd -k /etc/krb5.keytab host/server.example.org"
sudo klist -k /etc/krb5.keytab"#),
            ("2. sshd", r#"In /etc/ssh/sshd_config (NixOS: services.openssh.extraConfig), then restart sshd."#,
             r#"GSSAPIAuthentication yes
GSSAPICleanupCredentials yes

sudo systemctl restart sshd     # Debian and Ubuntu: ssh"#),
        ],
    },
    Part {
        topic: "ssh",
        slug: "client",
        title: "The client: ssh_config",
        summary: "GSSAPIAuthentication on the client too, for the hosts in the realm.",
        about: r#"The ssh client offers the ticket only when told to. Limit it to the realm's hosts so it does not try GSSAPI everywhere, which slows down logins to other machines. GSSAPIDelegateCredentials forwards the ticket to the server, so ssh from there onwards also needs no password - turn it on only for servers you trust."#,
        steps: &[
            ("1. Turn it on", r#"In ~/.ssh/config or /etc/ssh/ssh_config:"#,
             r#"Host *.example.org
    GSSAPIAuthentication yes
    GSSAPIDelegateCredentials no"#),
            ("2. Log in", r#"With a ticket from the desktop login (or kinit), no password is asked."#,
             r#"klist
ssh server.example.org"#),
        ],
    },
    Part {
        topic: "ssh",
        slug: "check",
        title: "Checking it and the usual faults",
        summary: "ssh -v says which method logged you in; most failures are names, clocks or a missing key.",
        about: r#"When GSSAPI fails, ssh quietly falls back to a password, so the failure looks like nothing happened. ssh -v shows each method tried and why it was refused; klist afterwards shows whether a host/ ticket was fetched at all."#,
        steps: &[
            ("1. See which method was used", r#"The last lines name the method that worked."#,
             r#"ssh -v server.example.org 2>&1 | grep -i -E 'gssapi|Authenticated'
# Authenticated to server.example.org using "gssapi-with-mic".
klist      # host/server.example.org@EXAMPLE.ORG should be listed"#),
            ("2. The usual faults", r#"Wrong name: the client asks for host/<the name it resolved>, which must be in the server's keytab - use the full name, and check reverse DNS. Clock skew over five minutes: tickets are refused. No ticket at all: kinit, or the login was not a Kerberos login. Wrong user: the principal jdoe@EXAMPLE.ORG maps to the account jdoe unless ~/.k5login says otherwise."#,
             r#"getent hosts server.example.org
timedatectl
sudo journalctl -u sshd -e      # on the server"#),
        ],
    },
    // ---- Linux: putting applications behind SSO
    Part {
        topic: "apps-behind-sso",
        slug: "mod-auth-openidc",
        title: "Apache with mod_auth_openidc",
        summary: "Apache logs the user in at the identity provider over OIDC and hands the application the name in REMOTE_USER.",
        about: r#"For an application with no SSO of its own that runs behind Apache. The module does the whole OIDC flow; the application only reads REMOTE_USER (or the OIDC_CLAIM_ headers for mail, groups). The identity provider needs a confidential client for it, with redirect URI https://app.example.org/redirect_uri."#,
        steps: &[
            ("1. Install", r#""#,
             r#"sudo apt install libapache2-mod-auth-openidc   # Debian, Ubuntu
sudo dnf install mod_auth_openidc                # Fedora, RHEL"#),
            ("2. Configure", r#"In the site's configuration. OIDCCryptoPassphrase encrypts the session cookie: any long random string."#,
             r#"OIDCProviderMetadataURL https://sso.example.org/realms/example/.well-known/openid-configuration
OIDCClientID wiki
OIDCClientSecret <from the identity provider>
OIDCRedirectURI https://wiki.example.org/redirect_uri
OIDCCryptoPassphrase <random>
OIDCRemoteUserClaim preferred_username

<Location />
    AuthType openid-connect
    Require valid-user
</Location>"#),
            ("3. Limit it to a group", r#"With a groups claim in the token:"#,
             r#"Require claim groups:wiki-users"#),
        ],
    },
    Part {
        topic: "apps-behind-sso",
        slug: "mod-auth-gssapi",
        title: "Apache with mod_auth_gssapi",
        summary: "Kerberos straight to Apache: a domain or realm user opens the site and is logged in, with no identity provider in between.",
        about: r#"For intranet sites where every user has a Kerberos ticket. Apache decrypts the ticket with its own keytab (HTTP/<site name>) and sets REMOTE_USER to the principal. No login page, no tokens; users without a ticket get a 401 unless Basic authentication is allowed as a fallback."#,
        steps: &[
            ("1. Install and the keytab", r#"The keytab as on the identity provider's keytab page, for HTTP/intranet.example.org, readable by Apache's user."#,
             r#"sudo apt install libapache2-mod-auth-gssapi   # Debian, Ubuntu
sudo dnf install mod_auth_gssapi                # Fedora, RHEL"#),
            ("2. Configure", r#""#,
             r#"<Location />
    AuthType GSSAPI
    AuthName "Kerberos login"
    GssapiCredStore keytab:/etc/httpd/http.keytab
    GssapiLocalName On
    Require valid-user
</Location>"#),
        ],
    },
    Part {
        topic: "apps-behind-sso",
        slug: "oauth2-proxy",
        title: "oauth2-proxy in front of nginx",
        summary: "A small proxy that does the OIDC login; nginx asks it about every request with auth_request.",
        about: r#"oauth2-proxy works with any web server and any OIDC provider. nginx sends each request's cookie to it; it answers 202 for a logged-in user, with the name in a header, or 401, and nginx then sends the browser to the login. NixOS has services.oauth2-proxy."#,
        steps: &[
            ("1. Run it", r#"The cookie secret is 32 random bytes, base64: openssl rand -base64 32."#,
             r#"oauth2-proxy --provider=keycloak-oidc \
  --oidc-issuer-url=https://sso.example.org/realms/example \
  --client-id=grafana --client-secret=... --cookie-secret=... \
  --email-domain='*' --set-xauthrequest \
  --http-address=127.0.0.1:4180 --upstream=static://202"#),
            ("2. nginx", r#""#,
             r#"location /oauth2/ { proxy_pass http://127.0.0.1:4180; }
location = /oauth2/auth {
    proxy_pass http://127.0.0.1:4180;
    proxy_pass_request_body off;
}
location / {
    auth_request /oauth2/auth;
    error_page 401 = /oauth2/sign_in;
    auth_request_set $user $upstream_http_x_auth_request_user;
    proxy_set_header X-User $user;
    proxy_pass http://127.0.0.1:3000;
}"#),
        ],
    },
    // ---- Linux: desktop login through an identity provider
    Part {
        topic: "desktop-login",
        slug: "authd",
        title: "Ubuntu's authd",
        summary: "Log in to Ubuntu with an Entra ID or Google account, through a broker, with the provider's MFA.",
        about: r#"authd replaces SSSD's place in PAM and NSS for cloud accounts: at the login screen the user signs in through a broker for Entra ID or Google, by device code or password with MFA, and authd creates the local account at first login. It is for machines whose accounts live in a cloud identity provider, not in OpenLDAP."#,
        steps: &[
            ("1. Install", r#"On Ubuntu 24.04 and later; authd from Ubuntu (on 24.04 from the ubuntu-enterprise/authd PPA), the broker as a snap."#,
             r#"sudo apt install authd
sudo snap install authd-msentraid      # or authd-google"#),
            ("2. Configure the broker", r#"Register an application in Entra ID (or Google), then fill in its issuer and client id in the broker's file and enable the broker for authd."#,
             r#"sudo nano /var/snap/authd-msentraid/current/broker.conf
# issuer = https://login.microsoftonline.com/<tenant id>/v2.0
# client_id = <application id>
sudo mkdir -p /etc/authd/brokers.d
sudo cp /snap/authd-msentraid/current/conf/authd/msentraid.conf /etc/authd/brokers.d/
sudo snap restart authd-msentraid
sudo systemctl restart authd"#),
        ],
    },
    Part {
        topic: "desktop-login",
        slug: "freeipa-idp",
        title: "FreeIPA with an external identity provider",
        summary: "FreeIPA users who log in through Keycloak or Entra ID: SSSD shows a code, the user approves it in a browser.",
        about: r#"FreeIPA 4.10 and later can hand the password check for some users to an external OIDC provider. At a Linux login SSSD shows a link and a code (the device authorization grant); the user approves it in any browser, with that provider's MFA, and gets a Kerberos ticket as usual. The account itself still lives in FreeIPA's 389 DS."#,
        steps: &[
            ("1. Register the provider", r#"A client in Keycloak with the device authorization grant on, then in FreeIPA:"#,
             r#"ipa idp-add keycloak --provider keycloak \
  --org example --base-url sso.example.org \
  --client-id ipa-device"#),
            ("2. Point users at it", r#""#,
             r#"ipa user-mod jdoe --user-auth-type=idp --idp=keycloak --idp-user-id=jdoe"#),
        ],
    },
    Part {
        topic: "desktop-login",
        slug: "keep-sssd",
        title: "Keeping SSSD for the desktop",
        summary: "The usual split: SSSD and Kerberos for the desktop login, the identity provider for the web - one ticket bridges them.",
        about: r#"Desktop logins through an identity provider are new and tied to one vendor each. With OpenLDAP and a KDC, SSSD logs the user in and leaves a Kerberos ticket; the identity provider accepts that ticket from the browser. The user types one password, at the desktop, and the web follows."#,
        steps: &[
            ("1. Set up the desktop", r#"SSSD with auth_provider = krb5, as on the Desktop SSO with Kerberos page."#, ""),
            ("2. Let the identity provider take the ticket", r#"Its keytab for HTTP/sso.example.org and Kerberos integration on its LDAP provider, and the browsers' trusted hosts."#, ""),
            ("3. Check the whole chain", r#"Log in at the desktop, open an application behind the identity provider: no form should appear."#,
             r#"klist     # krbtgt after login, HTTP/sso.example.org after the visit"#),
        ],
    },
    // ---- Windows: desktop SSO comes with the domain
    Part {
        topic: "domain-desktop",
        slug: "intranet-zone",
        title: "Edge and Chrome: the intranet zone",
        summary: "Put the identity provider in the Local intranet zone, or on AuthServerAllowlist, by group policy for every machine.",
        about: r#"Edge and Chrome on Windows send the login's Kerberos ticket to sites in the Local intranet zone. The zone is set per user in Internet Options, or for everyone by group policy. Their own policy AuthServerAllowlist does the same without zones."#,
        steps: &[
            ("1. By group policy: the zone", r#"Computer Configuration > Administrative Templates > Windows Components > Internet Explorer > Internet Control Panel > Security Page > Site to Zone Assignment List: https://sso.example.org with value 1 (Local intranet)."#, ""),
            ("2. Or the browsers' own policy", r#"Edge: Administrative Templates > Microsoft Edge > HTTP authentication > Configure list of allowed authentication servers. Chrome: Google > Google Chrome > HTTP authentication. As registry values:"#,
             r#"reg add HKLM\SOFTWARE\Policies\Microsoft\Edge /v AuthServerAllowlist /t REG_SZ /d sso.example.org
reg add HKLM\SOFTWARE\Policies\Google\Chrome /v AuthServerAllowlist /t REG_SZ /d sso.example.org"#),
            ("3. Check", r#"edge://policy or chrome://policy lists it; after visiting the site klist shows a ticket for it."#,
             r#"gpupdate /force
klist | findstr HTTP/sso.example.org"#),
        ],
    },
    Part {
        topic: "domain-desktop",
        slug: "firefox",
        title: "Firefox by group policy",
        summary: "Firefox ignores the zones: its Authentication policy, by ADMX template or policies.json.",
        about: r#"Firefox has its own list of hosts that may get the ticket. Mozilla publishes ADMX templates for group policy; without them, a policies.json next to firefox.exe does the same on one machine."#,
        steps: &[
            ("1. By group policy", r#"Install Mozilla's ADMX templates, then Computer Configuration > Administrative Templates > Mozilla > Firefox > Authentication > SPNEGO: sso.example.org."#, ""),
            ("2. Or policies.json", r#"C:\Program Files\Mozilla Firefox\distribution\policies.json:"#,
             r#"{
  "policies": {
    "Authentication": { "SPNEGO": ["sso.example.org"] }
  }
}"#),
        ],
    },
    Part {
        topic: "domain-desktop",
        slug: "keycloak-tickets",
        title: "Keycloak accepting domain tickets",
        summary: "A service account with the SPN HTTP/sso.example.org, a keytab from ktpass, and Kerberos on Keycloak's AD provider.",
        about: r#"Keycloak on Linux can read Windows' tickets like a domain member would: AD gives the service principal to an ordinary user account, and ktpass writes that account's key into a keytab for Keycloak. Users from AD then reach Keycloak's applications without a form."#,
        steps: &[
            ("1. The account and its SPN", r#"On a domain controller, as a domain admin. A user account with a long password that does not expire; setspn -S refuses a duplicate SPN."#,
             r#"New-ADUser svc-keycloak -AccountPassword (Read-Host -AsSecureString) `
  -Enabled $true -PasswordNeverExpires $true
setspn -S HTTP/sso.example.org EXAMPLE\svc-keycloak"#),
            ("2. The keytab", r#"Copy the file to the Keycloak host, readable by Keycloak only."#,
             r#"ktpass -out keycloak.keytab -princ HTTP/sso.example.org@EXAMPLE.ORG `
  -mapuser EXAMPLE\svc-keycloak -crypto AES256-SHA1 `
  -ptype KRB5_NT_PRINCIPAL -pass *"#),
            ("3. Keycloak", r#"User federation > Add LDAP providers: Vendor Active Directory, ldaps://dc1.example.org, bind as a read-only account. Kerberos integration: Allow Kerberos authentication, realm EXAMPLE.ORG, principal HTTP/sso.example.org@EXAMPLE.ORG, the keytab. The Keycloak host needs /etc/krb5.conf naming the realm and its domain controllers."#,
             r#"[libdefaults]
  default_realm = EXAMPLE.ORG
[realms]
  EXAMPLE.ORG = { kdc = dc1.example.org }"#),
        ],
    },
    // ---- Windows: Microsoft's own identity providers
    Part {
        topic: "microsoft-idps",
        slug: "adfs",
        title: "AD FS",
        summary: "A Windows Server role that signs domain users in to SAML and OIDC applications, with claim rules from AD attributes.",
        about: r#"AD FS runs on domain-joined Windows Servers - usually two, plus a Web Application Proxy for access from outside. Each application is a relying party trust (SAML, WS-Federation) or an application group (OIDC); claim rules say which AD attributes go into its token."#,
        steps: &[
            ("1. Install the farm", r#"With a TLS certificate for adfs.example.org in the machine store and a group managed service account."#,
             r#"Install-WindowsFeature ADFS-Federation -IncludeManagementTools
Install-AdfsFarm -FederationServiceName adfs.example.org `
  -CertificateThumbprint <thumbprint> `
  -GroupServiceAccountIdentifier 'EXAMPLE\gmsa-adfs$'"#),
            ("2. Add an application", r#"A SAML application that publishes its metadata:"#,
             r#"Add-AdfsRelyingPartyTrust -Name 'Wiki' -MetadataUrl https://wiki.example.org/saml/metadata"#),
            ("3. Say what it gets", r#"A claim rule that sends the UPN and the groups:"#,
             r#"c:[Type == "http://schemas.microsoft.com/ws/2008/06/identity/claims/windowsaccountname", Issuer == "AD AUTHORITY"]
 => issue(store = "Active Directory",
    types = ("http://schemas.xmlsoap.org/ws/2005/05/identity/claims/upn",
             "http://schemas.xmlsoap.org/claims/Group"),
    query = ";userPrincipalName,tokenGroups;{0}", param = c.Value);"#),
        ],
    },
    Part {
        topic: "microsoft-idps",
        slug: "entra-connect",
        title: "Entra ID with Entra Connect",
        summary: "Copy the AD users to Entra ID and choose how their passwords are checked: hash sync, pass-through or AD FS.",
        about: r#"Entra Connect Sync, installed on a domain-joined server, copies users and groups from AD to Entra ID every 30 minutes. The sign-in method decides who checks passwords: Entra ID with a synced hash, an agent asking AD (pass-through), or AD FS. Seamless SSO lets domain-joined machines sign in to Entra ID with their Kerberos ticket."#,
        steps: &[
            ("1. Install and choose", r#"Download Entra Connect from the Entra admin center and run it with an AD enterprise admin and an Entra global admin. Password hash synchronization is the simplest sign-in method; tick Enable single sign-on for Seamless SSO."#, ""),
            ("2. Check the sync", r#"On the Entra Connect server:"#,
             r#"Get-ADSyncScheduler
Start-ADSyncSyncCycle -PolicyType Delta"#),
        ],
    },
    Part {
        topic: "microsoft-idps",
        slug: "prt",
        title: "The Primary Refresh Token",
        summary: "What an Entra-joined machine gets at login, and how Edge and Chrome use it for SSO.",
        about: r#"On an Entra-joined or hybrid-joined machine, the Windows login also signs in to Entra ID and keeps a Primary Refresh Token, bound to the device's TPM. Edge uses it without any setting; Chrome does with the Microsoft Single Sign On extension, or the CloudAPAuthEnabled policy."#,
        steps: &[
            ("1. Check the machine has one", r#""#,
             r#"dsregcmd /status | findstr /i "AzureAdJoined DomainJoined AzureAdPrt"
#   AzureAdJoined : YES     AzureAdPrt : YES"#),
            ("2. Chrome", r#"By policy, without the extension:"#,
             r#"reg add HKLM\SOFTWARE\Policies\Google\Chrome /v CloudAPAuthEnabled /t REG_DWORD /d 1"#),
        ],
    },
    // ---- Windows: applications on Windows servers
    Part {
        topic: "iis",
        slug: "windows-auth",
        title: "Windows Authentication in IIS",
        summary: "Turn on Windows Authentication, turn off Anonymous: domain users are logged in by their ticket.",
        about: r#"IIS answers WWW-Authenticate: Negotiate, the browser sends the ticket, and the application sees the user as DOMAIN\name. By default the ticket is for the computer account's HTTP SPN; a site on another name, or an application pool running as a domain account, needs its own SPN."#,
        steps: &[
            ("1. Install and turn on", r#""#,
             r#"Install-WindowsFeature Web-Windows-Auth
Set-WebConfigurationProperty -PSPath IIS:\ -Location 'Default Web Site' `
  -Filter system.webServer/security/authentication/windowsAuthentication -Name enabled -Value true
Set-WebConfigurationProperty -PSPath IIS:\ -Location 'Default Web Site' `
  -Filter system.webServer/security/authentication/anonymousAuthentication -Name enabled -Value false"#),
            ("2. The SPN, when needed", r#"For a host name other than the server's own, registered on the account the pool runs as:"#,
             r#"setspn -S HTTP/intranet.example.org EXAMPLE\svc-intranet"#),
        ],
    },
    Part {
        topic: "iis",
        slug: "oidc-apps",
        title: "ASP.NET applications with OIDC",
        summary: "An application that talks to the identity provider itself: ASP.NET Core's OpenID Connect handler.",
        about: r#"When the users are not all in the domain, or the identity provider is Keycloak or Entra ID, the application does OIDC itself. ASP.NET Core has the handler built in; Microsoft.Identity.Web wraps it for Entra ID."#,
        steps: &[
            ("1. The handler", r#"In Program.cs; the client is registered at the identity provider with redirect URI https://app.example.org/signin-oidc."#,
             r#"builder.Services.AddAuthentication(o => {
    o.DefaultScheme = CookieAuthenticationDefaults.AuthenticationScheme;
    o.DefaultChallengeScheme = OpenIdConnectDefaults.AuthenticationScheme;
}).AddCookie().AddOpenIdConnect(o => {
    o.Authority = "https://sso.example.org/realms/example";
    o.ClientId = "app";
    o.ClientSecret = builder.Configuration["Oidc:Secret"];
    o.ResponseType = "code";
});"#),
        ],
    },
    Part {
        topic: "iis",
        slug: "check",
        title: "Checking it",
        summary: "Kerberos or NTLM? klist on the client and the IIS log show which, and a missing SPN is the usual cause.",
        about: r#"When the SPN is wrong, Windows Authentication still works but falls back to NTLM: slower, no delegation, and not single sign-on across machines. klist on the client shows whether a Kerberos ticket for the site was fetched."#,
        steps: &[
            ("1. On the client", r#""#,
             r#"klist purge
# open the site, then
klist | findstr HTTP/"#),
            ("2. The SPN", r#"-Q finds who holds it; -X lists duplicates, which break Kerberos."#,
             r#"setspn -Q HTTP/intranet.example.org
setspn -X"#),
        ],
    },
    // ---- Windows: without a domain
    Part {
        topic: "no-domain",
        slug: "pgina",
        title: "A credential provider: pGina",
        summary: "The Windows login box checks the password with an LDAP bind and maps the user onto a local account.",
        about: r#"pGina replaces the login box with its own credential provider; its LDAP plugin searches for the user and binds as them. The Windows account is a local one, created at the first login. pGina is little maintained; test it on each Windows release."#,
        steps: &[
            ("1. Install and the LDAP plugin", r#"Install pGina, open its configuration, enable the LDAP plugin for Authentication and Gateway: LDAP host ldap.example.org, port 636 with SSL, search DN and password of a read-only account, search filter (uid=%u)."#, ""),
            ("2. Groups", r#"The Gateway stage can put the local account into local groups by LDAP group membership, such as Administrators for members of cn=admins."#, ""),
        ],
    },
    Part {
        topic: "no-domain",
        slug: "web-sso",
        title: "Web SSO with one form",
        summary: "No ticket from the login, so the user signs in once in the identity provider's form, and every application follows.",
        about: r#"Without a domain the browser has nothing to show the identity provider, but SSO still works: the first application sends the browser to the identity provider's form, and its session cookie covers the rest. Remember me keeps that session across browser restarts."#,
        steps: &[
            ("1. Keycloak's session", r#"Realm settings > Sessions: SSO Session Idle and Max decide how long one login lasts; Realm settings > Login: Remember me lets users keep it."#, ""),
            ("2. Add a second factor", r#"Authentication > Required actions: Configure OTP on, then Default action - every user sets up an authenticator app at the next login."#, ""),
        ],
    },
    Part {
        topic: "no-domain",
        slug: "samba-ad",
        title: "When to join a domain instead",
        summary: "Samba AD gives Windows a real domain - tickets, group policy, SSO - with no Windows Server licence.",
        about: r#"If Windows desktops must log in with directory accounts and get SSO, a domain is the supported way. Samba 4 is an Active Directory domain controller on Linux: Windows joins it like AD, and Keycloak reads it like AD."#,
        steps: &[
            ("1. Provision the domain", r#"On a fresh Linux server with a fixed address:"#,
             r#"sudo samba-tool domain provision --use-rfc2307 \
  --realm=EXAMPLE.ORG --domain=EXAMPLE \
  --server-role=dc --dns-backend=SAMBA_INTERNAL"#),
            ("2. Join Windows", r#"With the Samba server as the machine's DNS server:"#,
             r#"Add-Computer -DomainName example.org -Restart"#),
        ],
    },
    // ---- Both: what the directory is asked
    Part {
        topic: "what-the-directory-is-asked",
        slug: "search",
        title: "The search",
        summary: "As the service account: find the entry whose login name is what the user typed, with its attributes.",
        about: r#"Every login starts with a search: the system binds as its own read-only account and looks for the user's entry. It needs the DN (to bind with next) and the attributes it will use - name, mail, groups, a stable id."#,
        steps: &[
            ("OpenLDAP or 389 DS", r#""#,
             r#"ldapsearch -H ldaps://ldap.example.org -D cn=sso,ou=services,dc=example,dc=org -W \
  -b ou=people,dc=example,dc=org '(uid=jdoe)' dn cn mail entryUUID memberOf"#),
            ("Active Directory", r#"The login name is sAMAccountName, the stable id objectGUID."#,
             r#"Get-ADUser -LDAPFilter '(sAMAccountName=jdoe)' -Properties mail,objectGUID,memberOf"#),
        ],
    },
    Part {
        topic: "what-the-directory-is-asked",
        slug: "bind",
        title: "The bind",
        summary: "Then as the user: a bind with the DN found and the password typed. Success means the password is right.",
        about: r#"The directory never hands out the password: the system checks it by binding as the user. A successful bind means the password matched; result 49, invalidCredentials, means it did not - or that the account is locked, which ppolicy reports the same way to a client."#,
        steps: &[
            ("Try it by hand", r#""#,
             r#"ldapwhoami -H ldaps://ldap.example.org -x -D uid=jdoe,ou=people,dc=example,dc=org -W
# dn:uid=jdoe,ou=people,dc=example,dc=org    - right password
# ldap_bind: Invalid credentials (49)         - wrong"#),
        ],
    },
    Part {
        topic: "what-the-directory-is-asked",
        slug: "groups",
        title: "The groups",
        summary: "What the user may do comes from groups: memberOf on the user, or a search of the groups for the user's DN.",
        about: r#"Two ways to find a user's groups: read memberOf on the user (OpenLDAP with the memberof overlay, 389 DS, AD), or search the groups whose member attribute holds the user's DN. The identity provider turns them into roles or a groups claim."#,
        steps: &[
            ("memberOf", r#""#,
             r#"ldapsearch -H ldaps://ldap.example.org -D cn=sso,ou=services,dc=example,dc=org -W \
  -b ou=people,dc=example,dc=org '(uid=jdoe)' memberOf"#),
            ("Search the groups", r#""#,
             r#"ldapsearch -H ldaps://ldap.example.org -D cn=sso,ou=services,dc=example,dc=org -W \
  -b ou=groups,dc=example,dc=org '(member=uid=jdoe,ou=people,dc=example,dc=org)' cn"#),
        ],
    },
    // ---- Both: same password is not SSO
    Part {
        topic: "same-password",
        slug: "app-binds",
        title: "An application that binds itself",
        summary: "What an application needs to log users in against LDAP on its own: its settings, with Grafana as the example.",
        about: r#"Each application that binds itself has its own LDAP settings: the server, a service account, the users' base and filter, the group mapping. That is one more service account, one more place that sees passwords, and one more login form."#,
        steps: &[
            ("Grafana's ldap.toml", r#""#,
             r#"[[servers]]
host = "ldap.example.org"
port = 636
use_ssl = true
bind_dn = "cn=grafana,ou=services,dc=example,dc=org"
bind_password = "$__file{/run/secrets/grafana-ldap}"
search_filter = "(uid=%s)"
search_base_dns = ["ou=people,dc=example,dc=org"]

[[servers.group_mappings]]
group_dn = "cn=grafana-admins,ou=groups,dc=example,dc=org"
org_role = "Admin""#),
        ],
    },
    Part {
        topic: "same-password",
        slug: "moving",
        title: "Moving an application to SSO",
        summary: "Register it at the identity provider, switch it to OIDC, keep the same login name so existing accounts carry over.",
        about: r#"The move is mostly configuration. The one trap: the application matches the user from the token with the accounts it already has. Map the same attribute it used before - uid as preferred_username - or every user gets a new, empty account."#,
        steps: &[
            ("1. At the identity provider", r#"Keycloak: Clients > Create client: OpenID Connect, client id grafana, Client authentication on, valid redirect URI https://grafana.example.org/login/generic_oauth."#, ""),
            ("2. In the application", r#"Grafana's grafana.ini:"#,
             r#"[auth.generic_oauth]
enabled = true
client_id = grafana
client_secret = $__file{/run/secrets/grafana-oidc}
auth_url = https://sso.example.org/realms/example/protocol/openid-connect/auth
token_url = https://sso.example.org/realms/example/protocol/openid-connect/token
api_url = https://sso.example.org/realms/example/protocol/openid-connect/userinfo
scopes = openid profile email
login_attribute_path = preferred_username"#),
            ("3. Afterwards", r#"Turn the application's LDAP login off and remove its service account from the directory."#, ""),
        ],
    },
    Part {
        topic: "same-password",
        slug: "mfa",
        title: "One place for a second factor",
        summary: "With SSO the second factor is set up once, at the identity provider, for every application behind it.",
        about: r#"Applications that bind to LDAP each need their own MFA, if they support it at all. An identity provider asks for it once per session, whatever the application."#,
        steps: &[
            ("Keycloak", r#"Authentication > Required actions: Configure OTP - On and Default action. Every user registers an authenticator app at the next login; the browser flow then asks for the code."#, ""),
            ("Entra ID", r#"Conditional Access policy requiring multifactor authentication, or security defaults."#, ""),
        ],
    },
    // ---- Both: how an SSO login goes
    Part {
        topic: "how-a-login-goes",
        slug: "redirect",
        title: "The redirect and the code",
        summary: "The application sends the browser to the identity provider with its client id and where to come back; it returns with a one-time code.",
        about: r#"The authorization code flow keeps tokens out of the browser: the browser carries only a short-lived code, which the application exchanges server to server. state ties the answer to the request; PKCE (code_challenge) proves that whoever exchanges the code started the login."#,
        steps: &[
            ("The request", r#""#,
             r#"https://sso.example.org/realms/example/protocol/openid-connect/auth
  ?response_type=code&client_id=wiki&scope=openid
  &redirect_uri=https://wiki.example.org/callback
  &state=8f2c...&code_challenge=Xq1...&code_challenge_method=S256"#),
            ("The answer", r#""#,
             r#"https://wiki.example.org/callback?code=4a7b...&state=8f2c..."#),
        ],
    },
    Part {
        topic: "how-a-login-goes",
        slug: "tokens",
        title: "The tokens",
        summary: "ID token: who the user is. Access token: for calling APIs. Refresh token: for new ones without a login.",
        about: r#"The ID token is a signed JWT for the application: iss (who issued it), sub (the stable user id), aud (for which client), exp (until when), plus name, mail and groups. The application checks its signature with the keys published at the provider's jwks_uri."#,
        steps: &[
            ("Read an ID token", r#"Its middle part is base64url JSON:"#,
             r#"echo "$ID_TOKEN" | jq -R 'split(".")[1] | gsub("-";"+") | gsub("_";"/") | @base64d | fromjson'"#),
        ],
    },
    Part {
        topic: "how-a-login-goes",
        slug: "session",
        title: "The identity provider's session",
        summary: "The cookie that makes the second application need no form, and how long it lasts.",
        about: r#"After the first login the identity provider sets its own session cookie in the browser. The next application's redirect finds it, and the provider answers with a new code straight away. Its lifetime, not the application's, decides when users type a password again."#,
        steps: &[
            ("Keycloak", r#"Realm settings > Sessions: SSO Session Idle (default 30 minutes) and SSO Session Max (10 hours). Users > jdoe > Sessions lists and ends a user's sessions."#, ""),
        ],
    },
    // ---- Both: the protocols
    Part {
        topic: "protocols",
        slug: "oidc",
        title: "OpenID Connect",
        summary: "JSON and redirects: a discovery document, a client id and secret, the code flow.",
        about: r#"An application needs three things to use OIDC: the issuer URL (everything else is in its discovery document), a client id, and for server-side applications a client secret. Public clients - single-page and mobile apps - have no secret and use PKCE."#,
        steps: &[
            ("The discovery document", r#""#,
             r#"curl -s https://sso.example.org/realms/example/.well-known/openid-configuration \
  | jq '.issuer, .authorization_endpoint, .token_endpoint, .jwks_uri'"#),
        ],
    },
    Part {
        topic: "protocols",
        slug: "saml",
        title: "SAML 2.0",
        summary: "XML and signatures: the two sides exchange metadata, the identity provider posts a signed assertion.",
        about: r#"Each side has an entity ID and publishes metadata - its endpoints and signing certificate. The identity provider posts a signed assertion to the application's Assertion Consumer Service URL; NameID and attributes inside it name the user."#,
        steps: &[
            ("Keycloak's metadata", r#"Give this URL to the application; take the application's metadata (or its entity ID and ACS URL) for the client."#,
             r#"https://sso.example.org/realms/example/protocol/saml/descriptor"#),
        ],
    },
    Part {
        topic: "protocols",
        slug: "kerberos",
        title: "Kerberos (SPNEGO)",
        summary: "No form at all: the server answers Negotiate, the browser sends the ticket from the desktop login.",
        about: r#"SPNEGO wraps a Kerberos ticket in an HTTP header. The server answers 401 with WWW-Authenticate: Negotiate; a browser that trusts the host fetches a ticket for HTTP/<host> and resends the request with Authorization: Negotiate <ticket>."#,
        steps: &[
            ("See the exchange", r#""#,
             r#"kinit jdoe        # Windows: already done at login
curl -v --negotiate -u : https://intranet.example.org/ 2>&1 | grep -i negotiate"#),
        ],
    },
    Part {
        topic: "protocols",
        slug: "cas",
        title: "CAS",
        summary: "A ticket in the redirect, checked by the application with a call to the CAS server.",
        about: r#"The CAS server redirects back with a service ticket; the application validates it at /serviceValidate (or /p3/serviceValidate for attributes) and gets the user name back. Apereo CAS also speaks SAML and OIDC."#,
        steps: &[
            ("Validate a ticket", r#""#,
             r#"curl 'https://cas.example.org/cas/p3/serviceValidate?service=https://app.example.org/&ticket=ST-1-...'"#),
        ],
    },
    // ---- Both: identity providers that read LDAP
    Part {
        topic: "identity-providers",
        slug: "choosing",
        title: "Choosing one",
        summary: "Which identity provider fits which case: the questions that decide it.",
        about: r#"Windows desktops in an AD domain and Microsoft 365: AD FS or Entra ID. Everything else with OpenLDAP or 389 DS: Keycloak for the most protocols and features; Authentik when applications also need an LDAP interface; Authelia for a few self-hosted web apps behind one proxy; Dex in Kubernetes; Shibboleth in research and education federations."#,
        steps: &[
            ("The questions", r#"Which protocols do the applications speak - OIDC, SAML, or only LDAP? Must Windows tickets work (Kerberos)? Who runs it - one admin or a team? Does it need to join a federation such as eduGAIN? One answer that needs AD points to Microsoft's; one that needs LDAP for old applications points to Authentik."#, ""),
        ],
    },
    Part {
        topic: "identity-providers",
        slug: "try-keycloak",
        title: "Trying Keycloak in five minutes",
        summary: "A throwaway Keycloak in a container, a realm, and your LDAP users in it.",
        about: r#"The quickest way to see SSO against your own directory: start-dev, one realm, an LDAP provider, and Keycloak's own account page as the application."#,
        steps: &[
            ("1. Start it", r#""#,
             r#"podman run --rm -p 8080:8080 -e KC_BOOTSTRAP_ADMIN_USERNAME=admin \
  -e KC_BOOTSTRAP_ADMIN_PASSWORD=admin quay.io/keycloak/keycloak:26.0 start-dev"#),
            ("2. A realm and LDAP", r#"http://localhost:8080/admin: Create realm example. User federation > Add LDAP providers: your server, bind DN and password, Users DN. Synchronize all users."#, ""),
            ("3. Log in as a directory user", r#"http://localhost:8080/realms/example/account - sign in as jdoe with the LDAP password."#, ""),
        ],
    },
    // ---- Both: connecting the identity provider to LDAP
    Part {
        topic: "connecting",
        slug: "keycloak-ldap",
        title: "Keycloak's LDAP provider, field by field",
        summary: "What to fill in for OpenLDAP or 389 DS, and what changes for Active Directory.",
        about: r#"User federation > Add LDAP providers. The form is the same for every server; the vendor choice only fills in defaults. The fields below are the ones that matter."#,
        steps: &[
            ("OpenLDAP or 389 DS", r#""#,
             r#"Vendor                 Other
Connection URL         ldaps://ldap.example.org
Bind DN                cn=keycloak,ou=services,dc=example,dc=org
Edit mode              READ_ONLY
Users DN               ou=people,dc=example,dc=org
Username LDAP attr     uid
RDN LDAP attribute     uid
UUID LDAP attribute    entryUUID
User object classes    inetOrgPerson
Search scope           One level"#),
            ("Active Directory", r#""#,
             r#"Vendor                 Active Directory
Connection URL         ldaps://dc1.example.org
Username LDAP attr     sAMAccountName
RDN LDAP attribute     cn
UUID LDAP attribute    objectGUID
User object classes    person, organizationalPerson, user"#),
            ("Two servers", r#"Several URLs separated by spaces are tried in turn: ldaps://ldap1.example.org ldaps://ldap2.example.org."#, ""),
        ],
    },
    Part {
        topic: "connecting",
        slug: "service-account",
        title: "The service account and its access",
        summary: "An entry for the identity provider, and access rules that let it read users and groups but never passwords.",
        about: r#"The identity provider binds as its own entry. Give it read access to what it searches and nothing else; the userPassword rule stays first, so no one can read hashes."#,
        steps: &[
            ("1. The entry", r#"Hash the password with slappasswd first."#,
             r#"dn: cn=keycloak,ou=services,dc=example,dc=org
objectClass: applicationProcess
objectClass: simpleSecurityObject
cn: keycloak
userPassword: {SSHA}..."#),
            ("2. Its access", r#"On the database entry in cn=config; order matters, the first matching rule wins."#,
             r#"olcAccess: {0}to attrs=userPassword
  by self write by anonymous auth by * none
olcAccess: {1}to dn.subtree="dc=example,dc=org"
  by dn.exact="cn=keycloak,ou=services,dc=example,dc=org" read
  by users read by * none"#),
            ("3. Check", r#""#,
             r#"ldapsearch -H ldaps://ldap.example.org -D cn=keycloak,ou=services,dc=example,dc=org -W \
  -b ou=people,dc=example,dc=org '(uid=jdoe)' userPassword
# no userPassword in the answer: right"#),
        ],
    },
    Part {
        topic: "connecting",
        slug: "groups",
        title: "Groups into roles and claims",
        summary: "A group mapper reads the LDAP groups; a client scope puts them in the token.",
        about: r#"Keycloak reads groups with a mapper on the LDAP provider, then a token mapper decides whether applications see them. Applications usually want a flat groups claim with plain names."#,
        steps: &[
            ("1. The group mapper", r#"User federation > your provider > Mappers > Add mapper, type group-ldap-mapper:"#,
             r#"LDAP Groups DN              ou=groups,dc=example,dc=org
Group object classes        groupOfNames
Membership LDAP attribute   member
Membership attribute type   DN
Mode                        READ_ONLY"#),
            ("2. Into the token", r#"Client scopes > Create: groups. Mappers > By configuration > Group Membership: token claim name groups, Full group path off. Add the scope to the client."#, ""),
        ],
    },
    // ---- Both: applications that only speak LDAP
    Part {
        topic: "ldap-only-apps",
        slug: "authentik-outpost",
        title: "Authentik's LDAP outpost",
        summary: "An LDAP server that answers from Authentik's users, with its MFA, for applications that can only bind.",
        about: r#"Authentik's LDAP provider runs as an outpost - a small container - that applications bind to as if it were a directory. Binds are checked by Authentik's own flow, so its rules and a code-based second factor apply; the users can themselves come from OpenLDAP."#,
        steps: &[
            ("1. Provider and application", r#"Applications > Providers > Create > LDAP Provider: a bind flow, base DN dc=ldap,dc=goauthentik,dc=io. Create an application with it, and an outpost of type LDAP."#, ""),
            ("2. Run the outpost", r#"Authentik shows the token to use:"#,
             r#"podman run -d -p 389:3389 -p 636:6636 \
  -e AUTHENTIK_HOST=https://authentik.example.org \
  -e AUTHENTIK_TOKEN=<outpost token> ghcr.io/goauthentik/ldap"#),
            ("3. Bind to it", r#"With code-based MFA on, the user appends the code to the password after a semicolon."#,
             r#"ldapwhoami -H ldap://authentik-ldap.example.org -x \
  -D cn=jdoe,ou=users,dc=ldap,dc=goauthentik,dc=io -W"#),
        ],
    },
    Part {
        topic: "ldap-only-apps",
        slug: "direct",
        title: "Keeping a direct connection safe",
        summary: "When an application binds straight to the directory: its own account, TLS, a filter that limits who gets in.",
        about: r#"An application that only speaks LDAP sees every password typed into it. Limit the damage: its own read-only account, TLS on every connection, and a filter so only the users meant for it can log in."#,
        steps: &[
            ("Limit who logs in", r#"A filter that requires the group, in the application's settings:"#,
             r#"(&(uid=%s)(memberOf=cn=mail-users,ou=groups,dc=example,dc=org))"#),
            ("Require TLS on the server", r#"olcSecurity on cn=config refuses binds without encryption:"#,
             r#"olcSecurity: simple_bind=128"#),
        ],
    },
    Part {
        topic: "ldap-only-apps",
        slug: "radius",
        title: "Network devices: RADIUS instead",
        summary: "Switches, Wi-Fi and VPNs ask a RADIUS server, and FreeRADIUS asks LDAP.",
        about: r#"Network equipment rarely speaks LDAP well, but every device speaks RADIUS. FreeRADIUS sits between them: devices send it the login, it checks the password against LDAP and answers with what the user may do."#,
        steps: &[
            ("FreeRADIUS's ldap module", r#"In mods-available/ldap, then link it into mods-enabled:"#,
             r#"ldap {
    server = 'ldaps://ldap.example.org'
    identity = 'cn=radius,ou=services,dc=example,dc=org'
    password = <secret>
    base_dn = 'ou=people,dc=example,dc=org'
    user { filter = "(uid=%{%{Stripped-User-Name}:-%{User-Name}})" }
}"#),
            ("Test", r#""#,
             r#"radtest jdoe 'password' localhost 0 testing123"#),
        ],
    },
    // ---- Both: things to watch
    Part {
        topic: "things-to-watch",
        slug: "lockout",
        title: "Lockout in two places",
        summary: "ppolicy in the directory and brute-force protection in the identity provider: set both on purpose.",
        about: r#"If the directory locks after five failed binds and the identity provider allows thirty tries, an attacker locks users out through the identity provider. Let the identity provider stop guessing first, with a lower limit, and keep the directory's as the backstop."#,
        steps: &[
            ("OpenLDAP's ppolicy", r#"On the default policy entry:"#,
             r#"pwdLockout: TRUE
pwdMaxFailure: 10
pwdLockoutDuration: 900"#),
            ("Keycloak", r#"Realm settings > Security defenses > Brute force detection: Lockout temporarily, Max login failures 5, wait increment 1 minute."#, ""),
        ],
    },
    Part {
        topic: "things-to-watch",
        slug: "sessions",
        title: "Sessions, tokens and logout",
        summary: "A user turned off in LDAP keeps the tokens already issued: keep them short, and end sessions when someone leaves.",
        about: r#"Tokens are checked by signature, not by asking the directory, so a disabled user's token works until it expires. Short access tokens and a back-channel logout URL on each client make leaving take effect quickly."#,
        steps: &[
            ("Keycloak", r#"Realm settings > Tokens: Access Token Lifespan 5 minutes. When someone leaves: Users > the user > Sessions > Sign out, or Sessions > Sign out all active sessions. On each client, Backchannel logout URL lets Keycloak tell the application."#, ""),
        ],
    },
    Part {
        topic: "things-to-watch",
        slug: "availability",
        title: "Keeping it running",
        summary: "With SSO, the identity provider down means nobody logs in anywhere: two of everything.",
        about: r#"Two identity provider nodes behind a load balancer, sharing one replicated database; two directory servers, both named in the identity provider's LDAP settings. Test the failover before it is needed."#,
        steps: &[
            ("Keycloak cluster", r#"Two nodes with the same KC_DB_URL find each other and share sessions through their built-in cache; the load balancer needs sticky sessions only as an optimisation."#, ""),
            ("Two directories", r#"In the LDAP provider's Connection URL, both servers separated by a space."#,
             r#"ldaps://ldap1.example.org ldaps://ldap2.example.org"#),
        ],
    },
    Part {
        topic: "things-to-watch",
        slug: "clocks",
        title: "Clocks",
        summary: "Kerberos refuses tickets five minutes off; SAML and OIDC check validity times. NTP everywhere.",
        about: r#"Every protocol here carries times: Kerberos tickets, SAML NotBefore and NotOnOrAfter, a JWT's exp. A clock a few minutes off gives failures that look like bad passwords."#,
        steps: &[
            ("Linux", r#""#,
             r#"timedatectl          # System clock synchronized: yes
chronyc tracking     # with chrony"#),
            ("Windows", r#"Domain members follow the domain hierarchy; the PDC emulator follows an outside source."#,
             r#"w32tm /query /status
w32tm /resync"#),
        ],
    },
];
