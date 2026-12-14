# P-D04 · Bộ truy vấn tìm mẫu có đáp án độc lập

- **Làn** D · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** Claude
- **Cần có trước** [P-C12](P-C12-tim-co-dau-khong-dau-dung-unicode.md); **Mở khóa** P-C15

## Mục lục đọc

**4 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-D04`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.8. Văn bản Unicode và tiếng Việt: bất biến và bảng ca | 478–522 | 1.725 |
| 2 | `docs/phieu/P-C12-tim-co-dau-khong-dau-dung-unicode.md` | Bảng ca | 40–55 | 291 |
| 3 | `docs/phieu/P-D05-bo-chuoi-unicode-mau.md` | Mục tiêu | 20–23 | 65 |
| 4 | `docs/phat-trien/sqlite/README.md` | toàn tệp | 1–48 | 758 |

## Mục tiêu

Bộ dữ liệu mẫu cho tìm kiếm: một kho giả nhỏ (văn bản, ID Doc, đoạn) và danh sách truy vấn kèm **đáp án tính độc lập bằng Python** dùng `bo_dau.py` phiên bản 1 (không dùng mã Rust). P-C12, P-C15 và các bộ thử sau dùng chung để không mỗi nơi tự đặt đáp án.

## Nội dung cần làm

1. Tệp `docs/phat-trien/hop-dong/mau-tim/kho_mau.json`: 3 Truyện giả, mỗi Truyện vài Chương và Doc, mỗi Doc vài đoạn; có chữ NFC, NFD, không dấu, dấu chồng, emoji ZWJ, cụm vắt qua hai đoạn, Doc đã dời từ Truyện này sang Truyện khác, Doc hai nhánh (bản chính và bản cũ).
2. Tệp `docs/phat-trien/hop-dong/mau-tim/truy_van_mau.json`: mỗi truy vấn gồm `id`, `truy_van`, `pham_vi` (kho, Truyện hoặc Doc), `ket_qua_mong_doi` (danh sách `{doc_id, doan, offset_utf16}` theo thứ tự), `ghi_chu`.
3. Bộ kiểm Python stdlib `docs/phat-trien/hop-dong/kiem_tim_mau.py`: tính lại **toàn bộ** đáp án từ `kho_mau.json` bằng `bo_dau.py` (khớp chuỗi theo quy tắc ghi ở §6.8), so với `ket_qua_mong_doi`; thêm vào CI cùng nhóm với `kiem_hop_dong.py`.
4. Mỗi nhóm ca của bảng ca P-C12 có ít nhất 2 truy vấn, kèm 1 truy vấn không ra kết quả cố ý (không dấu quá ngắn, cụm vắt ranh giới đoạn).
5. Cập nhật `docs/phat-trien/hop-dong/README.md` một đoạn mô tả bộ mẫu.

## Phạm vi sửa

`docs/phat-trien/hop-dong/mau-tim/` (mới), `docs/phat-trien/hop-dong/kiem_tim_mau.py` (mới), `docs/phat-trien/hop-dong/README.md` (một đoạn), `.github/workflows/kiem.yml` (một dòng chạy bộ kiểm, ghi lý do trong PR). Không chạm `crates/`, `app/`, `src-tauri/`.

## Hợp đồng

Không đổi hợp đồng. Tệp mẫu là dữ liệu kiểm; thứ tự kết quả của mẫu theo quy tắc xếp hạng đã ghi ở P-C12 (khớp có dấu trước, rồi vị trí).

## Dữ liệu

Không migration.

## Miền hỗ trợ

- Trong miền: tiếng Việt NFC và NFD, dấu chồng, ZWJ, cặp thay thế như P-C12.
- **Ngoài miền:** hiệu năng và kho lớn (đợt 5); mã hóa cũ.

## Tiến độ

- [x] Kho mẫu và truy vấn mẫu
- [x] Bộ kiểm tính độc lập; đưa vào CI
- [x] Ghi Bàn giao (tên truy vấn mà P-C12 và P-C15 dùng)

## Nghiệm thu

- [x] Bộ kiểm Python chạy trong CI, tính đáp án không đọc `ket_qua_mong_doi` trước khi so
- [x] Mọi nhóm ca của P-C12 có truy vấn; có ca âm
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Mã Rust của tìm; mở đúng bản hoặc đoạn (P-C15); đo hiệu năng.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 4/4 mục phiếu.
- **Đọc thêm** `bo_dau.py`, P-C12 (Bất biến, Đã chốt, Bàn giao), `search_query` ở `n5_search/query.rs` và `analyzer.rs` để mẫu khớp đúng cách tìm cụm FTS5, mỗi đoạn một kết quả; cấu trúc `bo_dau_mau.json`, `unicode_mau.json`.
- **Đã xong** `mau-tim/kho_mau.json` (3 Truyện, 7 Chương, 12 Doc), `mau-tim/truy_van_mau.json` (42 truy vấn, 9 ca âm), `kiem_tim_mau.py` tính lại toàn bộ đáp án trên bản đã bỏ `ket_qua_mong_doi` rồi mới so, chặn thiếu nhóm ca, thiếu loại chữ, tiêu đề trúng truy vấn. CI thêm một bước ở job tài liệu. `hop-dong/README.md` chưa có nên tạo mới với đoạn mô tả.
- **Truy vấn cho P-C12** ca 1 `TM-01`…`TM-09`; ca 2 `TM-10`…`TM-16`; ca 3 `TM-10`, `TM-11`, `TM-17`, `TM-18`; ca 4 `TM-19`…`TM-21`; ca 5 `TM-14`, `TM-22`, `TM-23`; ca 6 `TM-24`…`TM-26`; ca 7a `TM-27`…`TM-29`; ca 7b `TM-30`…`TM-33`; ca 8 `TM-34`…`TM-36`; ca 9 `TM-37`, `TM-38`; ca 10 `TM-39`, `TM-40`; phạm vi Doc `TM-41`, `TM-42`.
- **Truy vấn cho P-C15** mở đúng đoạn và offset sau NFD, ZWJ, ngoài BMP: `TM-10`, `TM-11`, `TM-14`, `TM-15`, `TM-17`; Doc đã dời `TM-31`, `TM-33`; bản chính `TM-34`, `TM-36`.
- **Kiểm** Đáp án gõ tay, bộ kiểm tính lại: lệch 1 (`TM-25`, tay 24, máy 23; đếm lại tay đúng 23). Đối chiếu thêm bằng FTS5 thật `unicode61 remove_diacritics 0` (nháp, ngoài repo): cùng tập, thứ tự, vị trí từ. Tám kiểu làm hỏng mẫu đều cho mã thoát 1. `kiem_tra.py`, `kiem_hop_dong.py`, `kiem_bo_tep.py`, mọi `tools/check_*.py` đạt. Không chạm Rust; `cargo clippy`, `cargo test` không chạy được ở máy phiên vì thiếu `gdk-3.0`, CI xem trên PR.
- **Còn mở** Duyệt vòng 1.
- **Tiêu hao** Một phiên, khoảng 9 phút. Hạn mức 5 giờ không đo được; ngữ cảnh cao nhất ước khoảng 90k.
- **Câu hỏi cho chủ dự án** (1) Trong cùng hạng có dấu, mẫu xếp theo vị trí kho như phiếu ghi, còn `search_query` xếp theo điểm FTS: bộ thử Rust so theo tập trong từng hạng, hay đổi lõi sang xếp theo vị trí? (2) Ca 7a ở phạm vi kho và Doc chưa chốt; mẫu không có truy vấn chạm Doc này, bộ kiểm chặn.
