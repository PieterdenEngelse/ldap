# Shared by nixos-module.nix and hm-module.nix: the options and the checks.
# The app is a PER-USER service: it serves the page on loopback to the user
# whose session it runs in, and starts that user's desktop programs (the GUI
# page). So both modules install `ldap.service` as a systemd USER unit - the
# name backend/src/service.rs drives from the Home page.
self:
{ lib, pkgs }:
let
  inherit (lib) mkOption mkEnableOption types;
in
{
  options = {
    enable = mkEnableOption "the ldap web app (a user service on 127.0.0.1:3300)";

    package = mkOption {
      type = types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.ldap-app;
      defaultText = lib.literalExpression "ldap.packages.\${system}.ldap-app";
      description = "The ldap-app package: the backend with its web bundle beside it.";
    };

    settings = mkOption {
      type = types.attrsOf (types.oneOf [ types.str types.int types.bool ]);
      default = { };
      example = {
        LDAP_APP_URL = "ldaps://ldap.example.org";
        LDAP_APP_BASE_DN = "dc=example,dc=org";
      };
      description = ''
        LDAP_APP_* settings (`ldap-backend print-env-template` lists them),
        set in the unit's environment. They win over the user's settings
        file, ~/.config/ldap/env. Nothing secret: these land in the
        world-readable Nix store, so a password goes in that file (mode 600)
        and is refused here.
      '';
    };
  };

  # Booleans as the app reads them: 1 / 0.
  environment = settings:
    lib.mapAttrs (_: v: if builtins.isBool v then (if v then "1" else "0") else toString v) settings;

  assertions = settings: [
    {
      assertion = !(lib.any (n: lib.hasInfix "PASSWORD" n || lib.hasInfix "SECRET" n) (lib.attrNames settings));
      message = "services.ldap-app.settings: no passwords - the Nix store is world-readable. Put it in ~/.config/ldap/env (chmod 600).";
    }
  ];
}
