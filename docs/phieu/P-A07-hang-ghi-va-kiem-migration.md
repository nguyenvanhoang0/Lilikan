# P-A07 · Một luồng ghi, đọc song song và từ chối migration bị sửa

- **Làn** A · **Bước** S0 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A01](P-A01-khung-luu-tru.md) · **Mở khóa** [P-A09](P-A09-mo-kho-va-viet-tiep.md), [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

Thay phần cài đặt của `Vault::write`/`Vault::read` (P-A01) bằng hàng ghi tuần tự một luồng mỗi tệp và các kết nối đọc song song, **không đổi chữ ký**; khi mở kho, kiểm checksum migration đã chạy và từ chối kho có migration lạ.

## Đọc

- [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) §3 kết nối, §6 bất biến
- Mục Hợp đồng của [P-A01](P-A01-khung-luu-tru.md)
- `docs/phat-trien/hop-dong/loi.toml` các mã `vault.*`, `internal.bug`

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (mô-đun con `storage`)

## Hợp đồng

Không đổi. Chữ ký `Vault::write`, `Vault::read` giữ như P-A01; phiếu khác đang dùng chúng không phải sửa.

Lỗi khi mở:

- Tệp migration đã chạy mà checksum khác bản nhúng: `internal.bug` (bản dựng hỏng, không phải lỗi kho).
- `schema_migrations` có migration mà bản app không biết: `vault.format_newer`.

## Dữ liệu

Số kết nối đọc không phải tham số sản phẩm. Cần cấu hình thì ghi câu hỏi ở Bàn giao để thêm vào `tham_so_mac_dinh.toml`; không tự đặt hằng có ý nghĩa sản phẩm.

## Miền hỗ trợ
Áp dụng MHT-02 và MHT-05 ([mien-ho-tro.md](../quy-trinh/mien-ho-tro.md)).

## Tiến độ

- [x] Luồng riêng mỗi tệp cấp lượt ghi tuần tự qua kênh, giao dịch và kết quả ở luồng gọi
- [x] Kết nối đọc song song, không chặn khi đang ghi (WAL)
- [x] Kiểm checksum và migration lạ khi mở

## Nghiệm thu

- [x] Nhiều luồng cùng gọi `Vault::write`: các giao dịch chạy tuần tự, không `SQLITE_BUSY`
- [x] Đọc trong lúc một giao dịch ghi dài đang chạy trả ngay dữ liệu đã commit trước đó
- [x] Sửa một tệp migration giả lập rồi mở kho: `internal.bug`
- [x] Thêm dòng `schema_migrations` lạ rồi mở kho: `vault.format_newer`
- [x] Bộ thử của P-A01 (và phiếu A khác đã gộp) vẫn đạt không sửa
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi chữ ký API; không viết ca dùng nghiệp vụ.

## Bàn giao

### Bất biến khi sửa sau duyệt vòng 1

- Cùng tiến trình, các lượt mở cùng đường dẫn dùng chung một kho và một hàng ghi mỗi tệp. Giao dịch đều lần lượt nhận kết nối, cả sau khi lượt trước rollback. Bộ thử hồi quy A07-1 là `reopened_vaults_share_the_write_queue`. Ca rollback đã có ở `commits_only_when_write_succeeds`.
- Kho mới và kho đã nhả hết lượt mở vẫn có thể dựng hoặc kiểm lại sổ migration trong `BEGIN IMMEDIATE`. Các ca P-A01 đã có bộ thử cho tạo kho, mở lại, từ chối ID lạ, rollback migration và phục hồi sau gián đoạn.
- Mọi câu SQL trong một closure đọc thấy cùng mốc đã commit, trong khi giao dịch ghi vẫn có thể commit. Bộ thử `read_keeps_one_snapshot_across_a_commit`.
- Nếu sổ có cả checksum sai và migration lạ, `internal.bug` đi trước `vault.format_newer`. Bộ thử `prefers_checksum_mismatch_to_unknown_migration` đi cùng hai ca mã lỗi riêng đã có.

- Commit mã sau rebase `31dc69f`. Commit sửa sau duyệt vòng 1 `bc9a8e2`.
- Trên Linux, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (54 bài thử) và `git diff --check` đều đạt.
- DDL và hợp đồng đạt `python3 docs/phat-trien/sqlite/kiem_tra.py` (1859 ca) và `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` (211 ca).
- Mọi `tools/check_*.py` đạt, gồm `check_boundaries.py` và `check_generated_ts.py`.
- Trong `app/`, `pnpm run check`, `pnpm run lint` và `pnpm run format:check` đều đạt.
- P-A11 nhận ca tệp `DELETE` ngoài MHT-02 và bộ thử lượt ghi đã chờ khi lượt trước rollback hoặc panic. P-C06 nhận việc nâng SQLite đã vá WAL-reset. P-A09 tiếp tục sau khi đủ phụ thuộc, gồm P-A11.
- PR #30 đã chốt luồng gọi, giao dịch đọc, `BEGIN IMMEDIATE`, thứ tự lỗi và mô tả `vault.format_newer` trong danh mục. [Quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/25#issuecomment-7434417344)

### Kết quả hồi quy

Lệnh `cargo test -q -p lilikan-core foundation::n1_vault::storage::tests::` trên `1c56e7d` có thêm ba ca hồi quy cho kết quả 14 đạt, 3 lỗi. Sau `bc9a8e2`, cả 17 ca đạt.

| Ca | Trước sửa | Sau sửa |
|---|---|---|
| A07-1 trong một tiến trình | Lượt ghi từ kho mở lần hai trả `db.busy` khi lượt đầu giữ giao dịch 6.200 ms. | Hai lượt lần lượt thành công cùng hàng ghi. |
| Q2 | Hai lần đọc trong một closure thấy `(0, 1)` sau commit xen giữa. | Cùng closure thấy `(0, 0)`. Lượt đọc tiếp theo thấy `1`. |
| Q4 | Dòng migration lạ đứng trước làm trả `vault.format_newer`. | Checksum sai của migration đã biết trả `internal.bug` trước. |

### Bất biến của bảng tra kho sau duyệt vòng 2

- Mở lần hai cùng đường dẫn khi kho còn sống dùng chung hàng ghi. Ca `reopened_vaults_share_the_write_queue`.
- Các đường dẫn khác nhau cùng trỏ đến một kho dùng chung đối tượng, với mọi kết nối đọc và ghi bám đường dẫn chuẩn hóa lúc mở. Ca `alias_and_real_path_use_the_same_vault_for_reads_and_writes` trên Unix đổi đích symlink và kiểm giá trị ở cả hai kho.
- Sau khi đóng hết các lượt mở, lần mở tiếp theo dựng đối tượng mới và đọc lại được dữ liệu đã commit. Ca `opens_a_new_storage_after_the_last_handle_closes`.
- Mở lỗi ở tệp sau khi đã mở các tệp trước không đăng ký kho dở dang. Có thể mở lại khi nguyên nhân lỗi đã được xử lý. Ca `retries_open_after_a_later_file_fails_migration_check`.

Theo MHT-05, [P-A09](P-A09-mo-kho-va-viet-tiep.md) nhận khóa liên tiến trình (`vault.locked`) và phát hiện thư mục kho thay đổi từ bên ngoài qua `vault_status`. [P-A11](P-A11-don-dep-lan-a.md) nhận việc giới hạn chờ khởi tạo theo từng đường dẫn. [Quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/25#issuecomment-7435553975)

### Kết quả kiểm vòng 3

- Rebase lên `main` tại `f676342`, giữ trạng thái các phiếu và bộ thử P-A02 từ `main`.
- Lệnh `cargo test --locked -q -p lilikan-core storage::tests::` trước sửa cho 31 ca đạt và 4 ca lỗi. Ca hồi quy symlink đọc `22` từ kho B, thay vì `11` từ kho A. Ba ca P-A02 vướng giao dịch đọc lồng sau rebase.
- Commit `305bd68` dùng chung đường dẫn chuẩn hóa cho bảng tra và các kết nối. `read_event_snapshot` dùng giao dịch đọc của kho để giữ cả phép quét và mốc sự kiện trong cùng giao dịch. Chạy lại cùng lệnh đạt 35/35, gồm ca symlink đọc `11` trước khi ghi và `12` sau khi ghi, còn kho B giữ `22`.
- Trên Linux, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (74 ca, gồm 69 ca lõi) và `git diff --check` đều đạt. Kiểm DDL đạt 1.860 ca, hợp đồng đạt 211 ca, mọi `tools/check_*.py` đạt. Trong `app/`, `pnpm run check`, `pnpm run lint` và `pnpm run format:check` đều đạt.
