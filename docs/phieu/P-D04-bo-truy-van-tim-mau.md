# P-D04 · Bộ truy vấn tìm mẫu có đáp án độc lập

- **Làn** D · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Thường · **Trạng thái** dang_lam · **Nhận** Claude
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

- [ ] Kho mẫu và truy vấn mẫu
- [ ] Bộ kiểm tính độc lập; đưa vào CI
- [ ] Ghi Bàn giao (tên truy vấn mà P-C12 và P-C15 dùng)

## Nghiệm thu

- [ ] Bộ kiểm Python chạy trong CI, tính đáp án không đọc `ket_qua_mong_doi` trước khi so
- [ ] Mọi nhóm ca của P-C12 có truy vấn; có ca âm
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Mã Rust của tìm; mở đúng bản hoặc đoạn (P-C15); đo hiệu năng.

## Bàn giao

(Người làm điền khi xong)
