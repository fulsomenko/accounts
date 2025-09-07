{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell rec {
  name = "accounting-shell";

  PGHOST = "localhost";
  PGPORT = 5432;
  PGUSER = "accounting";
  PGPASSWORD = "a_password";
  PGDATABASE = "accounting_dev";

  DB_URL = "postgresql://${PGUSER}:${PGPASSWORD}@${PGHOST}:${toString PGPORT}/${PGDATABASE}";

  buildInputs = with pkgs; [
    turbo
    nodejs_24
    nodejs_24.pkgs.pnpm
    nodejs_24.pkgs.typescript
    nodejs_24.pkgs.typescript-language-server

    pgcli
    postgresql_15

    (pkgs.writeScriptBin "pg-stop" ''
      echo "Stopping PostgreSQL server..."
      pg_ctl -D $PWD/.pgdata stop
    '')
    (pkgs.writeScriptBin "pg-seed" ''
      echo "Seeding ${PGDATABASE}"
      echo "TODO write seed"
    '') # TODO move schema seed from db lib to this script
    (pkgs.writeScriptBin "pg-start" ''
      export PGDATA=$PWD/.pgdata
      export PATH=$PATH:${pkgs.postgresql_15}/bin

      echo "Starting PostgreSQL server..."

      if [ ! -d "$PGDATA" ]; then
        echo "Initializing PostgreSQL data directory..."
        initdb -D "$PGDATA"
        echo "port = ${toString PGPORT}" >> "$PGDATA/postgresql.conf"
        echo "unix_socket_directories = '$PGDATA/sockets'" >> "$PGDATA/postgresql.conf"
      fi
 
      mkdir -p "$PGDATA/sockets"

      if pg_ctl -D "$PGDATA" -l "$PGDATA/logfile" start; then
        echo "Creating '${PGUSER}' role if it doesn't exist..."
        psql -U $USER -d postgres -c "
        DO \$\$
        BEGIN
          IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = '${PGUSER}') THEN
            CREATE ROLE ${PGUSER} WITH LOGIN PASSWORD '${PGPASSWORD}' CREATEDB;
          END IF;
        END
        \$\$;" || echo "Warning: Could not ensure '${PGUSER}' role"

        echo "Creating '${PGDATABASE}' database if it doesn't exist..."
        createdb -U $USER ${PGDATABASE} 2>/dev/null || echo "Database '${PGDATABASE}' already exists."

        echo "Granting privileges on '${PGDATABASE}' to '${PGUSER}'..."
        psql -U $USER -d ${PGDATABASE} -c "GRANT ALL PRIVILEGES ON DATABASE ${PGDATABASE} TO ${PGUSER};" || true

        echo "Granting schema privileges to '${PGUSER}'..."
        psql -U $USER -d ${PGDATABASE} -c "
          GRANT CREATE ON SCHEMA public TO ${PGUSER};
          GRANT USAGE ON SCHEMA public TO ${PGUSER};
        " || true
 
        echo
        echo "✅ PostgreSQL is running."
        echo "🔗 Connect with: psql or pgcli"
        echo "🛑 Stop with:    pg-stop"
      else
        echo
        echo "❌ PostgreSQL is **not** running."
        echo "Check the logs at '$PGDATA/logfile' for details."
      fi
    '')
  ];
}

