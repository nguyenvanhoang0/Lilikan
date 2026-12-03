#!/usr/bin/env python3
"""Bộ bỏ dấu tham chiếu cho tìm kiếm tiếng Việt · phiên bản bộ phân tích 1.

Lõi Rust phải cho kết quả giống hệt hàm này trên bo_dau_mau.json (bộ kiểm chạy các ca đó).

Quy tắc phiên bản 1
  giu_dau(s)  → NFC(s). Ghi vào search_postings.body và dùng cho truy vấn có dấu.
  bo_dau(s)   → NFC(lower(thay_d(bỏ_dấu_kết_hợp(NFD(s))))). Ghi vào body_folded và dùng cho truy vấn không dấu.
     bỏ_dấu_kết_hợp: bỏ mọi ký tự loại Mn (dấu kết hợp không chiếm chỗ) sau khi tách NFD.
     thay_d: đ → d, Đ → D. Cần riêng vì U+0111/U+0110 không tách được bằng NFD,
             nên tokenizer unicode61 (kể cả remove_diacritics 2) không quy về d.
     lower: chữ thường theo Unicode (Rust: char::to_lowercase), không dùng casefold.
  co_dau(q)   → True nếu bo_dau(q) khác lower(giu_dau(q)). Truy vấn có dấu tra cột body (đúng dấu),
                truy vấn không dấu tra body_folded.
Tokenizer FTS5 giữ 'unicode61 remove_diacritics 0' cho cả hai cột: việc bỏ dấu làm trước, ở đây.
Đổi bất kỳ bước nào thì tăng tham_so_mac_dinh.toml [tim] phien_ban_bo_phan_tich và dựng lại chỉ mục.
"""
import unicodedata

PHIEN_BAN = 1
_D = str.maketrans({'đ': 'd', 'Đ': 'D'})


def giu_dau(s: str) -> str:
    return unicodedata.normalize('NFC', s)


def bo_dau(s: str) -> str:
    t = unicodedata.normalize('NFD', s)
    t = ''.join(c for c in t if unicodedata.category(c) != 'Mn')
    return unicodedata.normalize('NFC', t.translate(_D).lower())


def co_dau(q: str) -> bool:
    return bo_dau(q) != giu_dau(q).lower()


if __name__ == '__main__':
    import json, sys
    for s in sys.argv[1:]:
        print(json.dumps({'vao': s, 'giu_dau': giu_dau(s), 'bo_dau': bo_dau(s), 'co_dau': co_dau(s)}, ensure_ascii=False))
