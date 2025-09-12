{ pkgs ? import <nixpkgs> { system = "x86_64-linux"; } }:

let
  namespace = "accounting";
  package = "console";
  packageJson = builtins.fromJSON (builtins.readFile ./package.json);
in 
pkgs.stdenv.mkDerivation (finalAttrs: rec {
  pname = "${namespace}-${package}";
  version = packageJson.version;

  src = ../../.;

  nativeBuildInputs = with pkgs; [
    nodejs_22
    nodejs_22.pkgs.pnpm.configHook
    makeWrapper
    pnpmDeps
  ];

  pnpmWorkspaces = [ "@${namespace}/${package}..." ];

  pnpmDeps = pkgs.nodejs_22.pkgs.pnpm.fetchDeps {
    inherit (finalAttrs) src pnpmWorkspaces version pname;
    fetcherVersion = 2;
    hash = "sha256-bKuFJ3nLNSh44T/fgdJgNM0IAFSPEqBmBcQtuEik8IM=";
  };

  buildPhase = ''
    runHook preBuild
    pnpm --filter=@${namespace}/${package}... build
    runHook postBuild
  '';

  installPhase = ''
    runHook preInstall

    mkdir -p $out/lib $out/bin
    cd apps/${package}

    cp -aL dist package.json node_modules $out/lib/
    cp LICENSE.md $out/lib/ || true

    makeWrapper ${pkgs.nodejs_22}/bin/node $out/bin/accounting \
      --add-flags "$out/lib/dist/index.js" \
      --chdir "$out/lib"

    runHook postInstall
  '';
})

