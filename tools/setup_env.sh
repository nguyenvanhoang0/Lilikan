#!/usr/bin/env bash
# Dựng môi trường làm phiếu trên Linux (phiên AI trên đám mây, máy dev), chạy lại nhiều lần không hỏng.
# Quyết định 08/12: mỗi phiên đợt đầu tự cài GTK/WebKit, Chromium, pnpm theo cách riêng và hay vấp
# (thiếu thư viện, Chromium lệch bản, lệnh treo). Lệnh này làm một lần, ghi dấu theo lockfile để lần sau bỏ qua.
#
#   bash tools/setup_env.sh          dựng đủ: thư viện hệ thống, Rust, pnpm, gói app, Chromium
#   bash tools/setup_env.sh --no-ui  bỏ phần app (phiếu chỉ sửa lõi Rust)
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
with_ui=true
[ "${1:-}" = "--no-ui" ] && with_ui=false

stamp_dir="${XDG_CACHE_HOME:-$HOME/.cache}/lilikan-setup"
mkdir -p "$stamp_dir"
key=$(cat Cargo.lock app/pnpm-lock.yaml app/package.json 2>/dev/null | sha256sum | cut -c1-16)
stamp="$stamp_dir/$key-$with_ui"
if [ -f "$stamp" ]; then
  echo "Môi trường đã dựng cho lockfile hiện tại ($key), bỏ qua."
  exit 0
fi

step() { echo "== $*"; }
run() { timeout "${STEP_TIMEOUT:-900}" "$@"; }

if [ "$(uname -s)" = Linux ] && command -v apt-get >/dev/null; then
  pkgs="libwebkit2gtk-4.1-dev build-essential libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev"
  missing=$(for p in $pkgs; do dpkg -s "$p" >/dev/null 2>&1 || echo "$p"; done)
  if [ -n "$missing" ]; then
    step "Thư viện hệ thống cho Tauri: $missing"
    sudo_cmd=""
    [ "$(id -u)" -ne 0 ] && sudo_cmd="sudo"
    run $sudo_cmd apt-get update -qq
    # shellcheck disable=SC2086
    run $sudo_cmd apt-get install -y -qq $missing
  fi
fi

if ! command -v cargo >/dev/null; then
  echo "Thiếu Rust (cargo). Cài rustup rồi chạy lại." >&2
  exit 1
fi
step "Rust: $(cargo --version)"
rustup component list --installed 2>/dev/null | grep -q clippy || run rustup component add clippy rustfmt

if command -v python3 >/dev/null; then
  python3 -c "import jsonschema, referencing" 2>/dev/null \
    || run python3 -m pip install -q jsonschema referencing 2>/dev/null \
    || run python3 -m pip install -q --break-system-packages jsonschema referencing
fi

if $with_ui && [ -f app/package.json ]; then
  if ! command -v pnpm >/dev/null; then
    step "pnpm qua corepack"
    run corepack enable
  fi
  step "Gói app (pnpm install --frozen-lockfile)"
  (cd app && run pnpm install --frozen-lockfile --reporter=silent)
  step "Chromium cho Playwright (đúng bản của gói)"
  (cd app && run pnpm exec playwright install chromium >/dev/null)
fi

# Thư mục giao diện tối thiểu để tauri::generate_context! biên dịch được khi chưa build app.
mkdir -p app/dist
touch "$stamp"
echo "Xong. Dấu: $stamp"
