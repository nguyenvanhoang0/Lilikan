#!/usr/bin/env python3
"""Bộ bỏ dấu tham chiếu cho tìm kiếm tiếng Việt · phiên bản bộ phân tích 2.

Lõi Rust phải cho kết quả giống hệt hàm này trên bo_dau_mau.json (bộ kiểm chạy các ca đó).

Quy tắc phiên bản 2 (phiên bản 1 chưa có quy_cach_dat_dau; lõi còn giữ luật đó để đọc chỉ mục cũ, P-G16)
  giu_dau(s)  → quy_cach_dat_dau(NFC(s)). Ghi vào search_postings.body và dùng cho truy vấn có dấu.
     quy_cach_dat_dau: «òa», «òe», «ùy» (dấu thanh ở chữ đầu) thành «oà», «oè», «uỳ», mọi dấu thanh, giữ hoa thường.
     Chữ u sau q là phụ âm nên bỏ qua; chữ sau còn mang dấu kết hợp không ghép được cũng bỏ qua.
     Bảng cặp và ca chuẩn dùng chung với giao diện: dat_dau_mau.json.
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

PHIEN_BAN = 2
_D = str.maketrans({'đ': 'd', 'Đ': 'D'})


_TONES = '\u0300\u0301\u0303\u0309\u0323'
_SECOND_VOWELS = {'o': 'aAeE', 'u': 'yY'}


def quy_cach_dat_dau(s: str) -> str:
    # Nhận chuỗi NFC. Chỉ dời dấu thanh giữa hai chữ kề nhau nên số ký tự không đổi.
    out = list(s)
    for i in range(len(out) - 1):
        first = unicodedata.normalize('NFD', out[i])
        if len(first) != 2 or first[1] not in _TONES:
            continue
        base, tone = first
        if out[i + 1] not in _SECOND_VOWELS.get(base.lower(), ''):
            continue
        if base in 'uU' and i > 0 and out[i - 1] in 'qQ':
            continue
        if i + 2 < len(out) and unicodedata.category(out[i + 2]) == 'Mn':
            continue
        out[i], out[i + 1] = base, unicodedata.normalize('NFC', out[i + 1] + tone)
    return ''.join(out)


def giu_dau(s: str) -> str:
    return quy_cach_dat_dau(unicodedata.normalize('NFC', s))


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
