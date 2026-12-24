#!/usr/bin/env bash
# Quyết định job nặng nào của CI cần chạy, theo tệp đã đổi (quyết định 08/12; chia theo loại 23/12, chủ dự án đồng ý 11:04).
# Kết quả ghi vào GITHUB_OUTPUT, mỗi dòng true hoặc false:
#   rust       chạy job Lõi Rust
#   giao_dien  chạy job Giao diện
#   ma         có ít nhất một trong hai
#
# Loại thay đổi:
#   tài liệu, phiếu, báo cáo định kì       không job nặng nào
#   chỉ app/                               Giao diện
#   chỉ crates/, src-tauri/, Cargo.*       Lõi Rust
#   còn lại, gồm cả tệp chưa biết loại     cả hai
# docs/phat-trien/sqlite/ và docs/phat-trien/hop-dong/ được mã nhúng lúc biên dịch nên tính là mã, chạy cả hai.
# Không xác định được thay đổi thì chạy đủ.
#
# Pull request: so commit gộp thử với nhánh đích. Push vào main: so với lượt main xanh gần nhất (23/12, chủ dự án đồng ý
# 13:45), không so với commit trước: lượt ở giữa có thể đã đỏ, hoặc bị lượt mới hơn thay khi còn xếp hàng. Nhờ vậy
# main chỉ xanh khi phần mã đỏ trước đó đã chạy lại và đạt. Sự kiện khác (chạy tay): chạy đủ.
set -euo pipefail

out="${GITHUB_OUTPUT:-/dev/stdout}"
event="${GITHUB_EVENT_NAME:-}"

report() {
  {
    echo "rust=$1"
    echo "giao_dien=$2"
    if [ "$1" = true ] || [ "$2" = true ]; then echo "ma=true"; else echo "ma=false"; fi
  } >> "$out"
}

full() {
  echo "Chạy đủ: $1" >&2
  report true true
  exit 0
}

# Không gộp đổi tên thành một dòng: dời tệp mã sang docs/ vẫn phải thấy đường dẫn cũ.
changed_between() {
  git -c core.quotePath=false diff --no-renames --name-only "$1" "$2"
}

case "$event" in
  pull_request)
    # actions/checkout lấy commit gộp thử của PR vào nhánh đích: cha thứ nhất là đầu nhánh đích (fetch-depth: 2).
    changed=$(changed_between HEAD^1 HEAD 2>/dev/null) || full "không đọc được thay đổi của PR"
    ;;
  push)
    [ -n "${GH_TOKEN:-}" ] || full "push không có quyền đọc các lượt trước"
    # Lượt đỏ và lượt đã hủy không tính: phần mã của chúng phải chạy lại ở lượt này.
    last=$(gh api "repos/$GITHUB_REPOSITORY/actions/workflows/kiem.yml/runs?branch=main&event=push&status=success&per_page=1" \
      --jq '[.workflow_runs[] | select(.conclusion == "success")][0].head_sha // ""') \
      || full "không đọc được các lượt của main"
    [ -n "$last" ] || full "main chưa có lượt nào xanh"
    git fetch --quiet --depth=1 origin "$last" || full "không tải được commit $last"
    changed=$(changed_between "$last" HEAD) || full "không so được với commit $last"
    ;;
  *)
    full "sự kiện «$event»"
    ;;
esac

[ -n "$changed" ] || [ "$event" = push ] || full "PR không có tệp nào đổi"

rust=false
giao_dien=false
while IFS= read -r path; do
  case "$path" in
    "") ;;
    docs/phat-trien/sqlite/*|docs/phat-trien/hop-dong/*) rust=true; giao_dien=true ;;
    docs/*) ;;
    .github/pull_request_template.md) ;;
    bao-cao-*/*.md|tong-hop-bao-cao/*.md|ket-qua-kiem-tra-quan-trong/*.md) ;;
    # Kiểu sinh từ Rust và tệp của app mà mã Rust đọc (tools/test_ci_scope.py dò danh sách này).
    app/src/lib/types/gen/*|app/src/lib/bridge/gen/*) rust=true; giao_dien=true ;;
    app/src/lib/i18n/vi.json|app/src/lib/samples/workspace.json|app/src/lib/editor/content-schema.json) rust=true; giao_dien=true ;;
    app/*) giao_dien=true ;;
    crates/*|src-tauri/*|Cargo.toml|Cargo.lock) rust=true ;;
    */*) rust=true; giao_dien=true ;;
    *.md) ;;
    *) rust=true; giao_dien=true ;;
  esac
done <<< "$changed"

echo "Lõi Rust: $rust · Giao diện: $giao_dien · theo các tệp:" >&2
echo "$changed" >&2
report "$rust" "$giao_dien"
