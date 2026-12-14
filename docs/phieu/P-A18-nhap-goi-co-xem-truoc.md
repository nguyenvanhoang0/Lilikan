# P-A18 · Nhập gói: kiểm và xem trước, chưa ghi

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N9) · **Trạng thái** dang_lam · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md); **Mở khóa** [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md) (rồi [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md), và P-B24)

> Tách từ P-A18 (cỡ L, 20 ca, 10 bất biến) ngày 14/12, vì [phieu-viec.md](../quy-trinh/phieu-viec.md) yêu cầu tách phiếu cỡ L trước khi giao. Ba phiếu nối nhau trong cùng mô-đun `n1_vault/import/`: P-A18 kiểm và xem trước (chưa ghi), P-A25 vùng tạm, hòa giải và ghi dữ liệu có biên nhận, P-A26 thử lại, hủy, dọn vùng tạm, lỗi hệ tệp và mốc Workspace. Số bất biến và ca trong từng phiếu đánh lại từ 1; chỗ nào ghi «ca gốc» là số của phiếu P-A18 trước khi tách. Phiếu này giữ mã P-A18 cho bước 1.

## Mục lục đọc

**5 mục · khoảng 4.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A18`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 623–640 | 725 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.2. Định dạng gói theo lô | 563–608 | 667 |
| 3 | `docs/phieu/P-A15-chup-bo-tep-va-hop-dong-bo-tep.md` | Bất biến | 26–39 | 563 |
| 4 | `docs/phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md` | Bàn giao › khối Quyết định 11/12 (TL, chủ dự án đồng ý) | 87–94 | 180 |
| 5 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–42 | 2.373 |

Ngoài bảng: Bàn giao của P-A15 và P-A17 sau khi gộp (chữ ký hàm lõi, không mở lại mã, theo [phien-code.md](../quy-trinh/phien-code.md) §3); `docs/phat-trien/sqlite/danh_muc_ma.toml` `[n1.package]` (`import_decision`, `import_source`).

## Mục tiêu

Bước 1 của nhập một gói định dạng phiên bản 2 vào **kho đã có**: kiểm gói và xem trước, chưa ghi. Gói không đọc được, vượt giới hạn giải nén hay có đường dẫn thoát vùng tạm thì dừng ở đây. Bản xem trước nêu phạm vi, mốc, đích còn thiếu, mục trùng và xung đột định danh để tác giả quyết định ở P-A25. Kiểm bằng: xem trước một gói sạch vào kho trống → bản xem trước đúng và `workspace.sqlite3` giữ nguyên byte.

## Bất biến

1. **Xem trước không ghi.** Bước 1 chỉ đọc gói và kho; không chạm bảng nghiệp vụ. Ví dụ: xem trước gói 3 Chương → `vault_import_preview` trả phạm vi, mốc, đích thiếu, mục trùng; `workspace.sqlite3` giữ nguyên byte.
2. **Cùng ID revision, khác payload là xung đột định danh.** Không tự nhập, không cho `reuse`; báo ở bước xem trước. Ví dụ: `rev_77` có `content_key` khác → đánh dấu xung đột định danh (`conflict.state`, `detail.kind = "identity"`); chọn `copy` hoặc bỏ mục ở P-A25. (Bất biến gốc 4.)
3. **Gói không đọc được thì không ghi gì.** `io.unreadable` (hash sai, thiếu ảnh), `vault.format_newer` (phiên bản chưa hiểu), `io.legacy_encoding` (nội dung gói mang bảng mã cũ TCVN3, VNI-Windows). Ví dụ: gói thiếu 1 ảnh bắt buộc → không dòng nào thay đổi. (Bất biến gốc 8.)
4. **Giới hạn giải nén.** Gói vượt giới hạn tổng byte hoặc số tệp (và tỷ lệ nén với gói ZIP, ở [P-A28](P-A28-nhap-goi-zip-doc-an-toan-va-tran-ti-le-nen.md)) thì dừng ở bước 1, báo `io.unreadable` với `detail.reason = "limit"`; con số lấy từ `[goi] giai_nen_*` (8 GiB, 100.000 tệp, 20:1; MHT-13). (Bất biến gốc 9.)
5. **Đường dẫn tương đối an toàn.** Tên tệp trong gói không thoát ra ngoài vùng tạm (`..`, tuyệt đối, tên thiết bị Windows). Ví dụ: `assets/../../x` → từ chối ở bước 1. (Bất biến gốc 10.)

## Bảng ca

| # | Ca gốc | Thao tác | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|---|
| 1 | 1 | Xem trước gói sạch vào kho trống | không ngắt | Bản xem trước đúng; kho không đổi |
| 2 | 7 | Cùng ID revision khác payload | không ngắt | Báo xung đột định danh ở xem trước; không nhập mục đó |
| 3 | 10 | Gói thiếu 1 ảnh | không ngắt | `io.unreadable`; kho nguyên |
| 4 | 11 | Gói `format_version` 3 | không ngắt | `vault.format_newer`; kho nguyên |
| 5 | 13 | Gói có đường dẫn thoát vùng tạm | không ngắt | Từ chối ở bước 1 |
| 6 | 14 | Gói thư mục vượt trần byte hoặc trần số tệp (từng trần riêng) | không ngắt | Dừng ở bước 1, chưa tạo vùng tạm; tỷ lệ nén thuộc ca ZIP của P-A28 |
| 7 | 15 | Nội dung gói mang TCVN3 hoặc VNI-Windows | không ngắt | `io.legacy_encoding`; không ghi. Đối chứng: UTF-8 hỏng thường → `io.unreadable` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (mô-đun mới: kiểm gói, xem trước) và bộ thử; một dòng `mod` ở `n1_vault/mod.rs`. Gọi `package/` (P-A15, bộ đọc kiểm hash). Không chạm `src-tauri/`, `app/`, migration. P-A25 và P-A26 thêm tệp vào cùng thư mục `import/`, nên đặt tên tệp theo bước (`preview.rs`, `limits.rs`, …) để hai phiếu sau không phải sửa tệp của phiếu này.

## Hợp đồng

Không đổi: lệnh `vault_import_preview` đã có; mã `import_decision`, `import_source`, lỗi `io.unreadable`, `io.legacy_encoding`, `vault.format_newer`, `conflict.state` đã có. Hàm lõi sau lệnh là việc của phiếu này; nối lệnh Tauri là P-B24.

## Dữ liệu

Không migration. Không ghi bảng nào.

## Miền hỗ trợ

- Trong miền: gói định dạng phiên bản 2 do P-A15 tạo; nhập vào kho cùng phiên bản schema; tiếng Việt Unicode hợp lệ.
- **Ngoài miền:** gói phiên bản cũ hoặc mới (báo, không ghi); TCVN3, VNI-Windows (phát hiện và báo, N9); gói ZIP ([P-A28](P-A28-nhap-goi-zip-doc-an-toan-va-tran-ti-le-nen.md)); `.docx`, `.md`, `.txt` làm nguồn nhập (phiếu nhập tệp riêng); nhập từ thư mục OneDrive hoặc Dropbox (MHT-09); gói bị chỉnh tay ngoài hợp đồng; đích bị thay lúc nhập (MHT-05).
- **Đã chốt (12/12, TL):**
  1. Dòng MHT cho N9 (TCVN3, VNI-Windows) là **MHT-13** trong `mien-ho-tro.md`.
  2. Giới hạn giải nén là ba tham số `[goi]`: `giai_nen_byte_toi_da` (8 GiB), `giai_nen_so_tep_toi_da` (100.000), `giai_nen_ti_le_toi_da` (20:1); người làm chỉ dùng.
  3. Xung đột định danh dùng `conflict.state` kèm `detail.kind = "identity"`, không thêm mã (mô tả đã ghi ở `loi.toml`).
- **Đã chốt (14/12 tối, TL, trả lời câu hỏi ở Bàn giao và duyệt kế hoạch #233):**
  4. **Chỉ gói thư mục.** A18 nhận gói thư mục định dạng 2 đúng như P-A15 tạo. Chưa phiếu nào tạo ZIP và 17 §7.2 chỉ nói «có thể đóng ZIP», nên đọc ZIP tách thành [P-A28](P-A28-nhap-goi-zip-doc-an-toan-va-tran-ti-le-nen.md) (`cho`, cần có trước P-A18). A18 không mở «điểm đọc chung» ở `package/` và giữ chữ ký `vault_import_preview(&Vault, &Path, &CodecRegistry)`; P-A28 mở rộng cho đường dẫn `.zip` mà không đổi chữ ký. Ví dụ: đưa cho A18 một tệp `.zip` thì A18 không kiểm tệp đó; đọc nó là việc của P-A28.
  5. **Ranh giới với P-A25.** A18 chỉ đọc và kiểm: không tạo thư mục tạm, không giải nén ra đĩa. Dựng vùng tạm là bước 2 của `vault_import` ở P-A25. Mô tả lệnh `vault_import_preview` trong `lenh_nen_v0.toml` đã sửa cho khớp.
  6. **Trần tỷ lệ nén.** `giai_nen_ti_le_toi_da` (20:1) giữ nguyên và chỉ áp cho gói ZIP, vì gói thư mục không có byte nén. A18 kiểm hai trần byte và số tệp, mỗi trần một ca riêng. Cách đo tỷ lệ là việc của P-A28.
  7. **Mẫu bảng mã cũ.** Không có mẫu chuẩn độc lập cho hai bảng mã này (chúng là bảng mã phông, không có tệp mẫu chính thức). Bộ thử dùng mẫu tự dựng và ghi nguồn byte ở đầu bộ thử: TCVN3 qua `iconv -f UTF-8 -t TCVN` (ví dụ «Tiếng Việt có dấu» → `54 69 d5 6e 67 20 56 69 d6 74 20 63 e3 20 64 ca 75`), VNI-Windows ghép nguyên âm ASCII với byte dấu theo bảng VNI, nói rõ ở Bàn giao rằng VNI chưa có công cụ đối chiếu độc lập. Quy tắc phân loại: báo `io.legacy_encoding` chỉ khi đủ ba điều kiện (không phải UTF-8 hợp lệ; hash và độ dài khớp kê khai; dấu hiệu ở ít nhất hai từ), thiếu một điều kiện thì `io.unreadable`. Nhãn có thể nhầm giữa TCVN3 và VNI hoặc bỏ sót văn bản chỉ một từ, nhưng kết quả luôn là không ghi gì. Mở rộng nhận diện (chữ hoa, văn bản ngắn) ngoài v0.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến, ca đỏ ứng 7 ca, chỗ nghi ngờ
- [ ] Kiểm gói: định dạng, hash, giới hạn giải nén, đường dẫn, bảng mã (ca 3–7)
- [x] Xem trước và xung đột định danh (ca 1, 2)
- [ ] Ghi Bàn giao (chữ ký hàm xem trước cho P-A25)

## Nghiệm thu

- [ ] 7 ca có bộ thử, đỏ trước khi sửa
- [ ] `workspace.sqlite3` giữ nguyên byte sau mọi ca xem trước
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Đọc gói ZIP (P-A28); ghi dữ liệu, quyết định trùng, biên nhận (P-A25); thử lại, hủy, dọn vùng tạm, lỗi hệ tệp, mốc Workspace (P-A26); lệnh Tauri và hộp chọn tệp (P-B24); màn nhập (P-B26, P-B28); dựng kho mới từ gói (P-A17); nhập `.docx`, `.md`, `.txt`; phục hồi Toàn Thư viện.

## Bàn giao

- **Đã đọc** 12/12 mục bắt đầu, 5/5 mục tiếp tục, 5/5 mục phiếu và 1/1 mục Rust. Đọc thêm `duyet-pr.md` §§1–7 để tự kiểm L3, DDL `doc_revisions` và `scope_shared_refs` để đối chiếu đích, Bàn giao A15/A17 và chữ ký, phép kiểm phiên bản, đường dẫn, digest của `package/reader.rs` để xác định mã nền. Tra bốn danh mục theo phiếu và 17 §6.8 để chọn đối chứng Unicode. Đã đọc các quyết định trên phiếu và PR, gồm xác nhận kèm điều kiện tại #233.
- **Đã xong** Gói thư mục v2 qua kiểm đường dẫn, phiên bản, hai trần dành cho dữ liệu không nén và toàn vẹn P-A15. Xem trước đối chiếu trong một giao dịch đọc. Ca 1 kiểm phạm vi, mốc 41, đích thiếu. Ca 2 kiểm dòng `conflict.state` có `kind = identity`, bỏ `reuse` và giữ revision đích. Hàm cho P-A25 là `n1_vault::import::vault_import_preview(&Vault, &Path, &CodecRegistry) -> Result<ImportPreview, AppError>`.
- **Kiểm** 5 ca đỏ trên đường đọc cũ và 2 ca hồi quy xanh. 7 ca thư mục xanh sau sửa. Ca vượt trần kiểm dừng trước khi mở payload. Ca bảng mã kiểm hash, UTF-8 lỗi và NFC/NFD. Rust fmt, Clippy, test, mọi `tools/check_*.py`, SQLite 2.312 ca, hợp đồng 222 ca và pnpm check, lint, format đều đạt.
- **Còn mở** Chốt ZIP v2 và trần tỷ lệ nén, theo điều kiện duyệt kế hoạch. PR #233 giữ nháp.
- **Tiêu hao** 2 phiên. Chưa có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- Có mẫu chuẩn để phân biệt TCVN3 và VNI-Windows với UTF-8 hỏng không? Hiện chỉ báo bảng mã cũ khi có dấu hiệu trong nhiều từ và hash khớp kê khai.
- A18 có nhận ZIP v2 hợp lệ không? Đọc ZIP mà vẫn dùng bộ kiểm P-A15 và giao staging cho P-A25 cần mở điểm đọc chung ngoài Phạm vi sửa hiện ghi.
