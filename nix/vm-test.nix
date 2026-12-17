# The NixOS install as the README gives it: services.ldap-app.enable with
# `settings`, in a VM.
#   alice  lingering - her user manager starts at boot, no login
#   bob    logs in on tty1 - started at login, as for a desktop user; his
#          settings file gives him his own port, as the README says for
#          several users signed in at once
#
#   nix build .#checks.x86_64-linux.nixos-module -L
self:
{ pkgs, ... }:
{
  name = "ldap-app-nixos-module";

  nodes.machine = { pkgs, ... }: {
    imports = [ self.nixosModules.default ];
    services.ldap-app.enable = true;
    services.ldap-app.settings = {
      LDAP_APP_BASE_DN = "dc=example,dc=org";
      LDAP_APP_STARTTLS = false;
    };
    virtualisation.memorySize = 1024;

    # A directory for the app to talk to - the machine's own install, never
    # the module's (the app does not install servers).
    services.openldap = {
      enable = true;
      urlList = [ "ldap:///" ];
      settings.children = {
        "cn=schema".includes = [
          "${pkgs.openldap}/etc/schema/core.ldif"
          "${pkgs.openldap}/etc/schema/cosine.ldif"
          "${pkgs.openldap}/etc/schema/inetorgperson.ldif"
        ];
        "olcDatabase={1}mdb".attrs = {
          objectClass = [ "olcDatabaseConfig" "olcMdbConfig" ];
          olcDatabase = "{1}mdb";
          olcDbDirectory = "/var/lib/openldap/db";
          olcSuffix = "dc=example,dc=org";
          olcAccess = [ "{0}to * by * read" ];
        };
      };
      declarativeContents."dc=example,dc=org" = ''
        dn: dc=example,dc=org
        objectClass: domain
        dc: example
      '';
    };

    users.users.alice = {
      isNormalUser = true;
      linger = true;
      # A stand-in for a desktop LDAP client in her own profile: the GUI
      # page must find it, which needs the user manager's PATH.
      packages = [ (pkgs.writeShellScriptBin "jxplorer" "sleep 1") ];
    };
    users.users.bob = {
      isNormalUser = true;
      password = "bob";
    };
  };

  testScript = ''
    import json
    import re

    def get(user, url):
        return machine.succeed(f"su - {user} -c 'curl -sf {url}'")

    # su sets no XDG_RUNTIME_DIR (a real login does), which systemctl --user
    # needs to find the user's manager.
    def user_ctl(user, args):
        return machine.succeed(f"su - {user} -c 'XDG_RUNTIME_DIR=/run/user/$(id -u) systemctl --user {args}'")

    machine.wait_for_unit("multi-user.target")

    with subtest("alice: the unit starts without a login (linger)"):
        machine.wait_for_unit("ldap.service", "alice")
        machine.wait_for_open_port(3300)

    with subtest("the page and the API are served"):
        page = get("alice", "http://127.0.0.1:3300/")
        assert "ldap-frontend" in page, page
        # index.html writes it as /./assets/ldap-frontend-<hash>.js
        m = re.search(r"/[./]*assets/ldap-frontend-[a-z0-9]+\.js", page)
        assert m is not None, page
        js = m.group(0)
        get("alice", f"http://127.0.0.1:3300{js}")

    with subtest("it talks to the directory: status 200, naming context read"):
        machine.wait_for_unit("openldap.service")
        get("alice", "http://127.0.0.1:3300/api/status")
        health = json.loads(get("alice", "http://127.0.0.1:3300/api/health"))
        assert "dc=example,dc=org" in health["naming_contexts"], health

    with subtest("a stopped server is 502 with the reason, never an empty answer"):
        machine.succeed("systemctl stop openldap.service")
        code = machine.succeed("su - alice -c \"curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:3300/api/status\"")
        assert code == "502", code
        machine.succeed("systemctl start openldap.service")
        machine.wait_for_unit("openldap.service")
        get("alice", "http://127.0.0.1:3300/api/status")

    with subtest("first start wrote her settings file, owner-only"):
        machine.succeed("test \"$(stat -c '%a %U' /home/alice/.config/ldap/env)\" = '600 alice'")

    with subtest("the module's settings are in the unit, booleans as 0/1"):
        env = user_ctl("alice", "show -p Environment ldap.service")
        assert "LDAP_APP_BASE_DN=dc=example,dc=org" in env, env
        assert "LDAP_APP_STARTTLS=0" in env, env

    with subtest("it runs the packaged binary"):
        assert "/bin/ldap-backend" in user_ctl("alice", "show -p ExecStart ldap.service")

    with subtest("the unit keeps the user's PATH: the GUI page finds her programs"):
        progs = json.loads(get("alice", "http://127.0.0.1:3300/api/gui"))
        jx = [p for p in progs if p["id"] == "jxplorer"][0]
        assert jx["action"] == "start", jx
        assert "/etc/profiles/per-user/alice/bin/jxplorer" in jx["target"], jx

    with subtest("the Home page's systemd status works from inside the unit"):
        ran = json.loads(machine.succeed("su - alice -c 'curl -sf -X POST -H \"X-Ldap-App: run\" http://127.0.0.1:3300/api/service/run/status'"))
        assert ran["state"] == "done", ran
        assert "ldap.service" in ran["output"], ran

    with subtest("deploy answers why it cannot run in a packaged copy"):
        ran = json.loads(machine.succeed("su - alice -c 'curl -sf -X POST -H \"X-Ldap-App: run\" http://127.0.0.1:3300/api/service/run/deploy'"))
        assert ran["state"] == "failed" and "installed from a package" in ran["output"], ran

    with subtest("her settings file is read: a new port after a restart"):
        machine.succeed("su - alice -c 'echo LDAP_APP_LISTEN=127.0.0.1:3301 >> ~/.config/ldap/env'")
        user_ctl("alice", "restart ldap.service")
        machine.wait_for_open_port(3301)
        get("alice", "http://127.0.0.1:3301/api/status")
        machine.wait_for_closed_port(3300)

    with subtest("bob: started when he logs in, on his own port"):
        machine.succeed(
            "install -d -o bob -g users /home/bob/.config /home/bob/.config/ldap",
            "su - bob -c 'ldap-backend init-config && echo LDAP_APP_LISTEN=127.0.0.1:3302 >> ~/.config/ldap/env'",
        )
        machine.fail("su - bob -c 'curl -sf http://127.0.0.1:3302/'")
        machine.wait_until_tty_matches("1", "login: ")
        machine.send_chars("bob\n")
        machine.wait_until_tty_matches("1", "Password: ")
        machine.send_chars("bob\n")
        # The login starts his user manager; ask it only once it is up.
        uid = machine.succeed("id -u bob").strip()
        machine.wait_for_unit(f"user@{uid}.service")
        machine.wait_for_unit("ldap.service", "bob")
        machine.wait_for_open_port(3302)
        assert "ldap-frontend" in get("bob", "http://127.0.0.1:3302/")
  '';
}
