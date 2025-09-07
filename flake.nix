{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    systems.url = "github:nix-systems/default";
  };

  outputs = {
    systems,
    nixpkgs,
    ...
  } @ inputs: let
    eachSystem = f:
      nixpkgs.lib.genAttrs (import systems) (
        system:
          f nixpkgs.legacyPackages.${system}
      );

    packageNames = path: builtins.filter (name: 
      builtins.pathExists (path + "/${name}/default.nix")
    ) (builtins.attrNames (builtins.readDir path));

    mkPackages = pkgs: path: builtins.listToAttrs (map (name: {
      inherit name;
      value = pkgs.callPackage (path + "/${name}/default.nix") { inherit pkgs; };
    }) (packageNames path));
  in {
    devShells = eachSystem (pkgs: {
      default = import ./shell.nix { inherit pkgs; };
    });

    packages = eachSystem (pkgs: 
      (mkPackages pkgs ./apps) //
      (mkPackages pkgs ./libs) // {
        changed = pkgs.writeShellApplication {
          name = "changed";
          text = builtins.readFile ./pipeline/changed.sh;
          runtimeInputs = with pkgs; [ git gawk nodejs_23 nodejs_23.pkgs.pnpm ];
        };
  
        build = pkgs.writeShellApplication {
          name = "build";
          text = builtins.readFile ./pipeline/build.sh;
          runtimeInputs = with pkgs; [ rsync nix ];
        };
      }
    );
  };
}

