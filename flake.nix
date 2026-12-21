{
  description = "robopoker";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.xz";
    lint = {
      url = "github:krukah/lint";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      lint,
    }:
    let
      inherit (nixpkgs) lib;
      systems = [
        "aarch64-darwin"
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      formatter = forAllSystems (pkgs: lint.lib.treefmt { inherit pkgs; });

      checks = forAllSystems (pkgs: {
        fmt = (lint.lib.treefmt { inherit pkgs; }).check self;
        lockfile = lint.lib.lockfile {
          inherit pkgs;
          lockfile = ./flake.lock;
        };
        manifest = lint.lib.rust.manifest {
          inherit pkgs;
          manifest = ./Cargo.toml;
        };
      });
    };
}
