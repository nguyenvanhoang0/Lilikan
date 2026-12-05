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
- Tiến trình thứ hai nhận `vault.locked` trước khi ghi theo MHT-05. Phần khóa liên tiến trình cần chốt cách làm trong phạm vi phiếu.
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

### Câu hỏi cho chủ dự án

- **A07-1, phần liên tiến trình còn chặn.** MHT-05 yêu cầu tiến trình thứ hai nhận `vault.locked` trước khi ghi. Workspace đặt Rust tối thiểu 1.88, còn `std::fs::File::try_lock` có từ 1.89. Dùng SQLite hiện có để giữ khóa liên tiến trình cần một tệp khóa riêng, chưa có trong bố cục kho đã chốt. Xin chốt tệp khóa qua phiếu TL hoặc xác nhận giao phần liên tiến trình cho P-A09, vốn đã có ca nghiệm thu hai tiến trình. [P-A09](P-A09-mo-kho-va-viet-tiep.md)
