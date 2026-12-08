{
  description = "configcrunch - Configuration parser based on YAML-Files with support for variables, overlaying and hierarchies";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    {
      self,
      nixpkgs,
    }:
    let
      eachSystem = nixpkgs.lib.genAttrs [
        "aarch64-linux"
        "x86_64-linux"
        "aarch64-darwin"
      ];
      eachSystemPkgs =
        fn:
        builtins.mapAttrs fn (
          eachSystem (
            system:
            nixpkgs.legacyPackages.${system} or (import nixpkgs {
              inherit system;
            })
          )
        );
      eachPkgs = fn: eachSystemPkgs (_: fn);
    in
    {
      formatter = eachPkgs (pkgs: pkgs.nixfmt-tree);

      devShells = eachPkgs (pkgs: {
        default = pkgs.callPackage ./nix/dev-shell.nix { };
      });
    };
}
