{ pkgs ? import <nixpkgs> { system = "x86_64-linux"; } }:

let
  namespace = "accounting";
  package = "db";
  packageJson = builtins.fromJSON (builtins.readFile ./package.json);
in 
pkgs.stdenv.mkDerivation (finalAttrs: rec {
  pname = "${namespace}-${package}";
  version = packageJson.version;

  src = ../../.;

  nativeBuildInputs = with pkgs; [
    nodejs_24
    nodejs_24.pkgs.pnpm.configHook
    pnpmDeps
    typescript
  ];

  pnpmWorkspaces = [ "@${namespace}/${package}..." ];

  pnpmDeps = pkgs.nodejs_24.pkgs.pnpm.fetchDeps {
    inherit (finalAttrs) pnpmWorkspaces version pname;
    src = src;
    fetcherVersion = 2;
    hash = "sha256-IkJjtjGjGaGea+HPU9yerxz58CqzFpZGU5ZaPj/mqUM=";
  };

  buildPhase = ''
    runHook preBuild
    pnpm --filter=@${namespace}/${package}... build
    runHook postBuild
  '';

  installPhase = ''
    mkdir -p $out
    cd libs/${package}
    cp LICENSE.md $out/
    cp -aL dist package.json $out/

    # DB package specific instruction. Copy over schema.sql
    cp src/Database/schema.sql $out/dist/Database
  '';
})

