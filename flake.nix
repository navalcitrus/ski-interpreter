{
  description = "An SKI calculus interpreter in Rust";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane.url = "github:ipetkov/crane";
    flake-parts.url = "github:hercules-ci/flake-parts";
    treefmt-nix.url = "github:numtide/treefmt-nix";
    systems.url = "github:nix-systems/default";
  };

  outputs =
    inputs:
    inputs.flake-parts.lib.mkFlake { inherit inputs; } {
      systems = import inputs.systems;
      imports = [ inputs.treefmt-nix.flakeModule ];

      perSystem =
        {
          self',
          pkgs,
          system,
          ...
        }:
        let
          toolchain = inputs.fenix.packages.${system}.stable.toolchain;

          craneLib = (inputs.crane.mkLib pkgs).overrideToolchain toolchain;

          src = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = (craneLib.fileset.commonCargoSources ./.);
          };

          commonArgs = {
            inherit src;
            pname = "ski-interpreter";
          };

          cargoArtifacts = craneLib.buildDepsOnly commonArgs;
        in
        {
          packages = {
            default = craneLib.buildPackage (
              commonArgs
              // {
                inherit cargoArtifacts;
                meta.mainProgram = "ski-interpreter";
              }
            );
          };

          checks = {
            inherit (self'.packages) default;
          };

          treefmt.config = {
            projectRootFile = "flake.nix";
            programs.rustfmt.enable = true;
            programs.nixfmt.enable = true;
          };

          devShells.default = craneLib.devShell {
            checks = self'.checks;
            packages = with pkgs; [ lldb ];
          };
        };
    };
}
