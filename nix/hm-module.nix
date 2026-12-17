# Home Manager: the same user service for one user, on NixOS or any distro
# with Nix.
#
#   imports = [ inputs.ldap.homeManagerModules.default ];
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
    home.packages = [ cfg.package ];

    systemd.user.services.ldap = {
      Unit = {
        Description = "ldap web app (loopback only)";
        After = [ "network-online.target" ];
        Wants = [ "network-online.target" ];
      };
      Service = {
        ExecStart = lib.getExe cfg.package;
        Environment = lib.mapAttrsToList (n: v: "${n}=${v}") (common.environment cfg.settings);
        Restart = "on-failure";
        RestartSec = "5s";
      };
      Install.WantedBy = [ "default.target" ];
    };
  };
}
