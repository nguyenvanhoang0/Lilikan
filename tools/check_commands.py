#!/usr/bin/env python3
"""So danh sách lệnh đăng ký ở src-tauri/src/main.rs với hợp đồng docs/phat-trien/hop-dong/lenh_nen_v0.toml (phiếu P-C43).

Dùng: python3 tools/check_commands.py · bộ thử: python3 -m unittest tools/test_check_boundaries.py

LD-01  Lệnh đã đăng ký phải có trong hợp đồng.
LD-02  Lệnh trong hợp đồng phải được đăng ký, trừ lệnh ở NOT_REGISTERED. Hàm gọi ở giao diện sinh từ hợp đồng nên lệnh
       thiếu ở vỏ vẫn gọi được lúc biên dịch và chỉ hỏng khi chạy.
LD-03  NOT_REGISTERED không giữ lệnh đã đăng ký, hay lệnh đã bỏ khỏi hợp đồng.
"""
import os, re, sys, tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Lệnh có trong hợp đồng mà vỏ chưa làm, và phiếu nhận. Đăng ký xong thì gỡ khỏi đây trong cùng PR.
NOT_REGISTERED = {
    'ed_note_add': 'P-G01',
    # Hai lệnh dưới chưa phiếu nào nhận phần đăng ký; mã ghi ở đây là phiếu đã để lại chúng.
    'tl_arc_list': 'P-E19',
    'search_index_rebuild': 'P-C13',
}


def registered_commands(source):
    code = re.sub(r'//[^\n]*|/\*.*?\*/', '', source, flags=re.S)
    names = []
    for block in re.findall(r'generate_handler!\s*\[(.*?)\]', code, re.S):
        names += [path.strip().rsplit('::', 1)[-1] for path in block.split(',') if path.strip()]
    return names


def compare(contract, registered, waiting):
    contract, registered = set(contract), set(registered)
    failures = [f'LD-01 {name} đăng ký ở main.rs mà không có trong lenh_nen_v0.toml' for name in registered - contract]
    failures += [f'LD-02 {name} có trong lenh_nen_v0.toml mà main.rs chưa đăng ký'
                 for name in contract - registered - set(waiting)]
    failures += [f'LD-03 {name} đã đăng ký, gỡ khỏi NOT_REGISTERED' for name in set(waiting) & registered]
    failures += [f'LD-03 {name} không còn trong hợp đồng, gỡ khỏi NOT_REGISTERED' for name in set(waiting) - contract]
    return sorted(failures)


def main():
    with open(os.path.join(ROOT, 'docs', 'phat-trien', 'hop-dong', 'lenh_nen_v0.toml'), 'rb') as file:
        contract = tomllib.load(file)['lenh']
    with open(os.path.join(ROOT, 'src-tauri', 'src', 'main.rs'), encoding='utf-8') as file:
        registered = registered_commands(file.read())
    # Đọc sai danh sách thì mọi lệnh đều «chưa đăng ký»; nói thẳng nguyên nhân thay vì in cả trăm dòng.
    failures = compare(contract, registered, NOT_REGISTERED) if registered else ['LD-01 không đọc được generate_handler!']
    print(f'Hợp đồng {len(contract)} lệnh · đăng ký {len(registered)} · chưa làm {len(NOT_REGISTERED)} · Lỗi {len(failures)}')
    for name in failures:
        print('  LỖI', name)
    sys.exit(1 if failures else 0)


if __name__ == '__main__':
    main()
