#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

RUN_DIR="$ROOT_DIR/.run"
LOG_DIR="$ROOT_DIR/logs"
API_PID_FILE="$RUN_DIR/hestia-api.pid"
FRONTEND_PID_FILE="$RUN_DIR/hestia-frontend.pid"
API_LOG="$LOG_DIR/hestia-api.log"
FRONTEND_LOG="$LOG_DIR/hestia-frontend.log"
API_URL="http://127.0.0.1:11440"
FRONTEND_URL="http://127.0.0.1:1420"

mkdir -p "$RUN_DIR" "$LOG_DIR"

if [ -f "$HOME/.cargo/env" ]; then
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

is_running() {
  local pid_file="$1"
  [ -f "$pid_file" ] && kill -0 "$(cat "$pid_file")" 2>/dev/null
}

require_command() {
  local command_name="$1"
  if ! command -v "$command_name" >/dev/null 2>&1; then
    echo "Falta '$command_name'. Instálalo antes de arrancar Hestia." >&2
    exit 1
  fi
}

wait_for_url() {
  local url="$1"
  local label="$2"
  for _ in $(seq 1 60); do
    if curl -fsS "$url" >/dev/null 2>&1; then
      echo "$label listo: $url"
      return 0
    fi
    sleep 1
  done
  echo "$label no respondió a tiempo. Revisa logs en $LOG_DIR." >&2
  return 1
}

kill_pid_and_parent() {
  local pid="$1"
  local signal="${2:-TERM}"
  local ppid

  ppid="$(ps -o ppid= -p "$pid" 2>/dev/null | tr -d ' ' || true)"
  if [ -n "$ppid" ] && [ "$ppid" != "1" ] && [ "$ppid" != "$$" ]; then
    kill "-$signal" "$ppid" 2>/dev/null || true
  fi
  kill "-$signal" "$pid" 2>/dev/null || true
}

clear_orphan_listeners() {
  local label="$1"
  local pid_file="$2"
  local port="$3"
  local pids

  if is_running "$pid_file"; then
    return 0
  fi
  rm -f "$pid_file"

  if ! command -v lsof >/dev/null 2>&1; then
    return 0
  fi

  pids="$(lsof -tiTCP:"$port" -sTCP:LISTEN 2>/dev/null || true)"
  if [ -z "$pids" ]; then
    return 0
  fi

  echo "Cerrando listeners huérfanos de $label en puerto $port..."
  while IFS= read -r pid; do
    [ -z "$pid" ] && continue
    kill_pid_and_parent "$pid" "TERM"
  done <<< "$pids"

  for _ in $(seq 1 20); do
    pids="$(lsof -tiTCP:"$port" -sTCP:LISTEN 2>/dev/null || true)"
    if [ -z "$pids" ]; then
      return 0
    fi
    sleep 0.25
  done

  echo "Forzando listeners huérfanos de $label en puerto $port..."
  while IFS= read -r pid; do
    [ -z "$pid" ] && continue
    kill_pid_and_parent "$pid" "KILL"
  done <<< "$pids"
}

start_background() {
  local label="$1"
  local pid_file="$2"
  local log_file="$3"
  local work_dir="$4"
  shift 4

  if command -v python3 >/dev/null 2>&1; then
    python3 - "$pid_file" "$log_file" "$work_dir" "$@" <<'PY'
import os
import sys

pid_file = sys.argv[1]
log_file = sys.argv[2]
work_dir = sys.argv[3]
cmd = sys.argv[4:]

first_pid = os.fork()
if first_pid > 0:
    os._exit(0)

os.setsid()

second_pid = os.fork()
if second_pid > 0:
    with open(pid_file, "w", encoding="utf-8") as handle:
        handle.write(str(second_pid))
    os._exit(0)

with open(os.devnull, "rb") as devnull, open(log_file, "ab", buffering=0) as logfile:
    os.dup2(devnull.fileno(), 0)
    os.dup2(logfile.fileno(), 1)
    os.dup2(logfile.fileno(), 2)

os.chdir(work_dir)
os.execvp(cmd[0], cmd)
PY
  else
    (
      cd "$work_dir"
      nohup "$@" >"$log_file" 2>&1 &
      echo "$!" >"$pid_file"
    )
  fi

  echo "$label PID $(cat "$pid_file")."
  sleep 0.5
  if ! is_running "$pid_file"; then
    echo "$label no quedó activo. Últimas líneas de log:" >&2
    tail -n 30 "$log_file" >&2 || true
    exit 1
  fi
}

require_command cargo
require_command pnpm
require_command curl

clear_orphan_listeners "API" "$API_PID_FILE" "11440"
clear_orphan_listeners "frontend" "$FRONTEND_PID_FILE" "1420"

if [ ! -d "$ROOT_DIR/node_modules" ]; then
  echo "Instalando dependencias frontend..."
  pnpm install
fi

echo "Compilando API Rust..."
cargo build -p hestia-api

if is_running "$API_PID_FILE"; then
  echo "API ya activa con PID $(cat "$API_PID_FILE")."
else
  echo "Arrancando API local..."
  start_background "API" "$API_PID_FILE" "$API_LOG" "$ROOT_DIR" "$ROOT_DIR/target/debug/hestia-api"
fi

if is_running "$FRONTEND_PID_FILE"; then
  echo "Frontend ya activo con PID $(cat "$FRONTEND_PID_FILE")."
else
  echo "Arrancando frontend..."
  start_background "Frontend" "$FRONTEND_PID_FILE" "$FRONTEND_LOG" "$ROOT_DIR" pnpm --filter @hestia/desktop dev
fi

wait_for_url "$API_URL/health" "API"
wait_for_url "$FRONTEND_URL" "Frontend"

cat <<EOF

Hestia está en marcha.
- App: $FRONTEND_URL
- API: $API_URL
- Logs API: $API_LOG
- Logs frontend: $FRONTEND_LOG

Para parar:
  ./stop.sh
EOF
