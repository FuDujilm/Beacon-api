#!/usr/bin/env bash
#
# beacon-api 开发环境启动脚本
# 启动 Rust API (3002) + Vite 管理后台 (5173)
#
# 用法:
#   ./dev.sh            前台启动（Ctrl+C 停止）
#   ./dev.sh -d         后台启动（写入 PID 文件，日志到 *.log）
#   ./dev.sh stop       停止后台进程
#   ./dev.sh status     查看运行状态
#   ./dev.sh logs       跟踪后台日志

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

# ---- 颜色 ----
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

API_PORT=3002
ADMIN_PORT="${ADMIN_PORT:-5273}"
API_PID_FILE="$ROOT_DIR/.api.pid"
ADMIN_PID_FILE="$ROOT_DIR/.admin.pid"
API_LOG="$ROOT_DIR/api-dev.log"
ADMIN_LOG="$ROOT_DIR/admin-dev.log"

log()  { echo -e "${BLUE}$*${NC}"; }
ok()   { echo -e "${GREEN}$*${NC}"; }
warn() { echo -e "${YELLOW}$*${NC}"; }
err()  { echo -e "${RED}$*${NC}" >&2; }

# ---- 通过端口杀进程 ----
kill_port() {
  local port="$1"
  local pids
  pids="$(ss -ltnp "sport = :${port}" 2>/dev/null \
    | sed -n 's/.*pid=\([0-9]\+\).*/\1/p' \
    | sort -u)"
  [[ -z "$pids" ]] && return 0
  warn "port ${port} occupied; stopping: ${pids}"
  kill $pids >/dev/null 2>&1 || true
  sleep 1
  pids="$(ss -ltnp "sport = :${port}" 2>/dev/null \
    | sed -n 's/.*pid=\([0-9]\+\).*/\1/p' \
    | sort -u)"
  if [[ -n "$pids" ]]; then
    warn "port ${port} still occupied; force killing: ${pids}"
    kill -9 $pids >/dev/null 2>&1 || true
  fi
}

# ---- stop 子命令 ----
stop_servers() {
  warn "Stopping beacon-api development servers..."
  for pair in "API:$API_PID_FILE" "Admin:$ADMIN_PID_FILE"; do
    local name="${pair%%:*}"
    local pidfile="${pair#*:}"
    if [[ -f "$pidfile" ]]; then
      local pid
      pid="$(cat "$pidfile")"
      if kill "$pid" >/dev/null 2>&1; then
        ok "✓ ${name} stopped (PID: ${pid})"
      fi
      rm -f "$pidfile"
    fi
  done
  kill_port "$API_PORT"
  kill_port "$ADMIN_PORT"
  ok "✓ All servers stopped"
}

# ---- status 子命令 ----
show_status() {
  for pair in "API:$API_PID_FILE:$API_PORT" "Admin:$ADMIN_PID_FILE:$ADMIN_PORT"; do
    local name="${pair%%:*}"
    local rest="${pair#*:}"
    local pidfile="${rest%%:*}"
    local port="${rest#*:}"
    if [[ -f "$pidfile" ]] && kill -0 "$(cat "$pidfile")" >/dev/null 2>&1; then
      ok "✓ ${name} running (PID: $(cat "$pidfile"), port ${port})"
    elif ss -ltn "sport = :${port}" 2>/dev/null | grep -q LISTEN; then
      warn "● ${name} listening on ${port} (no PID file)"
    else
      err "✗ ${name} not running"
    fi
  done
}

case "${1:-}" in
  stop)   stop_servers; exit 0 ;;
  status) show_status;  exit 0 ;;
  logs)   tail -f "$API_LOG" "$ADMIN_LOG"; exit 0 ;;
esac

DETACH=false
[[ "${1:-}" == "-d" || "${1:-}" == "--detach" ]] && DETACH=true

# ---- 准备 .env ----
if [[ ! -f .env ]]; then
  cp .env.example .env
  ok "created .env from .env.example"
fi
set -a
source .env
set +a

# ---- 依赖检查 ----
for cmd in cargo npm; do
  if ! command -v "$cmd" >/dev/null 2>&1; then
    err "${cmd} not found"
    exit 1
  fi
done

# ---- PostgreSQL 检查 ----
if ! pg_isready -h localhost -p 5432 >/dev/null 2>&1; then
  if command -v systemctl >/dev/null 2>&1; then
    warn "postgresql not ready on localhost:5432; trying to start system service"
    sudo systemctl start postgresql || true
  fi
fi
if ! psql "$DATABASE_URL" -c "select 1;" >/dev/null 2>&1; then
  err "database not reachable with DATABASE_URL from .env"
  err "run PostgreSQL setup first, then retry"
  exit 1
fi
ok "✓ PostgreSQL reachable"

# ---- 运行 migration ----
if command -v sqlx >/dev/null 2>&1; then
  log "running database migrations..."
  cargo sqlx migrate run >/dev/null 2>&1 && ok "✓ migrations applied" \
    || warn "migration step skipped or failed (continuing)"
else
  warn "sqlx-cli not installed; skipping auto-migrate (cargo install sqlx-cli)"
fi

# ---- 安装前端依赖 ----
if [[ ! -d admin/node_modules ]]; then
  log "installing admin dependencies..."
  (cd admin && npm install)
fi

# ---- 清理端口 ----
kill_port "$API_PORT"
kill_port "$ADMIN_PORT"

# ---- 启动 ----
if [[ "$DETACH" == "true" ]]; then
  log "starting API (background) -> $API_LOG"
  cargo run > "$API_LOG" 2>&1 &
  echo $! > "$API_PID_FILE"

  log "starting admin (background) -> $ADMIN_LOG"
  (cd admin && npm run dev) > "$ADMIN_LOG" 2>&1 &
  echo $! > "$ADMIN_PID_FILE"

  echo ""
  ok "============================================"
  ok "  ✓ beacon-api dev environment started"
  ok "============================================"
  echo -e "${BLUE}API:${NC}      http://127.0.0.1:${API_PORT}"
  echo -e "${BLUE}Admin:${NC}    http://127.0.0.1:${ADMIN_PORT}"
  echo -e "${BLUE}Swagger:${NC}  http://127.0.0.1:${API_PORT}/swagger-ui/"
  echo ""
  echo -e "${YELLOW}Logs:${NC}    ./dev.sh logs"
  echo -e "${YELLOW}Status:${NC}  ./dev.sh status"
  echo -e "${YELLOW}Stop:${NC}    ./dev.sh stop"
  exit 0
fi

# ---- 前台启动 ----
cleanup() {
  [[ -n "${API_PID:-}" ]]   && kill "$API_PID"   >/dev/null 2>&1 || true
  [[ -n "${ADMIN_PID:-}" ]] && kill "$ADMIN_PID" >/dev/null 2>&1 || true
}
trap cleanup EXIT INT TERM

cargo run &
API_PID=$!

(cd admin && npm run dev) &
ADMIN_PID=$!

echo ""
echo -e "${BLUE}API:${NC}      http://127.0.0.1:${API_PORT}"
echo -e "${BLUE}Admin:${NC}    http://127.0.0.1:${ADMIN_PORT}"
echo -e "${BLUE}Swagger:${NC}  http://127.0.0.1:${API_PORT}/swagger-ui/"
echo ""
warn "Press Ctrl+C to stop"

wait -n "$API_PID" "$ADMIN_PID"
