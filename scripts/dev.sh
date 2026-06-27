#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if [[ ! -f .env ]]; then
  cp .env.example .env
  echo "created .env from .env.example"
fi

set -a
source .env
set +a

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo not found" >&2
  exit 1
fi

if ! command -v npm >/dev/null 2>&1; then
  echo "npm not found" >&2
  exit 1
fi

if ! pg_isready -h localhost -p 5432 >/dev/null 2>&1; then
  if command -v systemctl >/dev/null 2>&1; then
    echo "postgresql is not ready on localhost:5432; trying to start system service"
    sudo systemctl start postgresql
  fi
fi

if ! psql "$DATABASE_URL" -c "select 1;" >/dev/null 2>&1; then
  echo "database is not reachable with DATABASE_URL from .env" >&2
  echo "run PostgreSQL setup first, then retry" >&2
  exit 1
fi

if [[ ! -d admin/node_modules ]]; then
  (cd admin && npm install)
fi

kill_port() {
  local port="$1"
  local pids

  pids="$(ss -ltnp "sport = :${port}" 2>/dev/null \
    | sed -n 's/.*pid=\([0-9]\+\).*/\1/p' \
    | sort -u)"

  if [[ -z "$pids" ]]; then
    return 0
  fi

  echo "port ${port} is occupied; stopping: ${pids}"
  kill $pids >/dev/null 2>&1 || true
  sleep 1

  pids="$(ss -ltnp "sport = :${port}" 2>/dev/null \
    | sed -n 's/.*pid=\([0-9]\+\).*/\1/p' \
    | sort -u)"
  if [[ -n "$pids" ]]; then
    echo "port ${port} is still occupied; force stopping: ${pids}"
    kill -9 $pids >/dev/null 2>&1 || true
  fi
}

cleanup() {
  if [[ -n "${API_PID:-}" ]]; then
    kill "$API_PID" >/dev/null 2>&1 || true
  fi
  if [[ -n "${ADMIN_PID:-}" ]]; then
    kill "$ADMIN_PID" >/dev/null 2>&1 || true
  fi
}
trap cleanup EXIT INT TERM

kill_port 3002
kill_port 5173

cargo run &
API_PID=$!

(cd admin && npm run dev) &
ADMIN_PID=$!

echo "api:   http://127.0.0.1:3002"
echo "admin: http://127.0.0.1:5173"
echo "swagger: http://127.0.0.1:3002/swagger-ui"

wait -n "$API_PID" "$ADMIN_PID"
