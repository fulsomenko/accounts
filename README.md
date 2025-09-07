# Accounting

a-package
---

## Pipeline

### 1. build

Will run on push to any branch.

### `default.nix`

```nix
{ pkgs ? import <nixpkgs> { system = "x86_64-linux"; } }:

let
  namespace = "accounting";
  package = "package";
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
  ];

  pnpmWorkspaces = [ "@${namespace}/${package}..." ];

  pnpmDeps = pkgs.nodejs_24.pkgs.pnpm.fetchDeps {
    inherit (finalAttrs) pnpmWorkspaces version pname;
    src = src;
    hash = "sha256-0000000000000000000000000000000000000000000=";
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
  '';
})
```

### `out` directory structure

```bash
  $out/
    dist/
    package.json
```
---

### 2. Release

The release stage of the pipeline consists of two steps.

One `version` step and a `release` step. 

The `version` step will bump the version of the changed package and the `release` step will publish a new version to an npm package repository.

The release stage will only run on merge to the `master` branch.

---

## Package structure

### `package.json`

```json
{
  "name": "accounting/a-package",
  "private": false,
  "main": "dist/index.js",
  "types": "dist/index.d.ts",
  "files": [
    "dist"
  ],
  "scripts": {
    "build": "tsc",
    "check-types": "tsc --noEmit",
    "start": "node --no-warnings=ExperimentalWarning --loader ts-node/esm src/index.ts",
    "dev": "tsx src/index.ts",
    "test": "jest"
  },
}
```

---
