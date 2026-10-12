{ pkgs, rustToolchain, ... }:

pkgs.mkShell {
  name = "accounting-shell";

  buildInputs = with pkgs; [
    rustToolchain
    cargo-watch
    cargo-edit
    cargo-tarpaulin
    bacon
    sqlite
    pkg-config
    openssl
    jq
  ];

  RUST_LOG = "info";
  RUST_BACKTRACE = "1";

  shellHook = ''
    echo "accounting dev shell — Rust $(rustc --version)"
    echo "  cargo test --workspace    run all tests"
    echo "  cargo tarpaulin           coverage report"
    echo "  bacon                     background watcher"
  '';
}
