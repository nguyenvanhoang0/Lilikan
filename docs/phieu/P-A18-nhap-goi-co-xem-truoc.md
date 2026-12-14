# P-A18 · Nhập gói: kiểm và xem trước, chưa ghi

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N9) · **Trạng thái** dang_lam · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md); **Mở khóa** [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md) (rồi [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md), và P-B24)

> Tách từ P-A18 (cỡ L, 20 ca, 10 bất biến) ngày 14/12, vì [phieu-viec.md](../quy-trinh/phieu-viec.md) yêu cầu tách phiếu cỡ L trước khi giao. Ba phiếu nối nhau trong cùng mô-đun `n1_vault/import/`: P-A18 kiểm và xem trước (chưa ghi), P-A25 vùng tạm, hòa giải và ghi dữ liệu có biên nhận, P-A26 thử lại, hủy, dọn vùng tạm, lỗi hệ tệp và mốc Workspace. Số bất biến và ca trong từng phiếu đánh lại từ 1; chỗ nào ghi «ca gốc» là số của phiếu P-A18 trước khi tách. Phiếu này giữ mã P-A18 cho bước 1.

## Mục lục đọc

**5 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A18`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 602–619 | 725 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.2. Định dạng gói theo lô | 542–587 | 667 |
| 3 | `docs/phieu/P-A15-chup-bo-tep-va-hop-dong-bo-tep.md` | Bất biến | 26–39 | 563 |
| 4 | `docs/phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md` | Bàn giao › khối Quyết định 11/12 (TL, chủ dự án đồng ý) | 87–94 | 180 |
| 5 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–42 | 2.293 |

Ngoài bảng: Bàn giao của P-A15 và P-A17 sau khi gộp (chữ ký hàm lõi, không mở lại mã, theo [phien-code.md](../quy-trinh/phien-code.md) §3); `docs/phat-trien/sqlite/danh_muc_ma.toml` `[n1.package]` (`import_decision`, `import_source`).

## Mục tiêu

Bước 1 của nhập một gói định dạng phiên bản 2 vào **kho đã có**: kiểm gói và xem trước, chưa ghi. Gói không đọc được, vượt giới hạn giải nén hay có đường dẫn thoát vùng tạm thì dừng ở đây. Bản xem trước nêu phạm vi, mốc, đích còn thiếu, mục trùng và xung đột định danh để tác giả quyết định ở P-A25. Kiểm bằng: xem trước một gói sạch vào kho trống → bản xem trước đúng và `workspace.sqlite3` giữ nguyên byte.

## Bất biến

1. **Xem trước không ghi.** Bước 1 chỉ đọc gói và kho; không chạm bảng nghiệp vụ. Ví dụ: xem trước gói 3 Chương → `vault_import_preview` trả phạm vi, mốc, đích thiếu, mục trùng; `workspace.sqlite3` giữ nguyên byte.
2. **Cùng ID revision, khác payload là xung đột định danh.** Không tự nhập, không cho `reuse`; báo ở bước xem trước. Ví dụ: `rev_77` có `content_key` khác → đánh dấu xung đột định danh (`conflict.state`, `detail.kind = "identity"`); chọn `copy` hoặc bỏ mục ở P-A25. (Bất biến gốc 4.)
3. **Gói không đọc được thì không ghi gì.** `io.unreadable` (hash sai, thiếu ảnh), `vault.format_newer` (phiên bản chưa hiểu), `io.legacy_encoding` (nội dung gói mang bảng mã cũ TCVN3, VNI-Windows). Ví dụ: gói thiếu 1 ảnh bắt buộc → không dòng nào thay đổi. (Bất biến gốc 8.)
4. **Giới hạn giải nén.** Gói vượt giới hạn tổng byte, số tệp hay tỷ lệ nén thì dừng ở bước 1, báo `io.unreadable` với `detail.reason = "limit"`; con số lấy từ `[goi] giai_nen_*` (8 GiB, 100.000 tệp, 20:1; MHT-13). (Bất biến gốc 9.)
5. **Đường dẫn tương đối an toàn.** Tên tệp trong gói không thoát ra ngoài vùng tạm (`..`, tuyệt đối, tên thiết bị Windows). Ví dụ: `assets/../../x` → từ chối ở bước 1. (Bất biến gốc 10.)

## Bảng ca

| # | Ca gốc | Thao tác | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|---|
| 1 | 1 | Xem trước gói sạch vào kho trống | không ngắt | Bản xem trước đúng; kho không đổi |
| 2 | 7 | Cùng ID revision khác payload | không ngắt | Báo xung đột định danh ở xem trước; không nhập mục đó |
| 3 | 10 | Gói thiếu 1 ảnh | không ngắt | `io.unreadable`; kho nguyên |
| 4 | 11 | Gói `format_version` 3 | không ngắt | `vault.format_newer`; kho nguyên |
| 5 | 13 | Gói có đường dẫn thoát vùng tạm | không ngắt | Từ chối ở bước 1 |
| 6 | 14 | Gói vượt giới hạn giải nén | không ngắt | Dừng ở bước 1 |
| 7 | 15 | Nội dung gói mang TCVN3 hoặc VNI-Windows | không ngắt | `io.legacy_encoding`; không ghi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (mô-đun mới: kiểm gói, xem trước) và bộ thử; một dòng `mod` ở `n1_vault/mod.rs`. Gọi `package/` (P-A15, bộ đọc kiểm hash). Không chạm `src-tauri/`, `app/`, migration. P-A25 và P-A26 thêm tệp vào cùng thư mục `import/`, nên đặt tên tệp theo bước (`preview.rs`, `limits.rs`, …) để hai phiếu sau không phải sửa tệp của phiếu này.

## Hợp đồng

Không đổi: lệnh `vault_import_preview` đã có; mã `import_decision`, `import_source`, lỗi `io.unreadable`, `io.legacy_encoding`, `vault.format_newer`, `conflict.state` đã có. Hàm lõi sau lệnh là việc của phiếu này; nối lệnh Tauri là P-B24.

## Dữ liệu

Không migration. Không ghi bảng nào.

## Miền hỗ trợ

- Trong miền: gói định dạng phiên bản 2 do P-A15 tạo; nhập vào kho cùng phiên bản schema; tiếng Việt Unicode hợp lệ.
- **Ngoài miền:** gói phiên bản cũ hoặc mới (báo, không ghi); TCVN3, VNI-Windows (phát hiện và báo, N9); `.docx`, `.md`, `.txt` làm nguồn nhập (phiếu nhập tệp riêng); nhập từ thư mục OneDrive hoặc Dropbox (MHT-09); gói bị chỉnh tay ngoài hợp đồng; đích bị thay lúc nhập (MHT-05).
- **Đã chốt (12/12, TL):**
  1. Dòng MHT cho N9 (TCVN3, VNI-Windows) là **MHT-13** trong `mien-ho-tro.md`.
  2. Giới hạn giải nén là ba tham số `[goi]`: `giai_nen_byte_toi_da` (8 GiB), `giai_nen_so_tep_toi_da` (100.000), `giai_nen_ti_le_toi_da` (20:1); người làm chỉ dùng.
  3. Xung đột định danh dùng `conflict.state` kèm `detail.kind = "identity"`, không thêm mã (mô tả đã ghi ở `loi.toml`).

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến, ca đỏ ứng 7 ca, chỗ nghi ngờ
- [ ] Kiểm gói: định dạng, hash, giới hạn giải nén, đường dẫn, bảng mã (ca 3–7)
- [ ] Xem trước và xung đột định danh (ca 1, 2)
- [ ] Ghi Bàn giao (chữ ký hàm xem trước cho P-A25)

## Nghiệm thu

- [ ] 7 ca có bộ thử, đỏ trước khi sửa
- [ ] `workspace.sqlite3` giữ nguyên byte sau mọi ca xem trước
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Ghi dữ liệu, quyết định trùng, biên nhận (P-A25); thử lại, hủy, dọn vùng tạm, lỗi hệ tệp, mốc Workspace (P-A26); lệnh Tauri và hộp chọn tệp (P-B24); màn nhập (P-B26, P-B28); dựng kho mới từ gói (P-A17); nhập `.docx`, `.md`, `.txt`; phục hồi Toàn Thư viện.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 5/5 mục phiếu + 1/1 mục Rust. Đọc thêm khung Bàn giao và mục Phiếu Cơ chế của `phieu-viec.md`, mẫu PR và dòng N1 của `SO_HUU.toml` để đối chiếu quy trình và làn. Tra các mục nhập gói trong `danh_muc_ma.toml`, `tham_so_mac_dinh.toml`, `loi.toml`, `lenh_nen_v0.toml` để kiểm mã, trần và ranh giới staging. Đọc bất biến Unicode ở 17 §6.8 để chọn đối chứng bảng mã. Đối chiếu Bàn giao P-A15/P-A17, chữ ký và đoạn kiểm phiên bản/đường dẫn trong `package/reader.rs`, cùng ca thiếu ảnh của P-A15 để xác định kết quả nền. Đã đọc các quyết định trên phiếu và PR #161, #184, #231.
- **Đã xong** Nhận phiếu ở `dang_lam` trong `e37c87a`. Đã đăng kế hoạch năm bất biến và bảy ca vào [bình luận PR #233](https://github.com/nguyenvanhoang0/Lilikan/pull/233#issuecomment-7699142141).
- **Kiểm** `check_phieu_doc.py --gate bat-dau P-A18` đạt trên `main` tại `2ce8152`. Các ca đỏ, kiểm sửa ở gốc và đối chiếu hành vi của mã thuộc phiên triển khai.
- **Còn mở** Chờ “Xác nhận kế hoạch” trên PR #233. Sau đó chạy ca trên mã cũ, triển khai phần kiểm và xem trước, ghi chữ ký hàm cho P-A25.
- **Tiêu hao** 1 phiên. Chưa có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- Có mẫu chuẩn TCVN3 và VNI-Windows để phân biệt với UTF-8 hỏng không? Kế hoạch dùng mẫu có căn cứ và kiểm đối chứng NFC/NFD hợp lệ.
- Mô tả lệnh v0 gồm dựng vùng tạm. Theo phiếu đã tách, kế hoạch A18 kiểm gói và trả bản xem trước, P-A25 dựng vùng tạm. Xin xác nhận ranh giới này cho gói ZIP.
