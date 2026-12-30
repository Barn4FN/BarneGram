#!/usr/bin/env bash
# Smoke test only on a fresh GitHub-hosted virtual display.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && "${RUNNER_ENVIRONMENT:-}" == github-hosted && -n "${DISPLAY:-}" ]]
exe=$(realpath "$1")
test -x "$exe"
export HOME
HOME="$(mktemp -d "$RUNNER_TEMP/barnegram-XXXXXX")"
export XDG_CONFIG_HOME="$HOME/.config" XDG_DATA_HOME="$HOME/.local/share"
export XDG_CACHE_HOME="$HOME/.cache" XDG_RUNTIME_DIR="$HOME/runtime"
export QT_QPA_PLATFORM=xcb LIBGL_ALWAYS_SOFTWARE=1
mkdir -p -m 700 "$XDG_RUNTIME_DIR" "$HOME/profile"
cd "$HOME"
"$exe" -noupdate -workdir "$HOME/profile" >"$HOME/startup.log" 2>&1 &
app=$!
finish() {
    kill "$app" 2>/dev/null || true
    wait "$app" 2>/dev/null || true
}
trap finish EXIT
for t in {1..60}; do
    if ! kill -0 "$app" 2>/dev/null; then
        echo 'BarneGram exited before showing a window.'
        grep -Ei 'error|failed|cannot|could not|missing|library|undefined symbol' "$HOME/startup.log" | tail -12 || true
        exit 1
    fi
    if xwininfo -root -tree | grep -Ei '(BarneGram|Telegram).*[3-9][0-9]{2,}x[3-9][0-9]{2,}|(BarneGram|Telegram).*[0-9]{4}x[0-9]{3,}' >/dev/null; then
        sleep 3
        kill -0 "$app"
        echo 'The full Qt desktop window opened under Xvfb.'
        exit 0
    fi
    sleep 1
done
echo 'The client did not show a desktop window within 60 seconds.'
exit 1
