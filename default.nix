{ pkgs, rustToolchain, ... }:

let
  inherit (pkgs) lib;

  rustPlatform = pkgs.makeRustPlatform {
    cargo = rustToolchain;
    rustc = rustToolchain;
  };

  cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
in

rustPlatform.buildRustPackage {
  pname = "accounting";
  version = "0.1.0";

  src = lib.cleanSource ./.;

  cargoLock.lockFile = ./Cargo.lock;

  cargoBuildFlags = [ "--package" "accounting-cli" ];

  buildInputs = with pkgs; [
    sqlite
    openssl
  ] ++ lib.optionals pkgs.stdenv.isLinux [
    pkgs.openssl
  ];

  nativeBuildInputs = with pkgs; [
    pkg-config
  ];

  doCheck = false;

  meta = {
    description = "Swedish double-entry accounting system CLI";
    license = lib.licenses.asl20;
    mainProgram = "accounting";
  };
}
