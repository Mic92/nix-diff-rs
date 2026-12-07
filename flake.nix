{
  description = "Explain why two Nix derivations differ";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;

      forAllSystems =
        f:
        lib.genAttrs [
          "x86_64-linux"
          "aarch64-linux"
          "aarch64-darwin"
        ] (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAllSystems (pkgs: rec {
        default = nix-diff;
        nix-diff = pkgs.callPackage ./package.nix { };
      });

      checks = forAllSystems (
        pkgs:
        let
          inherit (pkgs.stdenv.hostPlatform) system;
          packages = lib.mapAttrs' (n: lib.nameValuePair "package-${n}") self.packages.${system};
          devShells = lib.mapAttrs' (n: lib.nameValuePair "devShell-${n}") self.devShells.${system};
        in
        packages
        // devShells
        // {
          clippy = pkgs.callPackage ./package.nix { enableClippy = true; };
          tests = pkgs.callPackage ./package.nix { enableChecks = true; };
          treefmt =
            pkgs.runCommand "treefmt-check"
              {
                nativeBuildInputs = [
                  self.formatter.${system}
                  pkgs.git
                ];
              }
              ''
                cp -r ${self} source
                chmod -R +w source
                cd source
                # treefmt lists the files to format through git
                git init --quiet
                git add .
                treefmt --no-cache
                git diff --exit-code
                touch $out
              '';
        }
      );

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          inputsFrom = [ self.packages.${pkgs.stdenv.hostPlatform.system}.default ];
          NIX_CFLAGS_COMPILE = "-Wno-error";
          packages = with pkgs; [
            cargo
            rustc
            rust-analyzer
            rustfmt
            clippy
            cargo-watch
            cargo-criterion
            cargo-insta
          ];
        };
      });

      formatter = forAllSystems (
        pkgs:
        pkgs.treefmt.withConfig {
          runtimeInputs = [
            pkgs.nixfmt-rs
            pkgs.rustfmt
          ];
          settings.formatter = {
            nixfmt = {
              command = "nixfmt";
              includes = [ "*.nix" ];
            };
            rustfmt = {
              command = "rustfmt";
              options = [
                "--config"
                "skip_children=true"
                "--edition"
                "2024"
              ];
              includes = [ "*.rs" ];
            };
          };
        }
      );
    };
}
