#!/usr/bin/env bash
# Gắn nhãn trạng thái cho PR, chạy được từ nhánh bất kỳ vì luôn dùng công cụ ở main:
#   git fetch -q origin main && git show origin/main:docs/quy-trinh/cong-cu/nhan.sh | bash -s -- <số PR>
# Lỗi thì chỉ báo một dòng: nhãn để dễ theo dõi, không được làm phiên dừng.
set -u
tree="${TMPDIR:-/tmp}/lilikan-nhan"
run() {
  git worktree prune
  if [ -e "$tree/.git" ]; then
    git -C "$tree" switch -q --detach origin/main
  else
    git worktree add -q --force --detach "$tree" origin/main
  fi && python3 "$tree/docs/quy-trinh/cong-cu/hang_viec.py" nhan "$@"
}
run "$@" || echo "Chưa gắn được nhãn, bỏ qua và làm tiếp."
