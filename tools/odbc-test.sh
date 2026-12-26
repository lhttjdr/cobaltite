#!/usr/bin/env bash
# Runs the tests of OpenESQL with a real database through ODBC, which pass without one, saying
# that they were skipped: those of `crates/cobaltite-interp/tests/sql/cases.rs` which need
# COBALTITE_ODBC, with the cargo feature `odbc`, and the unit tests of `cobaltite-description`.
#
#   bash tools/odbc-test.sh [more options of cargo test]
#
# From the root of the repository, on Ubuntu with sudo, such as the build machines on EC2. It
# installs unixODBC, PostgreSQL and its ODBC driver psqlODBC if they are not there, makes the role
# and the database cobaltite (password cobaltite) once, and gives the tests the connection string
# without the user and the password, which the programs of the tests give in CONNECT.
set -euo pipefail

if ! command -v odbcinst >/dev/null || ! dpkg -s odbc-postgresql >/dev/null 2>&1 || ! command -v psql >/dev/null; then
    if ! sudo -n DEBIAN_FRONTEND=noninteractive apt-get install -y -q unixodbc unixodbc-dev postgresql odbc-postgresql >/dev/null 2>&1; then
        echo "Skipped: the tests through ODBC, as unixODBC, PostgreSQL or psqlODBC is missing and could not be installed"
        exit 0
    fi
fi
if ! sudo -n systemctl start postgresql 2>/dev/null; then
    echo "Skipped: the tests through ODBC, as PostgreSQL could not be started"
    exit 0
fi
if ! sudo -u postgres psql -tAc "SELECT 1 FROM pg_roles WHERE rolname = 'cobaltite'" | grep -q 1; then
    sudo -u postgres psql -qc "CREATE ROLE cobaltite LOGIN PASSWORD 'cobaltite'"
fi
if ! sudo -u postgres psql -tAc "SELECT 1 FROM pg_database WHERE datname = 'cobaltite'" | grep -q 1; then
    sudo -u postgres psql -qc "CREATE DATABASE cobaltite OWNER cobaltite"
fi
export COBALTITE_ODBC='Driver={PostgreSQL Unicode};Server=localhost;Port=5432;Database=cobaltite'
# The data source of the tests of INIT, whose DB is the name of one: in a file of its own, not in ~/.odbc.ini.
sources=$(mktemp)
trap 'rm -f "$sources"' EXIT
cat > "$sources" <<'END'
[cobaltite]
Driver=PostgreSQL Unicode
Servername=localhost
Port=5432
Database=cobaltite
END
export ODBCINI="$sources" COBALTITE_ODBC_DSN=cobaltite
failed=0
cargo test -p cobaltite-description --features odbc --locked --lib "$@" odbc || failed=1
cargo test -p cobaltite-interp --features odbc --test sql --locked "$@" odbc || failed=1
exit $failed
