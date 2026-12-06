# P-A06 · Việc nền chạy lại được và kho byte ảnh theo hash

- **Làn** A · **Bước** S1 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md) · **Mở khóa** —

## Mục tiêu

Khung `op_jobs`/`op_attempts` (job_id ổn định, thử lại, hủy ở biên lô) và lưu byte ảnh theo SHA-256 vào thư mục kho.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.4, §6.4
- `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` (op_*, asset_objects)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/`

## Hợp đồng

Sự kiện tiến độ `job://<id>` do adapter phát; lõi chỉ ghi trạng thái.

## Dữ liệu

Ảnh ghi tệp tạm rồi đổi tên; hash trùng dùng lại.

## Miền hỗ trợ
- Trong miền: việc chạy lại theo cùng `job_id`; hủy ở biên lô; tệp byte ảnh do Lilikan ghi vào thư mục kho, tên theo SHA-256; ngắt giữa lúc ghi tệp.
- Ngoài miền: tệp byte bị sửa hoặc xóa ngoài app được phát hiện khi đọc (hash không khớp, thiếu tệp) và báo `io.unreadable`, không tự sửa.
- Đã chốt 05/12: ghi tệp byte vào tệp tạm rồi đổi tên sang tên hash, để ngắt giữa chừng không để lại tệp dở mang tên hash; thời gian theo MHT-04.

## Tiến độ

- [x] `op_jobs`, `op_attempts` và chạy lại theo `job_id`
- [x] Hủy ở biên lô
- [x] Kho byte ảnh theo SHA-256, ghi tạm rồi đổi tên

## Nghiệm thu

- [x] Ngắt giữa việc: chạy lại cùng job_id tiếp từ lô còn dở
- [x] Hủy dừng ở biên lô, trạng thái `op.cancelled`
- [x] Cùng ảnh nhập hai lần chỉ một tệp byte
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm gói sao lưu (bước 5).

## Bàn giao

- Commit nhận phiếu `3d749fc`, triển khai `9fc549c`, sửa A06-1 `f7b6771`. Nhánh đã rebase lên `23a562d`.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` đạt trên Linux. Rust có 134 ca đạt, 1 ca P-C03 đã có từ trước được đánh dấu bỏ qua.
- `python3 docs/phat-trien/sqlite/kiem_tra.py`, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` và mọi `tools/check_*.py` đạt. `pnpm run check`, `pnpm run lint`, `pnpm run format:check` trong `app/` đều đạt.
- Miền áp dụng: MHT-02, MHT-04, MHT-05. Có ca tự động ngắt tiến trình giữa lô và trước/sau khi công bố byte ảnh.
- [P-A08](P-A08-don-lich-su-va-so-sanh.md) dùng khung việc nền để gọi hàm dọn lịch sử. [P-A09](P-A09-mo-kho-va-viet-tiep.md) nhận phần dọn tệp ảnh tạm theo A06-Q4.

### Sửa sau duyệt vòng 1

**Bất biến công bố ảnh (A06-1, 17 §5.4, MHT-02 và MHT-05)**

- Giao dịch từ kho khác bị từ chối trước khi tạo tên hash hoặc ghi metadata ở cả hai kho; nhập lại đúng kho vẫn đọc được ảnh (`rejects_publication_in_another_vault`).
- Cùng kho chỉ công bố ảnh qua giao dịch ghi Workspace. Khi dùng tệp SQLite khác hoặc giao dịch đọc, kho giữ nguyên byte và metadata (`publication_requires_workspace_write_transaction`).
- Khi công bố hợp lệ, cùng hash dùng một tệp và một dòng metadata nhất quán (`repeated_import_reuses_one_file_and_row`). Nếu ngắt khi ghi tạm hoặc sau đổi tên nhưng trước commit, tên hash chỉ có thể trỏ đến byte hoàn chỉnh (`recovers_after_interrupting_asset_write_or_publication`).

**Kiểm hồi quy**

- Trước khi sửa, chạy `cargo test --locked -p lilikan-core -q storage::tests::assets` trên `675b0a9` với hai ca mới. Kết quả 4 đạt, 2 lỗi. Ca A06-1 thấy kho A có byte và 0 dòng metadata, kho B thiếu byte và có 1 dòng. Lần nhập lại vào B trả `io.unreadable`. Ca giao dịch nhầm tệp và giao dịch đọc cũng thất bại.
- Sau khi sửa ở `f7b6771`, cùng lệnh đạt 6/6. Giao dịch sai đích trả `conflict.state` trước khi công bố hash hoặc thay đổi metadata.

### Quyết định của chủ dự án sau duyệt vòng 1

[Nguồn quyết định](https://github.com/nguyenvanhoang0/Lilikan/pull/44#issuecomment-7453791102)

- **A06-Q1** · Nếu lô cuối commit thành công, việc ở pha `done`. Hủy khi còn lô chưa commit lưu pha `cancelled` và trả lỗi có thể thử lại `op.cancelled`.
- **A06-Q2** · Gọi thực thi chồng cùng `job_id` trả `conflict.state`. Bên gọi đọc tiến độ qua `vault_job_status`. `item_count` là số mục đã commit và là vị trí chạy tiếp.
- **A06-Q3** · `job_kind` dùng tên lệnh khởi tạo việc trong `lenh_nen_v0.toml`. `format_code` dùng mã `import_source` trong `danh_muc_ma.toml`.
- **A06-Q4** · P-A09 xóa tệp tạm trong thư mục ảnh khi mở kho. V0 giữ lại byte hash chưa có tham chiếu để lần nhập lại dùng được. Việc dọn byte hash giao cho phiếu bảo trì sau.

Các mục **Nên sửa** còn lại theo [duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/44#pullrequestreview-6207416213) thuộc phiếu TL dọn dẹp của đợt.
