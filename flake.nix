{
  description = "Strongly opinionated repository configuration generator";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
  };

  outputs = { self, nixpkgs }: let
    systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
    forAllSystems = nixpkgs.lib.genAttrs systems;

  in {
    devShells = forAllSystems (system: let
      pkgs = nixpkgs.legacyPackages.${system};

      devPkgs = with pkgs; [
        go-task
        lefthook
        commitlint-rs
        typos

        cargo-llvm-cov # coverage
        tokei #LOC
      ];
      buildPkgs = with pkgs; [
        rustc
        cargo
      ];
      prodPkgs = with pkgs; [
      ];
    in {
       default = pkgs.mkShell {
         packages = devPkgs ++ buildPkgs ++ prodPkgs;

         shellHook = ''
           # task -s
         '';
       };
    });


  };
}
