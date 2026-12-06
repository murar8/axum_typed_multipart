{
  description = "A Nix-flake-based Rust development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      nixpkgs,
      flake-utils,
      rust-overlay,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };
      in
      {
        formatter = pkgs.nixfmt;
        devShells.default = pkgs.mkShell {
          env = {
            # openssl-sys links libssl.so.3 dynamically; make it resolvable at test/runtime.
            LD_LIBRARY_PATH = with pkgs; lib.makeLibraryPath [ openssl ];
          };
          packages = with pkgs; [
            cargo-audit
            cargo-expand
            cargo-llvm-cov
            cargo-mutants
            jq
            nixfmt
            openssl
            pkg-config
            prek
            rustToolchain
          ];
        };
      }
    );
}
