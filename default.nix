{ pkgs, rustToolchain, ... }:

let
  inherit (pkgs) lib;

  rustPlatform = pkgs.makeRustPlatform {
    cargo = rustToolchain;
    rustc = rustToolchain;
  };

  cargoToml = lib.importTOML ./Cargo.toml;

  kanbanTuiLinuxInputs = lib.optionals pkgs.stdenv.isLinux [
    pkgs.wayland
    pkgs.xorg.libxcb
  ];

  mkAccountingPackage =
    { cargoPackage, mainProgram, description, linksKanbanTui }:
    rustPlatform.buildRustPackage {
      pname = cargoPackage;
      inherit (cargoToml.workspace.package) version;

      src = lib.cleanSource ./.;

      cargoLock = {
        lockFile = ./Cargo.lock;
        outputHashes = {
          "kanban-tui-0.11.0" = "sha256-xftzMXgY/rAR7MwcgAH2WYNLy9O0A8VZReBrkq9k1SE=";
        };
      };

      cargoBuildFlags = [ "--package" cargoPackage ];
      cargoTestFlags = [ "--package" cargoPackage ];

      nativeBuildInputs = [ pkgs.pkg-config ];
      buildInputs = lib.optionals linksKanbanTui kanbanTuiLinuxInputs;

      doCheck = false;

      meta = {
        inherit description mainProgram;
        license = lib.licenses.asl20;
      };
    };
in
{
  cli = mkAccountingPackage {
    cargoPackage = "accounting-cli";
    mainProgram = "accounting";
    description = "Swedish double-entry accounting system CLI";
    linksKanbanTui = true;
  };

  tui = mkAccountingPackage {
    cargoPackage = "accounting-tui";
    mainProgram = "accounting-tui";
    description = "Swedish double-entry accounting system terminal UI";
    linksKanbanTui = true;
  };

  mcp = mkAccountingPackage {
    cargoPackage = "accounting-mcp";
    mainProgram = "accounting-mcp";
    description = "Swedish double-entry accounting system MCP server";
    linksKanbanTui = false;
  };

  server = mkAccountingPackage {
    cargoPackage = "accounting-server";
    mainProgram = "accounting-server";
    description = "Swedish double-entry accounting system HTTP server";
    linksKanbanTui = false;
  };
}
