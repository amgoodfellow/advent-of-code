{
  description = "A rust flake";

  inputs = {
    nixpkgs = {
      url = "github:NixOS/nixpkgs/nixos-unstable";
    };
    flake-utils = {
      url = "github:numtide/flake-utils";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs { inherit system; };
      in
      with pkgs;
      {
        devShell = pkgs.mkShell {
          buildInputs = [
            cargo
            cargo-flamegraph
            perf
            hyperfine
            clippy
            rust-analyzer
            rustc
            rustfmt
            samply
          ];

        };
      }
    );

}
