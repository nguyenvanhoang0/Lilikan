# P-A25 · Nhập gói: vùng tạm, hòa giải trùng và ghi dữ liệu có biên nhận

- **Tạo lúc** 2026-12-14 17:40 (UTC+07:00)
- **Ảnh hưởng đến** [P-A18](P-A18-nhap-goi-co-xem-truoc.md) (còn bước 1), [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (cần có trước thêm P-A25, P-A26), `docs/phieu/README.md`
- **Bản sửa của** Tách từ [P-A18](P-A18-nhap-goi-co-xem-truoc.md) trước khi tách (cỡ L, 20 ca).

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N9) · **Trạng thái** dang_lam · **Nhận** Nam349256
- **Cần có trước** [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md), [P-A18](P-A18-nhap-goi-co-xem-truoc.md); **Mở khóa** [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md)

> Tách từ P-A18 (cỡ L, 20 ca, 10 bất biến) ngày 14/12, vì [phieu-viec.md](../quy-trinh/phieu-viec.md) yêu cầu tách phiếu cỡ L trước khi giao. Ba phiếu nối nhau trong cùng mô-đun `n1_vault/import/`: P-A18 kiểm và xem trước (chưa ghi), P-A25 vùng tạm, hòa giải và ghi dữ liệu có biên nhận, P-A26 thử lại, hủy, dọn vùng tạm, lỗi hệ tệp và mốc Workspace. Số bất biến và ca trong từng phiếu đánh lại từ 1; chỗ nào ghi «ca gốc» là số của phiếu P-A18 trước khi tách. Phiếu này làm bước 2–3.

## Mục lục đọc

**5 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A25`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 644–661 | 725 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | N1 · Nhiều bản sao dữ liệu | 666–709 | 2.398 |
| 3 | `docs/phieu/P-A15-chup-bo-tep-va-hop-dong-bo-tep.md` | Bất biến | 26–39 | 563 |
| 4 | `docs/phieu/P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md` | Bất biến | 26–36 | 369 |
| 5 | `docs/phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md` | Bàn giao › khối Quyết định 11/12 (TL, chủ dự án đồng ý) | 87–94 | 180 |

Ngoài bảng: Bàn giao của P-A15, P-A17 và P-A18 sau khi gộp (chữ ký hàm lõi, không mở lại mã, theo [phien-code.md](../quy-trinh/phien-code.md) §3); `docs/phat-trien/sqlite/danh_muc_ma.toml` `[n1.package]`; `docs/phat-trien/sqlite/workspace/nen/` bảng `import_receipts`.

## Mục tiêu

Bước 2–3 của nhập: dựng vùng tạm từ gói đã qua bước xem trước (P-A18), xử lý mục trùng theo quyết định của tác giả (`reuse`, `keep_local`, `take_incoming`, `copy`) và ghi dữ liệu qua ca dùng của chủ bảng, mỗi mục kèm biên nhận trong cùng giao dịch. Nhập lại gói giống hệt không nhân đôi. Kiểm bằng: nhập cùng gói hai lần ở chế độ cập nhật → lần hai `reuse` toàn bộ, số bản ghi không đổi.

## Bất biến

1. **Cùng ID, cùng dữ liệu thì dùng lại (`reuse`).** Ví dụ: Chương `c1` có hash nội dung bằng bản đang có → không tạo revision mới. (Bất biến gốc 2.)
2. **Cùng ID, khác dữ liệu cần quyết định.** Chọn một trong `keep_local`, `take_incoming`, `copy`; chưa có quyết định thì không nhập mục đó. `take_incoming` tạo revision mới trên chuỗi hiện có (không ghi đè); `copy` đổi ID ở đúng phạm vi và ánh xạ đích nội bộ. Ví dụ: `c1` khác nội dung, `copy` → `c1'` mới, liên kết nội bộ tới `c1` trong gói trỏ `c1'`. (Bất biến gốc 3.)
3. **Biên nhận cùng giao dịch (sửa 15/12, TL).** Biên nhận từng mục là một dòng `op_item_results` ghi trong cùng giao dịch ghi dữ liệu của mục đó, kể cả mục `keep_local` (kết quả bỏ qua). `import_receipts` là biên nhận của cả lượt: một dòng, ghi trong giao dịch của lô cuối (lô trả `JobBatch::Done`); lượt dừng giữa chừng chưa có dòng này. Ví dụ: nhập 5 mục → 5 dòng `op_item_results`, mỗi dòng cùng giao dịch với dữ liệu của nó, và 1 dòng `import_receipts`. Thử lại theo biên nhận là việc của [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md). (Một nửa bất biến gốc 5.)
4. **Không ghi vượt quyền chủ ghi.** Dữ liệu mô-đun vào qua codec và ca dùng của chủ bảng (một chủ ghi); mô-đun đang tắt vẫn tiếp nhận dữ liệu. Ví dụ: gói có hồ sơ Wiki khi Wiki tắt → hồ sơ vào kho, ẩn khỏi giao diện. (Bất biến gốc 7.)

## Bảng ca

| # | Ca gốc | Thao tác | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|---|
| 1 | 2 | Nhập gói sạch vào kho trống, mọi mục mới | không ngắt | Dữ liệu vào; biên nhận từng mục; chỉ mục được báo |
| 2 | 3 | Nhập lại cùng gói, cùng quyết định | không ngắt | `reuse` toàn bộ; không bản ghi mới |
| 3 | 4 | Cùng ID khác nội dung, `keep_local` | không ngắt | Giữ bản đang có; ghi biên nhận bỏ qua |
| 4 | 5 | Như 3, `take_incoming` | không ngắt | Revision mới trên chuỗi hiện có |
| 5 | 6 | Như 3, `copy` | không ngắt | ID mới, đích nội bộ ánh xạ đúng |
| 6 | 12 | Gói có codec lạ cho một mô-đun | không ngắt | Nhập phần hiểu được theo lựa chọn; mỗi bản ghi của codec lạ vào `pkg_foreign_records` nguyên payload; báo phạm vi nhập |
| 7 | 18 | Mô-đun Wiki tắt, gói có hồ sơ Wiki | không ngắt | Hồ sơ vào kho; ẩn giao diện; chỉ mục báo |
| 8 | 19 | Gói có Truyện dùng Wiki Dùng chung đã có ở kho | không ngắt | Xem trước (P-A18) nêu các truyện đang dùng; quyết định theo từng mục |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (thêm tệp: vùng tạm, hòa giải, ghi theo mục; không sửa tệp kiểm gói và xem trước của P-A18) và bộ thử. Gọi `package/` (P-A15) và `rebuild/` (P-A17) của cùng phần nền; gọi ca dùng của chủ bảng cho dữ liệu mô-đun (không ghi bảng của phần khác trực tiếp). Không chạm `src-tauri/`, `app/`, migration (bảng `import_receipts` đã có). Được đổi tầm nhìn `RestoreRows::loading` ở `n1_vault/rebuild/rows.rs` từ `pub(super)` sang `pub(in crate::foundation::n1_vault)` để `import/` dùng bộ nạp của chủ bảng (15/12, TL); không đổi hành vi của P-A17, không sửa tệp khác trong `rebuild/`.

## Hợp đồng

Không đổi: lệnh `vault_import` đã có; mã `import_decision`, `import_source`, lỗi `io.unreadable`, `conflict.state` đã có.

## Điểm nối

- `P-A18` (PR #233, đã gộp 2ec7694; TL đã kiểm 15/12 tên và tệp khớp mã trên `main`: `ImportPreview`, `ImportMatch`, chữ ký `vault_import_preview`, `can_reuse` và `conflict` ở `import/mod.rs`, `preview.rs`) → `vault_import_preview(&Vault, &Path, &CodecRegistry) -> Result<ImportPreview, AppError>` ở `n1_vault/import/mod.rs`. **Nghĩa của `ImportMatch.can_reuse` (15/12, TL):** với revision, `true` khi toàn bộ payload trùng; `false` kèm `conflict.state` (`detail.kind = "identity"`) khi khác. Với đối tượng không phải revision, P-A18 không so dữ liệu (so để dùng lại là bước 3 của 17 §7.4, thuộc phiếu này), nên `can_reuse = false` và `conflict = None` nghĩa là «chưa so», không phải «khác»; phiếu này tự so ở vùng tạm và không sửa tệp của P-A18. Ví dụ: nhập lại gói của chính kho, Chương `c1` không đổi → xem trước trả `can_reuse: false`, `conflict: None`; P-A25 so ở vùng tạm thấy trùng → `reuse`, không bản ghi mới (ca 2).

## Dữ liệu

Không migration. Ghi `op_jobs`, `op_item_results` qua `jobs.rs`; ghi `import_receipts` (một dòng mỗi lượt) và `pkg_foreign_records` (bản ghi codec lạ, LT-11) trong giao dịch lô của N1.

## Miền hỗ trợ

- Trong miền: gói định dạng phiên bản 2 do P-A15 tạo; nhập vào kho cùng phiên bản schema; tiếng Việt Unicode hợp lệ.
- **Ngoài miền:** gói phiên bản cũ hoặc mới (báo, không ghi); TCVN3, VNI-Windows (phát hiện và báo, N9); `.docx`, `.md`, `.txt` làm nguồn nhập (phiếu nhập tệp riêng); nhập từ thư mục OneDrive hoặc Dropbox (MHT-09); gói bị chỉnh tay ngoài hợp đồng; đích bị thay lúc nhập (MHT-05).
- **Đã chốt (12/12, TL):**
  1. Dòng MHT cho N9 (TCVN3, VNI-Windows) là **MHT-13** trong `mien-ho-tro.md`.
  2. Giới hạn giải nén là ba tham số `[goi]`: `giai_nen_byte_toi_da` (8 GiB), `giai_nen_so_tep_toi_da` (100.000), `giai_nen_ti_le_toi_da` (20:1); người làm chỉ dùng.
  3. Xung đột định danh dùng `conflict.state` kèm `detail.kind = "identity"`, không thêm mã (mô tả đã ghi ở `loi.toml`).
- **Đã chốt (15/12, TL, chủ dự án đồng ý):**
  1. Biên nhận từng mục là `op_item_results`; `import_receipts` một dòng mỗi lượt (bất biến 3).
  2. Codec lạ: lưu bản ghi vào `pkg_foreign_records` (khóa gói, mã mô-đun, khóa bản ghi; giữ nguyên payload và phiên bản codec) để nhập lại khi app biết codec đó (ca 6).

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến, ca đỏ ứng 8 ca, chỗ nghi ngờ
- [ ] Vùng tạm và ghi theo mục có biên nhận (ca 1, 2, 7)
- [ ] Hòa giải trùng và quyết định (ca 3–5, 8)
- [ ] Codec lạ (ca 6)
- [ ] Ghi Bàn giao (chữ ký hàm ghi và biên nhận cho P-A26)

## Nghiệm thu

- [ ] 8 ca có bộ thử, đỏ trước khi sửa
- [ ] Nhập hai lần cùng gói: số bản ghi và hash không đổi ở lần hai
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Kiểm gói và xem trước (P-A18); thử lại sau ngắt, hủy, dọn vùng tạm, lỗi hệ tệp, mốc Workspace (P-A26); lệnh Tauri và hộp chọn tệp (P-B24); màn nhập (P-B26, P-B28); dựng kho mới từ gói (P-A17); nhập `.docx`, `.md`, `.txt`.

## Bàn giao

- **Đã đọc** 12/12 mục bắt đầu + 5/5 mục phiếu + 1/1 mục Rust, thêm 5/5 mục tiếp tục. Đối chiếu các chữ ký và đoạn cần thiết ở `rebuild/{rows,payload,files}.rs`, bộ đọc gói, `jobs.rs`, N2/N3/N4 và bộ nạp Wiki để kiểm quyền ghi, thứ tự dựng và điểm chạy ca đỏ. Tra DDL, mã lỗi và sự kiện nhập theo danh mục.
- **Đã xong** `stage_import_package(&Vault, &Path, Uuid, &RestoreCodecRegistry) -> Result<StagedImport, AppError>` tạo ảnh chụp gói v2 ở vùng tạm của lượt, xác thực lại và trả dấu SHA-256 kê khai cùng danh sách codec chưa hỗ trợ. Hai ca vùng tạm đạt.
- **Kiểm** Đã đọc các quyết định trên phiếu, PR #248 và xác nhận trong phiên. Trên mã cũ, 8/8 ca biên dịch và đỏ đúng kết quả nghiệp vụ còn thiếu; phần hồi quy về xem trước và giữ đầu cũ xanh. Ca kề bên chưa chạm được lệnh ghi biên nhận trên mã cũ. Đã xử lý ở gốc phần byte đầu vào bằng cách xác thực ảnh chụp sẽ dùng. `cargo fmt --check`, `check_boundaries.py` và `git diff --check` đạt.
- **Còn mở** Chưa nối hòa giải, ghi theo mục có biên nhận và báo chỉ mục. Các ca đỏ còn giữ để nối đường ghi khi có điểm gọi chủ bảng. Tiến độ giữ `dang_lam`; phần thử lại, hủy, dọn và mốc giao P-A26.
- **Tiêu hao** 2 phiên. Môi trường không cung cấp số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- Có cho mở điểm gọi tối thiểu ở `n1_vault/rebuild/` để `import/` dùng `RestoreRows` với bộ nạp N2/N3/N4 trong cùng giao dịch biên nhận không? Hiện hàm tạo chỉ truy cập được trong `rebuild/`.
- Dự kiến lượt `reuse` toàn bộ có biên nhận riêng và giữ nguyên hàng nghiệp vụ. Với codec lạ, đã giữ nguyên byte gói và báo codec. Cần xác nhận có lưu thêm vào `pkg_foreign_records` khi ghi hay không.
