#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUN_DIR="$ROOT_DIR/.run"

stop_from_pid_file() {
  local label="$1"
  local pid_file="$2"

  if [ ! -f "$pid_file" ]; then
    echo "$label: sin PID file."
    return 0
  fi

  local pid
  pid="$(cat "$pid_file")"
  if ! kill -0 "$pid" 2>/dev/null; then
    echo "$label: PID stale ($pid), limpiando."
    rm -f "$pid_file"
    return 0
  fi

  echo "Parando $label (PID $pid)..."
  kill "$pid" 2>/dev/null || true

  for _ in $(seq 1 20); do
    if ! kill -0 "$pid" 2>/dev/null; then
      rm -f "$pid_file"
      echo "$label parado."
      return 0
    fi
    sleep 0.25
  done

  echo "$label no terminó a tiempo; forzando parada."
  kill -9 "$pid" 2>/dev/null || true
  rm -f "$pid_file"
}

stop_matching() {
  local label="$1"
  local pattern="$2"
  local pids

  pids="$(pgrep -f "$pattern" 2>/dev/null || true)"
  if [ -z "$pids" ]; then
    return 0
  fi

  echo "Parando procesos $label restantes..."
  while IFS= read -r pid; do
    [ -z "$pid" ] && continue
    kill "$pid" 2>/dev/null || true
  done <<< "$pids"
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

stop_port_listeners() {
  local label="$1"
  local port="$2"
  local pids

  if ! command -v lsof >/dev/null 2>&1; then
    return 0
  fi

  pids="$(lsof -tiTCP:"$port" -sTCP:LISTEN 2>/dev/null || true)"
  if [ -z "$pids" ]; then
    return 0
  fi

  echo "Parando listeners $label en puerto $port..."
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

  echo "Forzando listeners $label en puerto $port..."
  while IFS= read -r pid; do
    [ -z "$pid" ] && continue
    kill_pid_and_parent "$pid" "KILL"
  done <<< "$pids"
}

stop_from_pid_file "frontend" "$RUN_DIR/hestia-frontend.pid"
stop_from_pid_file "API" "$RUN_DIR/hestia-api.pid"
stop_port_listeners "frontend" "1420"
stop_port_listeners "API" "11440"
stop_matching "frontend" "$ROOT_DIR/.*/vite.*--host 127.0.0.1"
stop_matching "frontend" "pnpm.*--filter @hestia/desktop dev"
stop_matching "API" "$ROOT_DIR/target/debug/hestia-api"

echo "Hestia detenida."
