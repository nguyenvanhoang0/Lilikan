# P-A26 · Nhập gói: thử lại, hủy, dọn vùng tạm, lỗi hệ tệp và mốc Workspace

- **Tạo lúc** 2026-12-14 17:40 (UTC+07:00)
- **Ảnh hưởng đến** [P-A18](P-A18-nhap-goi-co-xem-truoc.md), [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md), [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (cần có trước thêm P-A25, P-A26), [P-A22](P-A22-moc-commit-seq-ben-cua-workspace.md) (ca nghiệm thu mốc nay ở phiếu này), `docs/phieu/README.md`
- **Bản sửa của** Tách từ [P-A18](P-A18-nhap-goi-co-xem-truoc.md) trước khi tách (cỡ L, 20 ca).

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N9) · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md), [P-A21](P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md), [P-A22](P-A22-moc-commit-seq-ben-cua-workspace.md) (mốc `commit_seq` đọc ở ca 5), [P-A23](P-A23-anh-xa-loi-tep-va-thu-lai-khoa-chia-se.md); **Mở khóa** P-B24

> Tách từ P-A18 (cỡ L, 20 ca, 10 bất biến) ngày 14/12, vì [phieu-viec.md](../quy-trinh/phieu-viec.md) yêu cầu tách phiếu cỡ L trước khi giao. Ba phiếu nối nhau trong cùng mô-đun `n1_vault/import/`: P-A18 kiểm và xem trước (chưa ghi), P-A25 vùng tạm, hòa giải và ghi dữ liệu có biên nhận, P-A26 thử lại, hủy, dọn vùng tạm, lỗi hệ tệp và mốc Workspace. Số bất biến và ca trong từng phiếu đánh lại từ 1; chỗ nào ghi «ca gốc» là số của phiếu P-A18 trước khi tách. Phiếu này làm bước 4–5.

## Mục lục đọc

**6 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A26`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | N1 · Nhiều bản sao dữ liệu | 666–709 | 2.398 |
| 2 | `docs/phieu/P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md` | Bất biến | 26–36 | 369 |
| 3 | `docs/phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md` | Bàn giao › khối Quyết định 11/12 (TL, chủ dự án đồng ý) | 87–94 | 180 |
| 4 | `docs/phieu/P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md` | Bất biến | 26–35 | 264 |
| 5 | `docs/phieu/P-A22-moc-commit-seq-ben-cua-workspace.md` | Bất biến | 35–48 | 498 |
| 6 | `docs/phieu/P-A23-anh-xa-loi-tep-va-thu-lai-khoa-chia-se.md` | Bất biến | 41–49 | 287 |

Ngoài bảng: Bàn giao của P-A17, P-A21, P-A23 và P-A25 sau khi gộp (chữ ký hàm lõi, không mở lại mã, theo [phien-code.md](../quy-trinh/phien-code.md) §3); `docs/phat-trien/sqlite/workspace/nen/` bảng `import_receipts`.

## Mục tiêu

Bước 4–5 của nhập: thử lại an toàn bằng biên nhận sau ngắt, hủy giữa lúc nhập, dọn vùng tạm chỉ sau khi kho đích kiểm xong, xử lý lỗi hệ tệp (đầy ổ, khóa chia sẻ) theo P-A21 và P-A23, báo cho chỉ mục và bộ chiếu, và nghiệm thu mốc Workspace qua luồng nhập thật. Kiểm bằng: ngắt sau khi nhập 2 trong 5 mục → chạy lại nhập đúng 3 mục còn lại, không trùng.

## Bất biến

1. **Thử lại dùng biên nhận.** Thử lại cùng `job_id`, cùng dấu nhận diện gói và cùng quyết định dùng lại ánh xạ. Ví dụ: ngắt sau khi nhập 2 trong 5 mục → chạy lại bỏ qua 2 mục có biên nhận, nhập 3 mục còn lại. (Nửa còn lại của bất biến gốc 5; ghi biên nhận ở [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md).)
2. **Giữ nguồn đến khi kho đích kiểm xong.** Vùng tạm và gói nguồn chỉ dọn sau khi kho đích kiểm lại mốc và khóa ngoại. Ví dụ: ngắt sau commit, trước dọn → chạy lại đối soát rồi dọn. (Bất biến gốc 6.)

## Bảng ca

| # | Ca gốc | Thao tác | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|---|
| 1 | 8 | Ngắt sau 2 trong 5 mục | giữa nhập | Chạy lại nhập 3 mục còn lại; không trùng |
| 2 | 9 | Ngắt sau commit, trước dọn vùng tạm | cuối | Chạy lại đối soát, dọn; kho đúng |
| 3 | 16 | Hủy giữa lúc nhập | biên lô | `op.cancelled`; các mục đã có biên nhận giữ nguyên; chạy lại tiếp |
| 4 | 17 | Đầy ổ hoặc khóa khi dựng vùng tạm (**P-A21**) | giữa dựng | Đầy: `db.disk_full` (vùng tạm nằm trong thư mục kho, cùng ổ với SQLite; `io.disk_full` chỉ dành cho ổ đích của sao lưu và xuất, theo `loi.toml`); khóa hết ngân sách: `op.timeout` (`share_violation`) theo P-A23; kho nguyên |
| 5 | 20 | Nhập gói thành công vào kho đang có (mốc 41), rồi nhập lại đúng gói đó | không ngắt | Lượt đầu: `workspace_commit_seq` tăng đúng k lần, k là số giao dịch ghi dữ liệu của lượt (bộ thử đếm); lượt lặp không đổi dữ liệu: mốc giữ nguyên. Ca nghiệm thu chuyển từ P-A22 (chỉ luồng N9 thật chứng minh được) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (thêm tệp: thử lại theo biên nhận, hủy, dọn vùng tạm, báo chỉ mục; không sửa tệp của P-A18 và P-A25 ngoài chỗ gọi) và bộ thử. Dùng bộ chụp và hệ tệp giả lập lỗi của P-A21, hàm ánh xạ lỗi tệp của P-A23. Không chạm `src-tauri/`, `app/`, migration.

## Hợp đồng

Không đổi: lệnh `vault_import`, `vault_job_status` đã có; lỗi `op.cancelled`, `db.disk_full`, `op.timeout` đã có. Hàm ánh xạ của P-A23 trả `io.disk_full` cho đĩa đầy; điểm gọi ở vùng tạm đổi riêng mã này thành `db.disk_full`, không sửa hàm ánh xạ hay `loi.toml`.

## Dữ liệu

Không migration. Đọc `import_receipts`, ghi `op_jobs`, `op_item_results` qua `jobs.rs`.

## Miền hỗ trợ

- Trong miền: gói định dạng phiên bản 2 do P-A15 tạo; nhập vào kho cùng phiên bản schema; tiếng Việt Unicode hợp lệ.
- **Ngoài miền:** gói phiên bản cũ hoặc mới (báo, không ghi); TCVN3, VNI-Windows (phát hiện và báo, N9); `.docx`, `.md`, `.txt` làm nguồn nhập (phiếu nhập tệp riêng); nhập từ thư mục OneDrive hoặc Dropbox (MHT-09); gói bị chỉnh tay ngoài hợp đồng; đích bị thay lúc nhập (MHT-05).
- **Đã chốt (12/12, TL):**
  1. Dòng MHT cho N9 (TCVN3, VNI-Windows) là **MHT-13** trong `mien-ho-tro.md`.
  2. Giới hạn giải nén là ba tham số `[goi]`: `giai_nen_byte_toi_da` (8 GiB), `giai_nen_so_tep_toi_da` (100.000), `giai_nen_ti_le_toi_da` (20:1); người làm chỉ dùng.
  3. Xung đột định danh dùng `conflict.state` kèm `detail.kind = "identity"`, không thêm mã (mô tả đã ghi ở `loi.toml`).

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến, ca đỏ ứng 5 ca, chỗ nghi ngờ
- [x] Thử lại theo biên nhận và dọn sau kiểm (ca 1, 2)
- [x] Hủy giữa lúc nhập (ca 3)
- [x] Lỗi hệ tệp (ca 4) và nghiệm thu mốc (ca 5)
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] 5 ca có bộ thử, đỏ trước khi sửa (ca 5 đếm giao dịch thật)
- [x] Nhập hai lần cùng gói: mốc `workspace_commit_seq` không đổi ở lần hai
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh
  - Bộ kiểm cục bộ đã đạt. PR #266 gộp `c60aa19`: CI 5/5, Hà Đạt vòng 2 trên `d55eb3b`.

## Không làm

Kiểm gói và xem trước (P-A18); vùng tạm, hòa giải trùng và ghi dữ liệu (P-A25); lệnh Tauri và hộp chọn tệp (P-B24); màn nhập (P-B26, P-B28); dựng kho mới từ gói (P-A17); nhập `.docx`, `.md`, `.txt`.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 6/6 mục phiếu. Đã đọc báo cáo duyệt vòng 1 và các quyết định của chủ dự án trên PR #266. Đọc thêm các đoạn trong `import/staging.rs`, `import/resume.rs`, `file_errors.rs` và `rebuild/files.rs` để đối chiếu quyền dọn, biên công bố và thao tác ghi dùng chung.
- **Đã xong** Commit `3ce5e76` công bố vùng tạm của job sau khi xác thực bản chép riêng của lượt thử. Cùng job có thể nhập đúng một lần sau lỗi chép và mở lại kho. Giữ gói nguồn và căn cứ của job đã ghi bền. Nhập và dựng lại dùng chung thao tác ghi tại cùng độ lệch, mỗi đường giữ cách ánh xạ lỗi, trần đọc và điểm tiêm riêng.
- **Kiểm** `cargo test --locked -p lilikan-core staging_disk_full_is_a_workspace_error_after_partial_copy` đỏ trên `f80b1fb` sau rebase. Lần chép dừng sau 7 byte, giữ mốc và 0 biên nhận, rồi bị từ chối khi mở lại. Ca xanh sau sửa. Ca kề bên kiểm khóa quá ngân sách, thư mục thiếu căn cứ, đổi yêu cầu và tiếp tục sau lô đã commit. Tổng cộng 284 ca N1 và 876 ca Rust toàn kho đạt. Fmt, Clippy, bộ kiểm SQLite, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đều đạt. CI theo PR.
- **Còn mở** P-B24 nối lệnh và cờ hủy Core (đã đủ phụ thuộc).
- **Tiêu hao** 3 phiên. Môi trường không cung cấp % hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

Không có.
