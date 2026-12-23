#!/usr/bin/env bash
# Quyết định job Rust và Giao diện có cần chạy không (quyết định 08/12).
# PR chỉ sửa tài liệu (docs/ ngoài sqlite/, hop-dong/, tệp .md ở gốc, mẫu PR) thì ghi ma=false:
# các bước của hai job được bỏ qua, job vẫn báo đạt nên bảo vệ nhánh không chờ.
# Nhánh báo cáo định kì chỉ có Markdown ở bao-cao-*/, tong-hop-bao-cao/, ket-qua-kiem-tra-quan-trong/ cũng tính là
# tài liệu (chủ dự án đồng ý 23/12). Tệp khác đuôi trong các thư mục đó vẫn tính là mã.
# docs/phat-trien/sqlite/ và docs/phat-trien/hop-dong/ được mã nhúng lúc biên dịch, nên vẫn tính là mã.
# Push vào main luôn chạy đủ.
set -euo pipefail

out="${GITHUB_OUTPUT:-/dev/stdout}"
if [ "${GITHUB_EVENT_NAME:-}" != "pull_request" ]; then
  echo "ma=true" >> "$out"
  exit 0
fi

# Với pull_request, actions/checkout lấy commit gộp thử của PR vào nhánh đích: cha thứ nhất là đầu nhánh
# đích, nên HEAD^1..HEAD là đúng phần PR đổi (cần checkout với fetch-depth: 2).
changed=$(git diff --name-only HEAD^1 HEAD 2>/dev/null || true)
if [ -z "$changed" ]; then
  # Không xác định được thay đổi: chạy đủ cho chắc.
  echo "ma=true" >> "$out"
  exit 0
fi

code=false
while IFS= read -r path; do
  case "$path" in
    docs/phat-trien/sqlite/*|docs/phat-trien/hop-dong/*) code=true ;;
    docs/*) ;;
    .github/pull_request_template.md) ;;
    bao-cao-*/*.md|tong-hop-bao-cao/*.md|ket-qua-kiem-tra-quan-trong/*.md) ;;
    */*) code=true ;;
    *.md) ;;
    *) code=true ;;
  esac
done <<< "$changed"

echo "ma=$code" >> "$out"
if [ "$code" = false ]; then
  echo "Chỉ đổi tài liệu, bỏ qua bước biên dịch và bộ thử:" >&2
  echo "$changed" >&2
fi
