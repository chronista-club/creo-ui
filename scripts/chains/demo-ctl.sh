#!/usr/bin/env bash
# VP Chains から creo-ui 公式ドキュメント / demo サイト (apps/site @ http://127.0.0.1:13600/creo-ui/)
# をワンショットで起動・状態確認・停止するラッパー。
set -euo pipefail

ACTION="${1:-}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
STATE_DIR="${CREO_UI_DEMO_STATE_DIR:-$HOME/.local/state/creo-ui}"
PID_FILE="$STATE_DIR/demo-site.pid"
LOG_FILE="$STATE_DIR/demo-site.log"
PORT="${CREO_UI_DEMO_PORT:-13600}"
URL="http://127.0.0.1:${PORT}/creo-ui/"

mkdir -p "$STATE_DIR"

http_ok() {
    bun -e "try { const r = await fetch('$URL', { signal: AbortSignal.timeout(1500) }); process.exit(r.ok ? 0 : 1) } catch { process.exit(1) }" 2>/dev/null
}

read_pid() {
    if [ -f "$PID_FILE" ]; then
        tr -d '[:space:]' < "$PID_FILE"
    fi
}

is_pid_alive() {
    local pid="${1:-}"
    [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null
}

stop_tree() {
    local pid="$1"
    if [ -z "$pid" ]; then
        return 0
    fi
    if command -v pkill >/dev/null 2>&1; then
        pkill -TERM -P "$pid" 2>/dev/null || true
    fi
    kill -TERM "$pid" 2>/dev/null || true
    for _ in $(seq 1 20); do
        if ! is_pid_alive "$pid"; then
            return 0
        fi
        sleep 0.25
    done
    if command -v pkill >/dev/null 2>&1; then
        pkill -KILL -P "$pid" 2>/dev/null || true
    fi
    kill -KILL "$pid" 2>/dev/null || true
}

case "$ACTION" in
    up)
        if http_ok; then
            pid="$(read_pid || true)"
            echo "creo-ui demo: already running (${URL}${pid:+, pid=$pid})"
            exit 0
        fi

        if [ ! -d "$REPO_ROOT/apps/site/node_modules" ]; then
            echo "Installing workspace dependencies..."
            (cd "$REPO_ROOT" && bun install --silent)
        fi

        pid="$(read_pid || true)"
        if is_pid_alive "$pid"; then
            echo "Stopping unhealthy previous demo process (pid=$pid)..."
            stop_tree "$pid"
        fi
        rm -f "$PID_FILE"

        # 既存プロセスがポートを占有している場合は起動前にエラーで知らせる
        if lsof -iTCP:"$PORT" -sTCP:LISTEN -t >/dev/null 2>&1; then
            existing="$(lsof -iTCP:"$PORT" -sTCP:LISTEN -t | tr '\n' ' ')"
            echo "✗ port ${PORT} is already in use by pid(s): ${existing}" >&2
            exit 1
        fi

        # VP chain worker の終了に巻き込まれないよう切り離して起動する
        (
            cd "$REPO_ROOT/apps/site"
            nohup env CREO_SITE_HTTP=1 bun run dev >>"$LOG_FILE" 2>&1 </dev/null &
            echo $! > "$PID_FILE"
        )
        new_pid="$(read_pid)"

        for _ in $(seq 1 60); do
            if http_ok; then
                echo "creo-ui demo: up (${URL}, pid=${new_pid}, log=${LOG_FILE})"
                exit 0
            fi
            if ! is_pid_alive "$new_pid"; then
                echo "✗ creo-ui demo exited early. Recent log:" >&2
                tail -n 30 "$LOG_FILE" >&2 || true
                rm -f "$PID_FILE"
                exit 1
            fi
            sleep 0.25
        done

        echo "✗ timed out waiting for ${URL} (pid=${new_pid}). Recent log:" >&2
        tail -n 30 "$LOG_FILE" >&2 || true
        exit 1
        ;;
    ps)
        pid="$(read_pid || true)"
        if http_ok; then
            if is_pid_alive "$pid"; then
                echo "creo-ui demo: running (${URL}, pid=${pid}, log=${LOG_FILE})"
            else
                echo "creo-ui demo: responding (${URL}, external process / no managed pid)"
            fi
            exit 0
        fi
        if is_pid_alive "$pid"; then
            echo "creo-ui demo: starting/unhealthy (pid=${pid}, log=${LOG_FILE})"
            exit 1
        fi
        rm -f "$PID_FILE"
        echo "creo-ui demo: stopped (${URL})"
        ;;
    down)
        pid="$(read_pid || true)"
        if is_pid_alive "$pid"; then
            stop_tree "$pid"
            rm -f "$PID_FILE"
            echo "creo-ui demo: stopped (pid=${pid})"
            exit 0
        fi
        rm -f "$PID_FILE"
        echo "creo-ui demo: already stopped"
        ;;
    *)
        echo "usage: $0 <up|ps|down>" >&2
        exit 2
        ;;
esac
