{
  description = "Explain why two Nix derivations differ";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
  };

  outputs =
    inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];

      perSystem =
        {
          config,
          self',
          inputs',
          pkgs,
          system,
          ...
        }:
        {
          packages = {
            default = self'.packages.nix-diff;
            nix-diff = pkgs.callPackage ./package.nix { };
          };

          checks =
            let
              packages = pkgs.lib.mapAttrs' (n: pkgs.lib.nameValuePair "package-${n}") self'.packages;
              devShells = pkgs.lib.mapAttrs' (n: pkgs.lib.nameValuePair "devShell-${n}") self'.devShells;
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
                      config.formatter
                      pkgs.git
                    ];
                  }
                  ''
                    cp -r ${inputs.self} source
                    chmod -R +w source
                    cd source
                    # treefmt lists the files to format through git
                    git init --quiet
                    git add .
                    treefmt --no-cache
                    git diff --exit-code
                    touch $out
                  '';
            };

          devShells.default = pkgs.mkShell {
            inputsFrom = [ self'.packages.default ];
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

          formatter = pkgs.treefmt.withConfig {
            runtimeInputs = [
              pkgs.alejandra
              pkgs.nixfmt
              pkgs.rustfmt
            ];
            settings.formatter = {
              alejandra = {
                command = "alejandra";
                includes = [ "*.nix" ];
              };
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
          };
        };
    };
}
