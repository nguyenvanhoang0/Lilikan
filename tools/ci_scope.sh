#!/usr/bin/env bash
# Quyết định job nặng nào của CI cần chạy, theo tệp đã đổi (quyết định 08/12; chia theo loại 23/12, chủ dự án đồng ý 11:04).
# Kết quả ghi vào GITHUB_OUTPUT, mỗi dòng true hoặc false:
#   rust       chạy job Lõi Rust
#   giao_dien  chạy job Giao diện
#   ma         có ít nhất một trong hai
#   giao_dien_windows, rust_windows   job đó có chạy thêm trên Windows không (30/12, chủ dự án đồng ý 22:28)
#   nhap       job nặng bị bỏ qua vì PR còn nháp (1/1/2027, chủ dự án đồng ý 14:51)
#
# Windows: PR nộp duyệt chỉ chạy Giao diện trên Linux; Lõi Rust thêm Windows khi chạm phần kho, tệp. Lượt đủ
# hai hệ điều hành chạy một lần ở đợt gộp (nhánh lam/TL-ghep-dot-*), ở main, khi chạy tay, ở PR gắn nhãn `chạy-đủ`, và ở PR đổi
# cách dựng hay cách chạy bộ thử. Job Tauri (windows-latest) luôn chạy cùng Lõi Rust.
#
# PR nộp duyệt còn được chọn tệp thử giao diện theo màn đã sửa: tools/ci_specs.py (P-C51).
#
# PR nháp không chạy job nặng nào; chuyển sang xin duyệt thì CI tự chạy lại, đủ như trên. Muốn PR nháp chạy như PR
# nộp duyệt thì gắn nhãn `giữ-ci`, thêm cả Windows thì `chạy-đủ`; PR đo có `[đo …]` ở tiêu đề cũng chạy.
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
    echo "rust_windows=$3"
    echo "giao_dien_windows=$4"
    echo "nhap=${5:-false}"
    if [ "$1" = true ] || [ "$2" = true ]; then echo "ma=true"; else echo "ma=false"; fi
  } >> "$out"
}

full() {
  echo "Chạy đủ: $1" >&2
  report true true true true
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

# Đợt gộp và PR gắn nhãn chạy đủ cả Windows. Nhãn và trạng thái nháp đọc từ GitHub lúc chạy: gắn nhãn rồi bấm
# «Re-run all jobs» là đủ, không cần commit mới. Không đọc được thì chạy đủ, cả Windows.
every_os=true
draft=false
if [ "$event" = pull_request ]; then
  case "${GITHUB_HEAD_REF:-}" in
    lam/TL-ghep-dot-*) ;;
    *)
      if pull=$(gh api "repos/$GITHUB_REPOSITORY/pulls/${PR_NUMBER:-}" \
        --jq '"draft=\(.draft)", "title=\(.title)", (.labels[] | "label=\(.name)")'); then
        if ! grep -qxF 'label=chạy-đủ' <<< "$pull"; then
          every_os=false
          if grep -qxF 'draft=true' <<< "$pull" && ! grep -qxF 'label=giữ-ci' <<< "$pull" \
            && ! grep -q '^title=.*\[đo ' <<< "$pull"; then
            draft=true
          fi
        fi
      fi
      ;;
  esac
fi

[ -n "$changed" ] || [ "$event" = push ] || full "PR không có tệp nào đổi"

rust=false
giao_dien=false
rust_windows=$every_os
giao_dien_windows=$every_os
while IFS= read -r path; do
  case "$path" in
    "") ;;
    docs/phat-trien/sqlite/*|docs/phat-trien/hop-dong/*) rust=true; giao_dien=true ;;
    docs/*) ;;
    # Dữ liệu chung của lõi thật và cầu mẫu: phiếu mới đặt tệp ở đây, không thêm dòng vào công cụ này nữa.
    app/tests/fixtures/*.json) rust=true; giao_dien=true ;;
    .github/pull_request_template.md) ;;
    bao-cao-*/*.md|tong-hop-bao-cao/*.md|ket-qua-kiem-tra-quan-trong/*.md) ;;
    # Kiểu sinh từ Rust và tệp của app mà mã Rust đọc (tools/test_ci_scope.py dò danh sách này).
    app/src/lib/types/gen/*|app/src/lib/bridge/gen/*) rust=true; giao_dien=true ;;
    app/tests/support/idea-search-cases.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/versions-last-day.json) rust=true; giao_dien=true ;;
    app/src/lib/editor/word-count-cases.json) rust=true; giao_dien=true ;;
    app/src/lib/i18n/vi.json|app/src/lib/samples/workspace.json|app/src/lib/editor/content-schema.json) rust=true; giao_dien=true ;;
    app/tests/backup-journal.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-e57/local-settings.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-k20/citation-list.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-g74/empty-volume-place.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-f76/profile-terms.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-g91/term-copy.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-a90/package-export.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-g46/import-leftovers.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-g69/story-settings.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-f88/vault-registry.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-g75/idea-steps.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-c47/vault-steps.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-f57/progress-steps.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-g80/volume-moves.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-f51/goal-steps.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-e42/proposition-steps.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-g47/paragraph-moves.json) rust=true; giao_dien=true ;;
    app/src/lib/editor/word-count-cases.json) rust=true; giao_dien=true ;;
    app/tests/fixtures/p-f49/note-steps.json) rust=true; giao_dien=true ;;
    app/*) giao_dien=true ;;
    crates/*|src-tauri/*|Cargo.toml|Cargo.lock) rust=true ;;
    */*) rust=true; giao_dien=true ;;
    *.md) ;;
    *) rust=true; giao_dien=true ;;
  esac
  case "$path" in
    # Cách dựng, cách chạy bộ thử.
    .github/pull_request_template.md) ;;
    .github/*) rust_windows=true; giao_dien_windows=true ;;
    app/package.json|app/pnpm-lock.yaml|app/playwright.config.*|app/vite.config.*) giao_dien_windows=true ;;
    Cargo.toml|Cargo.lock|*/Cargo.toml|rust-toolchain*|.cargo/*) rust_windows=true ;;
    # Hệ tệp, đường dẫn, khóa tệp: chỗ Windows khác Linux.
    crates/lilikan-core/src/common/*|crates/lilikan-core/src/foundation/n1_vault/*) rust_windows=true ;;
    crates/lilikan-core/src/foundation/n2_library/images*|crates/lilikan-core/src/foundation/n5_search/*) rust_windows=true ;;
    crates/lilikan-core/src/foundation/n6_framework/diagnostics/*|crates/lilikan-core/src/foundation/n6_framework/session_recorder*) rust_windows=true ;;
  esac
done <<< "$changed"

echo "Lõi Rust: $rust (Windows: $rust_windows) · Giao diện: $giao_dien (Windows: $giao_dien_windows) · theo các tệp:" >&2
echo "$changed" >&2
if [ "$draft" = true ] && { [ "$rust" = true ] || [ "$giao_dien" = true ]; }; then
  echo "PR còn nháp: bỏ qua các job trên, chạy khi chuyển sang xin duyệt." >&2
  report false false false false true
  exit 0
fi
report "$rust" "$giao_dien" "$rust_windows" "$giao_dien_windows"
