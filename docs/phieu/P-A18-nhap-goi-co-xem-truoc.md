# P-A18 · Nhập gói: kiểm và xem trước, chưa ghi

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N9) · **Trạng thái** xong · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md); **Mở khóa** [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md) (rồi [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md), và P-B24)

> Tách từ P-A18 (cỡ L, 20 ca, 10 bất biến) ngày 14/12, vì [phieu-viec.md](../quy-trinh/phieu-viec.md) yêu cầu tách phiếu cỡ L trước khi giao. Ba phiếu nối nhau trong cùng mô-đun `n1_vault/import/`: P-A18 kiểm và xem trước (chưa ghi), P-A25 vùng tạm, hòa giải và ghi dữ liệu có biên nhận, P-A26 thử lại, hủy, dọn vùng tạm, lỗi hệ tệp và mốc Workspace. Số bất biến và ca trong từng phiếu đánh lại từ 1; chỗ nào ghi «ca gốc» là số của phiếu P-A18 trước khi tách. Phiếu này giữ mã P-A18 cho bước 1.

## Mục lục đọc

**5 mục · khoảng 4.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A18`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 628–645 | 725 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.2. Định dạng gói theo lô | 568–613 | 667 |
| 3 | `docs/phieu/P-A15-chup-bo-tep-va-hop-dong-bo-tep.md` | Bất biến | 26–39 | 563 |
| 4 | `docs/phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md` | Bàn giao › khối Quyết định 11/12 (TL, chủ dự án đồng ý) | 87–94 | 180 |
| 5 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–42 | 2.446 |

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
| 8 | — | Hai từ có dấu hiệu nằm ở hai dòng của cùng một lô: TCVN3 (`Ti D5 ng` ở tên Chương 1, `Vi D6 t` ở tên Chương 2) và, ca riêng, VNI (`Tie E1 ng`, `Vie E4 t`) | không ngắt | `io.legacy_encoding` cho từng bảng mã; không ghi. Đỏ trên `58d5f6d` (B1 vòng 1 #233) |
| 9 | — | Lô chỉ có một từ có dấu hiệu (`Ti D5 ng`, các dòng khác là ASCII) | không ngắt | `io.unreadable`; không ghi. Ca hồi quy |
| 10 | — | Hai lô, mỗi lô một từ (`Ti D5 ng` ở `records/core/`, `Vi D6 t` ở `records/documents/`) | không ngắt | `io.unreadable`; không cộng giữa các lô. Ca hồi quy |
| 11 | — | Một lô có một từ chỉ khớp TCVN3 (`Ti D5 ng`) và một từ chỉ khớp mẫu VNI (`ca E0 n`) | không ngắt | `io.unreadable` (văn bản trộn hai bảng mã ngoài miền, ca chốt hành vi). Ca hồi quy |
| 12 | — | Lô đủ hai từ TCVN3 (`Ti D5 ng Vi D6 t`) nhưng SHA-256 kê khai sai | không ngắt | `io.unreadable`; kết luận sau khi so hash trên cùng các byte. Ca hồi quy |

Ca 8–12 thêm 15/12 (TL, sau duyệt vòng 1 #233) để ghi các ca kề của quy tắc ở Miền hỗ trợ điểm 7. Byte viết theo hệ 16, chữ ASCII ghép liền (`Ti D5 ng` = `54 69 d5 6e 67`). Ca «hồi quy» xanh trên `58d5f6d` nhưng vẫn cần bộ thử ([phien-code.md](../quy-trinh/phien-code.md) §3). Dòng Nghiệm thu «7 ca có bộ thử» đọc là 12 ca; người làm ghi số mới ở Bàn giao của #233, không sửa dòng đó trong PR này để tránh xung đột.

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
  7. **Mẫu bảng mã cũ.** Không có mẫu chuẩn độc lập cho hai bảng mã này (chúng là bảng mã phông, không có tệp mẫu chính thức). Bộ thử dùng mẫu tự dựng và ghi nguồn byte ở đầu bộ thử: TCVN3 qua `iconv -f UTF-8 -t TCVN` (ví dụ «Tiếng Việt có dấu» → `54 69 d5 6e 67 20 56 69 d6 74 20 63 e3 20 64 ca 75`), VNI-Windows ghép nguyên âm ASCII với byte dấu theo bảng VNI, nói rõ ở Bàn giao rằng VNI chưa có công cụ đối chiếu độc lập. Quy tắc phân loại (làm rõ 15/12 sau duyệt vòng 1 #233): báo `io.legacy_encoding` chỉ khi một **lô** (một tệp `records/` hoặc `content/` kê khai trong manifest) đủ ba điều kiện: không phải UTF-8 hợp lệ; hash và độ dài khớp kê khai; dấu hiệu của cùng một bảng mã ở ít nhất hai từ, đếm qua mọi dòng của lô (từ tách ở mọi byte ASCII không phải chữ, kể cả `\n`; một từ khớp cả hai mẫu tính cho cả hai). Thiếu một điều kiện thì `io.unreadable`. Chỉ kết luận sau khi đọc hết lô và so xong độ dài, SHA-256 trên chính các byte đã đếm, không dừng ở từ thứ hai. Lý do: tên truyện, tên Chương là các bản ghi riêng, mỗi bản ghi một dòng, nên đếm theo dòng bỏ sót đúng loại văn bản cần báo; hash kê khai theo lô nên căn cứ không cộng giữa các lô; lô sửa sau khi kê khai không còn là căn cứ. Ví dụ: tên Chương 1 `Ti D5 ng` và tên Chương 2 `Vi D6 t` ở hai dòng của cùng lô core → `io.legacy_encoding`; mỗi từ ở một lô khác nhau → `io.unreadable`; một từ chỉ khớp TCVN3 (`Ti D5 ng`) và một từ chỉ khớp mẫu VNI (`ca E0 n`) → `io.unreadable` (văn bản trộn hai bảng mã ngoài miền); lô có `Ti D5 ng Vi D6 t` mà SHA-256 kê khai sai → `io.unreadable`. Nhãn có thể nhầm giữa TCVN3 và VNI hoặc bỏ sót văn bản chỉ một từ, nhưng kết quả luôn là không ghi gì. Mở rộng nhận diện (chữ hoa, văn bản ngắn) ngoài v0.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến, ca đỏ ứng 7 ca, chỗ nghi ngờ
- [x] Kiểm gói: định dạng, hash, giới hạn giải nén, đường dẫn, bảng mã (ca 3–7)
- [x] Xem trước và xung đột định danh (ca 1, 2)
- [x] Ghi Bàn giao (chữ ký hàm xem trước cho P-A25)

## Nghiệm thu

- [x] 7 ca có bộ thử, đỏ trước khi sửa (ca 3 và 5 là hồi quy xanh trên mã cũ)
- [x] `workspace.sqlite3` giữ nguyên byte sau mọi ca xem trước
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Đọc gói ZIP (P-A28); ghi dữ liệu, quyết định trùng, biên nhận (P-A25); thử lại, hủy, dọn vùng tạm, lỗi hệ tệp, mốc Workspace (P-A26); lệnh Tauri và hộp chọn tệp (P-B24); màn nhập (P-B26, P-B28); dựng kho mới từ gói (P-A17); nhập `.docx`, `.md`, `.txt`; phục hồi Toàn Thư viện.

## Bàn giao

- **Đã đọc** 6/6 mục sửa góp ý và 5/5 mục phiếu. Đọc thêm phần Bảng ca trong PR TL #243 để đối chiếu các ca 8–12 và công đoạn duyệt vòng 2. Đã đối chiếu báo cáo vòng 1, quyết định TL #239 và các đính chính trên #233.
- **Đã xong** Xem trước gói thư mục v2 theo hai trần byte và số tệp, tái sử dụng bộ đọc P-A15. Đối chiếu phạm vi, mốc, đích thiếu và trùng ID trong một giao dịch đọc, giữ nguyên byte Workspace. Revision khác payload hiện `conflict.state` với `kind = identity`. Dấu hiệu TCVN3 và VNI-Windows đếm riêng trong từng lô. Chỉ báo bảng mã cũ sau khi so độ dài và SHA-256 trên các byte đã đọc. Điểm nối P-A25 là `n1_vault::import::vault_import_preview(&Vault, &Path, &CodecRegistry) -> Result<ImportPreview, AppError>`.
- **Kiểm** 12 ca trong Bảng ca có bộ thử. Với mã cũ và bộ thử mới, `cargo test` trên CI tái hiện cả hai mẫu ca 8 trả `io.unreadable` thay vì `io.legacy_encoding`; ca 9–12 xanh hồi quy. Bộ kiểm đầy đủ của bản sửa chạy trong CI của [PR #233](https://github.com/nguyenvanhoang0/Lilikan/pull/233). Mẫu TCVN3 đã đối chiếu với `iconv`, mẫu VNI-Windows dựng từ bảng VNI và chưa có công cụ đối chiếu độc lập.
- **Còn mở** Duyệt vòng 2. P-A25 dựng vùng tạm và so payload ngoài revision. P-A28 đọc ZIP và kiểm tỷ lệ nén.
- **Tiêu hao** 4 phiên làm phiếu và 1 lượt kiểm phản hồi TL. Chưa có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

Đã chốt trong #239 và bình luận TL ngày 15/12 trên #233.
