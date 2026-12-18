# P-C18 · Tìm kiếm: lọc Loại bản thảo trước giới hạn và trả số đếm toàn phạm vi

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** `search_query` (lệnh, kiểu TS sinh), màn B5 của [P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md), [P-B29](P-B29-noi-man-tim-lenh-that.md).
- **Bản sửa của** Không có. Tách từ dòng Cần chốt (a), (b) của P-B27, chủ dự án chốt 18/12.

- **Làn** C · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-B29](P-B29-noi-man-tim-lenh-that.md)

## Mục lục đọc

**3 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C18`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 30–240 | 30–240 | 848 |
| 2 | `docs/thiet-ke/van-ban/B5-Tim-toan-kho.md` | Kết quả và số đếm | 69–87 | 381 |
| 3 | `docs/phieu/P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md` | Miền hỗ trợ › khối Đã chốt 18/12 | 59–67 | 177 |

## Mục tiêu

Dòng đếm của màn Tìm đúng khi kết quả vượt giới hạn: phạm vi có 120 đoạn khớp ở 7 Chương (trên 40) và 3 Nháp, giới hạn 50, lọc «Chương» → trả 50 hit, `segments` 120 − số đoạn của Nháp, `chapters_matched` 7, `chapters_in_scope` 40.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` (query và bộ thử). Kiểu TS sinh lại nếu đổi kiểu công khai.

## Hợp đồng

- `SearchQueryReq` thêm `doc_kinds: Option<Vec<DocKind>>` theo `[n5.search] doc_kind` (`chapter`, `draft`); `None` là cả hai. Lọc trong lõi, trước khi cắt `limit`. Hit không phải Doc (hồ sơ Wiki…) không bị lọc bởi trường này.
- Kết quả thêm `counts`: `segments` (tổng đoạn Doc khớp sau lọc), `chapters_matched` (số Chương có ít nhất một đoạn khớp), `chapters_in_scope` (số Chương chưa Lưu trữ trong phạm vi, mẫu số), `drafts_matched` (số Nháp có khớp; không vào mẫu số). Tính trên toàn phạm vi trong cùng ảnh chụp đọc với danh sách hit, không trên phần đã cắt.
- Tên kiểu Rust người làm chọn; tên trường JSON đúng như trên (`lenh_nen_v0.toml`, TL 18/12). Không đổi `SearchHit`.

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-04). Chỉ mục đang dựng lại: số đếm theo chỉ mục hiện có như danh sách hit, không chờ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Lọc Loại bản thảo trong truy vấn
- [ ] Số đếm toàn phạm vi
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu: giới hạn 50, 120 đoạn khớp → 50 hit, số đếm đúng toàn phạm vi; lọc `chapter` không còn hit Nháp và `drafts_matched` = 0.
- [ ] Lọc `draft` khi 60 hit Chương đứng trước hit Nháp trong thứ tự xếp: vẫn trả đủ hit Nháp (lọc trước giới hạn).
- [ ] Chương đã Lưu trữ không vào `chapters_in_scope`; phạm vi Quyển chỉ đếm Chương của Quyển đó.
- [ ] Truy vấn rỗng: không hit, mọi số đếm 0.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giờ cập nhật chỉ mục; «n chỗ khớp trong đoạn»; Toàn kho; lệnh Tauri (P-B29); giao diện (P-B27).

## Bàn giao
