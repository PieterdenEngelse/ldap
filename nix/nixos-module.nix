# NixOS: `services.ldap-app.enable = true;` installs ldap-backend and a user
# unit that every user's systemd starts at login. Per user, like the
# packages for other distros: each user gets their own settings file
# (~/.config/ldap/env, written from the template on first start).
#
#   inputs.ldap.url = "git+file:///path/to/ldap";   # or a git URL
#   imports = [ inputs.ldap.nixosModules.default ];
#   services.ldap-app.enable = true;
self:
{ config, lib, pkgs, ... }:
let
  common = import ./common.nix self { inherit lib pkgs; };
  cfg = config.services.ldap-app;
in
{
  options.services.ldap-app = common.options;

  config = lib.mkIf cfg.enable {
    assertions = common.assertions cfg.settings;
    environment.systemPackages = [ cfg.package ];

    systemd.user.services.ldap = {
      description = "ldap web app (loopback only)";
      wantedBy = [ "default.target" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      environment = common.environment cfg.settings;
      # Keep the user manager's PATH (it includes the user's profile): the
      # GUI page finds desktop programs on it, the Home page needs
      # systemctl. The default would replace it with coreutils & co.
      enableDefaultPath = false;
      serviceConfig = {
        ExecStart = lib.getExe cfg.package;
        Restart = "on-failure";
        RestartSec = "5s";
      };
    };
  };
}
