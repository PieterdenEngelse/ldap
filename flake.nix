{
  description = "ldap - axum backend + Dioxus web UI";

  # Same nixpkgs pin as glpi-inv, so the store already holds this toolchain.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  # Prebuilt upstream rust-std for the musl and Windows targets: nixpkgs'
  # rustc ships host + wasm32 only, and a cross std from source is hours on
  # this box. Same lock entry as glpi-inv, so it is already in the store.
  inputs.fenix = {
    url = "github:nix-community/fenix";
    inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs = { self, nixpkgs, fenix }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};

      # dioxus 0.7.9 needs wasm-bindgen-cli to match the wasm-bindgen CRATE
      # exactly; nixpkgs ships 0.2.121 and Cargo.lock has 0.2.130. Same pin
      # and hashes as glpi-inv - see its docs/claude/toolchain-pins.md.
      wasmBindgenCli = pkgs.buildWasmBindgenCli rec {
        src = pkgs.fetchCrate {
          pname = "wasm-bindgen-cli";
          version = "0.2.130";
          hash = "sha256-9Og1O/6/VC3sc5hBjoIWBErmLW2UHGMsTQO+6+m/dng=";
        };
        cargoDeps = pkgs.rustPlatform.fetchCargoVendor {
          inherit src;
          inherit (src) pname version;
          hash = "sha256-j81sUf1m5yXU4FJfGj7GV+hdqVCV8mRmNb0QIsMCjqw=";
        };
      };

      # ---------------------------------------------------------------
      # Release packages - what the installers ship (docs/install.md).
      #
      #   nix build .#ldap-app-ui        the wasm bundle, built by dx
      #   nix build .#ldap-app-static    Linux x86_64, static musl binary
      #   nix build .#ldap-app-windows   Windows x86_64 .exe
      #   nix build .#ldap-app           static binary + bundle, the layout
      #                                  every Linux installer uses (default)
      #
      # The flake sees only files git knows: `git add -N` a new source file.
      lib = pkgs.lib;
      version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;

      # Only what cargo and dx read, so a docs edit does not rebuild.
      src = lib.fileset.toSource {
        root = ./.;
        fileset = lib.fileset.unions [
          ./Cargo.toml
          ./Cargo.lock
          ./.cargo
          ./Dioxus.toml
          ./backend
          ./frontend/fro/Cargo.toml
          ./frontend/fro/src
          ./frontend/fro/assets
          (lib.fileset.maybeMissing ./frontend/fro/public)
          ./tools
        ];
      };

      # Every crate in Cargo.lock, fetched once for all builds. Changes
      # whenever Cargo.lock does: set lib.fakeHash, build, paste the hash
      # the mismatch error prints.
      cargoDeps = pkgs.rustPlatform.fetchCargoVendor {
        inherit src;
        name = "ldap-app-${version}";
        hash = lib.fakeHash; # Cargo.lock changed (0.1.1): build, paste the hash the error prints
      };

      fx = fenix.packages.${system};
      toolchainFor = target: fx.combine [
        fx.stable.cargo
        fx.stable.rustc
        fx.targets.${target}.stable.rust-std
      ];
      mingw = pkgs.pkgsCross.mingwW64;
      musl = pkgs.pkgsCross.musl64;

      # The wasm bundle: dx offline against the vendored crates, with the
      # dev shell's rustc, wasm-bindgen and wasm-opt. The stylesheet is the
      # committed output.css - no npm in the sandbox.
      ldap-app-ui = pkgs.stdenv.mkDerivation {
        pname = "ldap-app-ui";
        inherit version src cargoDeps;
        nativeBuildInputs = with pkgs; [
          rustPlatform.cargoSetupHook
          rustc
          cargo
          dioxus-cli
          wasmBindgenCli
          lld
          binaryen
        ];
        buildPhase = ''
          runHook preBuild
          export HOME=$TMPDIR
          dx build --release --package ldap-frontend
          runHook postBuild
        '';
        installPhase = ''
          runHook preInstall
          cp -r target/dx/ldap-frontend/release/web/public $out
          test -f $out/index.html
          runHook postInstall
        '';
      };

      backendFor = { target, cc, ext ? "", extraEnv ? { } }:
        pkgs.stdenv.mkDerivation ({
          pname = "ldap-backend-${target}";
          inherit version src cargoDeps;
          nativeBuildInputs = [
            pkgs.rustPlatform.cargoSetupHook
            (toolchainFor target)
            cc
          ];
          buildPhase = ''
            runHook preBuild
            cargo build --frozen --release --package ldap-backend --target ${target}
            runHook postBuild
          '';
          installPhase = ''
            runHook preInstall
            install -Dm755 target/${target}/release/ldap-backend${ext} $out/bin/ldap-backend${ext}
            runHook postInstall
          '';
          # Stripped by the release profile; the host's strip must not touch
          # a Windows .exe.
          dontStrip = true;
          dontPatchELF = true;
        } // extraEnv);

      ldap-app-static = backendFor {
        target = "x86_64-unknown-linux-musl";
        cc = musl.stdenv.cc;
        extraEnv = {
          CC_x86_64_unknown_linux_musl = "x86_64-unknown-linux-musl-gcc";
          AR_x86_64_unknown_linux_musl = "x86_64-unknown-linux-musl-ar";
          CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER = "x86_64-unknown-linux-musl-gcc";
          # Fully static: no interpreter, runs on any distro's kernel.
          CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_RUSTFLAGS = "-C target-feature=+crt-static";
        };
      };

      ldap-app-windows = backendFor {
        target = "x86_64-pc-windows-gnu";
        cc = mingw.stdenv.cc;
        ext = ".exe";
        extraEnv = {
          CC_x86_64_pc_windows_gnu = "x86_64-w64-mingw32-gcc";
          AR_x86_64_pc_windows_gnu = "x86_64-w64-mingw32-ar";
          CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "x86_64-w64-mingw32-gcc";
          # std links libpthread on windows-gnu; mingw's gcc does not carry it.
          CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${mingw.windows.pthreads}/lib";
        };
      };

      # The layout every Linux installer uses: the binary with web/ beside
      # it (config.rs finds it there), and bin/ pointing in.
      ldap-app = pkgs.runCommand "ldap-app-${version}" {
        meta.mainProgram = "ldap-backend";
      } ''
        mkdir -p $out/lib/ldap-app $out/bin
        install -m755 ${ldap-app-static}/bin/ldap-backend $out/lib/ldap-app/ldap-backend
        cp -r ${ldap-app-ui} $out/lib/ldap-app/web
        ln -s ../lib/ldap-app/ldap-backend $out/bin/ldap-backend
      '';
    in
    {
      packages.${system} = {
        inherit ldap-app ldap-app-ui ldap-app-static ldap-app-windows;
        default = ldap-app;
      };

      # services.ldap-app: a per-user service, for NixOS (all users) or
      # Home Manager (one user). See nix/*.nix.
      nixosModules.default = import ./nix/nixos-module.nix self;
      homeManagerModules.default = import ./nix/hm-module.nix self;

      # The NixOS install in a VM (nix/vm-test.nix), and the module refusing
      # a password in `settings` (the Nix store is world-readable).
      #   nix build .#checks.x86_64-linux.nixos-module -L
      checks.${system} = {
        nixos-module = pkgs.testers.runNixOSTest (import ./nix/vm-test.nix self);
        nixos-module-refuses-password =
          let
            sys = nixpkgs.lib.nixosSystem {
              inherit system;
              modules = [
                self.nixosModules.default
                {
                  boot.loader.grub.enable = false;
                  fileSystems."/" = { device = "none"; fsType = "tmpfs"; };
                  system.stateVersion = "26.05";
                  services.ldap-app.enable = true;
                  services.ldap-app.settings.LDAP_APP_ADMIN_PASSWORD = "x";
                }
              ];
            };
            refused = builtins.any (a: !a.assertion) sys.config.assertions;
          in
          assert refused; pkgs.runCommand "ldap-app-refuses-password" { } "touch $out";
      };

      devShells.${system}.default = pkgs.mkShell {
        # No system-wide Rust on this machine: this shell is the only way to
        # build, and it carries the C toolchain too - rustc shells out to `cc`
        # for the final link.
        packages = with pkgs; [
          rustc
          cargo
          rustfmt
          clippy
          rust-analyzer
          gcc
          pkg-config

          # Keep the `dioxus` crate pinned to this CLI's exact version.
          dioxus-cli
          wasmBindgenCli
          # The wasm32 linker; without it: "linker `lld` not found".
          lld
          # Tailwind/daisyUI stylesheet only. output.css is committed.
          nodejs
          # wasm-opt for `dx build --release`.
          binaryen

          just
          curl
          jq
          openldap # ldapsearch & co, for poking the server by hand

          # Installers (`just dist-linux`, `just dist-windows`): nfpm for
          # .deb/.rpm/Arch, zip for Windows. The MSI is built on Windows
          # (scripts/build-msi.ps1, WiX v5): wixl cannot make its wizard.
          nfpm
          # Signs the .rpm (`just signing-key`): Fedora 45's rpm refuses unsigned packages.
          gnupg
          zip
          gh # `just release-linux` attaches the Linux packages to the GitHub release
        ];

        RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        RUST_LOG = "ldap_backend=debug,tower_http=warn";
      };
    };
}
