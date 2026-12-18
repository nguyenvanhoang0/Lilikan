# P-C18 · Tìm kiếm: lọc Loại bản thảo trước giới hạn và trả số đếm toàn phạm vi

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** `search_query` (lệnh, kiểu TS sinh), màn B5 của [P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md), [P-B29](P-B29-noi-man-tim-lenh-that.md).
- **Bản sửa của** Không có. Tách từ dòng Cần chốt (a), (b) của P-B27, chủ dự án chốt 18/12. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`.

- **Làn** C · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Trạng thái** dang_lam · **Nhận** Nam349256
- **Cần có trước** —; **Mở khóa** [P-B29](P-B29-noi-man-tim-lenh-that.md)

## Mục lục đọc

**3 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C18`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 30–315 | 30–315 | 1.076 |
| 2 | `docs/thiet-ke/van-ban/B5-Tim-toan-kho.md` | Kết quả và số đếm | 69–87 | 381 |
| 3 | `docs/phieu/P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md` | Miền hỗ trợ › khối Đã chốt 18/12 | 59–67 | 177 |

## Mục tiêu

Dòng đếm của màn Tìm đúng khi kết quả vượt giới hạn: phạm vi có 120 đoạn khớp ở 7 Chương (trên 40) và 3 Nháp, giới hạn 50, lọc «Chương» → trả 50 hit, `segments` 120 − số đoạn của Nháp, `chapters_matched` 7, `chapters_in_scope` 40.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` (query, `resolve_doc` và bộ thử). Kiểu TS sinh lại nếu đổi kiểu công khai.

## Hợp đồng

- `SearchQueryReq` thêm `doc_kinds: Option<Vec<SearchDocKind>>` theo `[n5.search] doc_kind` (`chapter`, `draft`). Kiểu riêng `SearchDocKind` (TL 18/12), không dùng `n3_editor::DocKind` (prose, outline, material, body). `chapter` là Doc `prose` vai `main` hoặc `part` trong `chapter_docs`; `draft` là Doc `prose` chỉ đặt ở `doc_placements`, không thuộc Chương nào. Doc dàn ý, tư liệu và Doc vai `translation` không thuộc giá trị nào: có `doc_kinds` thì bị lọc bỏ, `None` thì giữ như hiện nay; không vào `counts` trong mọi trường hợp. Lọc trong lõi, trước khi cắt `limit`. Hit không phải Doc (hồ sơ Wiki…) không bị lọc bởi trường này.
- Hit của Doc thuộc Chương đã Lưu trữ bị bỏ khỏi danh sách hit và mọi số đếm, cùng điều kiện với mẫu số. Hiện `resolve_doc` chỉ lọc `lifecycle` của Doc, không lọc Chương; sửa ở đó (TL 18/12).
- Kết quả thêm `counts`: `segments` (tổng đoạn Doc khớp sau lọc), `chapters_matched` (số Chương có ít nhất một đoạn khớp), `chapters_in_scope` (số Chương chưa Lưu trữ trong phạm vi, mẫu số; không đổi theo `doc_kinds` hay điều kiện khác, B5 sửa theo nghĩa này), `drafts_matched` (số Nháp có khớp; không vào mẫu số). Tính trên toàn phạm vi trong cùng ảnh chụp đọc với danh sách hit, không trên phần đã cắt.
- Tên kiểu Rust của `counts` người làm chọn; tên trường JSON đúng như trên (`lenh_nen_v0.toml`, TL 18/12). Không đổi `SearchHit`.

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-04). Chỉ mục đang dựng lại: số đếm theo chỉ mục hiện có như danh sách hit, không chờ.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Lọc Loại bản thảo trong truy vấn
- [x] Số đếm toàn phạm vi
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu: giới hạn 50, 120 đoạn khớp → 50 hit, số đếm đúng toàn phạm vi; lọc `chapter` không còn hit Nháp và `drafts_matched` = 0.
- [x] Lọc `draft` khi 60 hit Chương đứng trước hit Nháp trong thứ tự xếp: vẫn trả đủ hit Nháp (lọc trước giới hạn).
- [x] Chương đã Lưu trữ không vào `chapters_in_scope`; phạm vi Quyển chỉ đếm Chương của Quyển đó.
- [x] Một Chương đã Lưu trữ có đoạn khớp (Doc của nó vẫn `active`): không có hit, `chapters_matched` và `segments` không tính.
- [x] Doc dàn ý của Chương 2 có đoạn khớp: lọc `chapter` không trả hit này; `segments` không tính nó.
- [x] Truy vấn rỗng: không hit, mọi số đếm 0.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giờ cập nhật chỉ mục; «n chỗ khớp trong đoạn»; Toàn kho; lệnh Tauri (P-B29); giao diện (P-B27).

## Bàn giao
