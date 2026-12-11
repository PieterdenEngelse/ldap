{
  description = "ldap - axum backend + Dioxus web UI";

  # Same nixpkgs pin as glpi-inv, so the store already holds this toolchain.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  outputs = { self, nixpkgs }:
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
    in
    {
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
        ];

        RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        RUST_LOG = "ldap_backend=debug,tower_http=warn";
      };
    };
}
