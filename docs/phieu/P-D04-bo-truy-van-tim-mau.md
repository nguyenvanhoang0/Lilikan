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

Tệp mẫu và bộ kiểm Python xếp hạng khớp dấu trước và giữ thứ tự theo vị trí kho trong mỗi hạng. Bộ thử đối chiếu với N5 kiểm thứ tự các hạng trước, rồi so tập kèm số lần xuất hiện của `(Doc, đoạn, offset UTF-16)` trong từng hạng. N5 xếp kết quả theo P-C12.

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

- Đã đọc 6/6 mục bước + 4/4 mục phiếu.
- **Đọc thêm** Phạm vi sửa, Hợp đồng, Nghiệm thu, Không làm, Bàn giao (P-D04) để giữ phạm vi. Đặc tả 17 §6.2, bất biến phạm vi và Đã chốt (P-C12), `resolve_doc` và bộ thử ca 10 để đối chiếu revision. Hai mục biên `unicode_mau.json` cho đầu vào. Quy tắc tài liệu, commit và duyệt trong `docs/AGENTS.md`, `AGENTS.md` và `duyet-pr.md` §§1–7 để tự duyệt.
- **B1** Revision công bố phải khớp tip bản chính đã lưu. Trước lưu chỉ khớp bản cũ (`TM-46`–`TM-47`). Trong lúc trễ loại cả hai bản (`TM-39`–`TM-40`), vẫn giữ Doc có tip khớp (`TM-45`). Khi bắt kịp chỉ khớp bản mới (`TM-48`–`TM-49`).
- **B2** Thiếu token trả rỗng trước khi dò đoạn (`TM-43`–`TM-44`). Dấu đi cùng chữ vẫn giữ offset gốc (`TM-10`–`TM-11`).
- **Hồi quy** `python3 docs/phat-trien/hop-dong/kiem_tim_mau.py` thoát 1 trên mã cũ: `TM-39` trả offset 18, `TM-48` trả rỗng, `TM-43`–`TM-44` báo `query has no words`. Sau sửa đạt 52 truy vấn, 43 kết quả, 15 truy vấn rỗng.
- **Góp ý khác** Loại Doc có ngữ cảnh chỉ mục cũ ở mọi phạm vi (`TM-50`–`TM-52`). Bỏ `TM-38` và nhân đôi nhãn ca 9 của `TM-37` làm bộ kiểm thoát 1 vì thiếu ID riêng. Chẩn đoán dùng tiếng Anh.
- **Dùng chung** P-C12 tra nhóm `ca_c12`. P-C15 dùng `TM-10`, `TM-11`, `TM-14`, `TM-15`, `TM-17` cho Unicode, `TM-31`, `TM-33` cho Doc đã dời, `TM-34`, `TM-36` cho bản chính. Mẫu giữ thứ tự vị trí kho trong từng hạng. Đối chiếu N5 theo thứ tự hạng và số lần xuất hiện của từng `(Doc, đoạn, offset UTF-16)`.
- **Kiểm tại máy** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (724 đạt, 3 bỏ qua), các bộ kiểm Python và `pnpm run check`, `lint`, `format:check` đều đạt. Kiểu TypeScript sinh khớp nguồn.
- **Còn mở** Duyệt vòng 2.
