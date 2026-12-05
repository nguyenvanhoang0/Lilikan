# P-A02 · Sổ đối tượng, Lưu trữ và sự kiện nền chạy đúng bất biến

- **Làn** A · **Bước** S1 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A01](P-A01-khung-luu-tru.md) · **Mở khóa** [P-A03](P-A03-cau-truc-thu-vien.md), [P-A04](P-A04-vong-ghi-ban-van.md), [P-A06](P-A06-viec-nen-va-anh.md), [P-C02](P-C02-cau-hinh-theo-pham-vi.md)

## Mục tiêu

Ca dùng N1 tạo đối tượng, lưu trữ, khôi phục, xóa vĩnh viễn (để `purged_stub`), ghi `core_events` cùng giao dịch và đọc theo con trỏ `event_consumers`.

## Đọc

- [09 · N1](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#nen-kho)
- [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) §4 danh mục loại, §6, §7
- `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql`
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §5 sự kiện

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/`

## Hợp đồng

Ghi và đọc qua `Vault::write`, `Vault::read` của P-A01 (không cầm `Connection`). Dùng `event_kind` trong `danh_muc_ma.toml`; payload theo `json/su_kien.schema.json`.

## Dữ liệu

Giữ sự kiện 90 ngày (`tham_so [su_kien]`); bên nhận quá hạn đánh dấu `rebuild_needed`.

## Miền hỗ trợ
Chỉ các mã MHT ([mien-ho-tro.md](../quy-trinh/mien-ho-tro.md)).

## Tiến độ

- [x] Tạo đối tượng và đọc sổ
- [x] Lưu trữ, khôi phục (bảng `archive_*`)
- [x] Xóa vĩnh viễn để `purged_stub`
- [x] `core_events` cùng giao dịch, con trỏ `event_consumers`, cắt sự kiện cũ

## Nghiệm thu

- [x] LT-05: lưu trữ rồi khôi phục Quyển kèm Chương không đổi dòng bảng khác ngoài `objects`, `archive_*`, `core_events`
- [x] LT-12: xóa dòng `objects` bị chặn; xóa vĩnh viễn để `purged_stub`
- [x] Sự kiện chỉ thấy sau khi giao dịch commit; rollback không để lại sự kiện
- [x] Con trỏ: bên nhận đọc tiếp đúng từ `last_seq`; cắt sự kiện cũ thì bên nhận chậm vào `rebuild_needed`
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm việc nền, gói, sao lưu.

## Bàn giao

- Commit triển khai `9a1c85b` sau rebase. Sửa A02-1, Q1, Q2 và Q4 ở `c0bd6fc`. Sửa A02-2, Q3 và N12 ở `46141f8`.
- Đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (64 ca).
- Đạt `python3 docs/phat-trien/sqlite/kiem_tra.py` (1859 mục), `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` (211 mục), `python3 tools/check_boundaries.py` (102 mục) và `python3 tools/check_generated_ts.py`.
- Đạt `pnpm run check`, `pnpm run lint`, `pnpm run format:check` trong `app/`.
- Phiếu kế [P-A03](P-A03-cau-truc-thu-vien.md). P-A02 cũng mở khóa P-A04, P-A06 và P-C02 sau khi gộp.
- Hạn mức đã dùng chưa có số đo.

### Bất biến khi sửa sau duyệt vòng 1

- **A02-1 (LT-06, LT-12)** · Mọi bộ dọn đã cài nhận cùng giao dịch và danh sách mục, kể cả mô-đun đang tắt. Một bộ dọn lỗi thì dữ liệu và lượt cũ được giữ, không có dấu stub hay sự kiện mới. Thành công giữ ID của các mục, phát một sự kiện cho cả lượt và khi thử lại không dọn lặp.
- **A02-2 (XN-04)** · Mốc đối chiếu thuộc đúng snapshot đã quét. Cập nhật mốc và trạng thái chạy cùng giao dịch, giữ các sự kiện phát sinh sau snapshot cho lần đọc tiếp. Bên nhận mới bắt đầu từ mốc hiện tại sau lần dựng đầu. Cắt sự kiện chưa xử lý vẫn yêu cầu đối chiếu.

### Hồi quy sau duyệt vòng 1

Chạy `cargo test -q -p lilikan-core <tên_ca>` cho từng ca. Bản trước sửa dựa trên `0b02ff1` sau rebase.

| Mục | Ca thử | Trước sửa | Sau sửa |
|---|---|---|---|
| A02-1 | `purge_removes_data_through_cleaners_even_for_paused_module` | Đỏ (101). Sau purge còn một hồ sơ Wiki và một tham chiếu Timeline. | Xanh. Hai bộ dọn chạy trong giao dịch. Thử lại cùng `op_id` giữ nguyên kết quả. |
| A02-1 | `purge_rolls_back_when_a_cleaner_fails` | Bổ sung cùng API nhận bộ dọn. | Xanh. Lỗi bộ dọn thứ hai hoàn tác cả hai bước dọn, giữ lượt archive và sự kiện cũ. |
| A02-2 | `rebuild_resumes_at_the_scanned_sequence` | Đỏ (101). Luồng đăng ký lại từ ca duyệt giữ `rebuild_needed`. | Xanh. Hoàn tất theo snapshot và đọc lại `doc.saved` được commit trong lúc quét WAL. |
| Q3 | `new_consumer_starts_at_current_sequence` | Đỏ (101). Mốc bên nhận mới là 0 dù đã có sự kiện. | Xanh. Đăng ký từ mốc hiện tại hoặc mốc của lần dựng đầu rồi đọc tiếp phần phát sinh. |
| XN-04 | `rebuild_requires_a_new_snapshot_if_later_events_expire` | Bổ sung cùng API hoàn tất đối chiếu. | Xanh. Nếu phần sự kiện sau snapshot đã bị cắt, bên nhận tiếp tục ở `rebuild_needed`. |
| Q1 | `archiving_skips_children_already_archived_separately` | Đỏ (101) với `notfound.archived` cho Chương đã lưu trữ riêng. | Xanh. Gốc được lưu trữ và khôi phục theo lượt, Chương giữ lượt riêng. |
| Q4 | `empty_volume_can_be_purged_without_archiving` | Bổ sung cùng API xóa Quyển rỗng. | Xanh. N2 kiểm rỗng trong giao dịch. N1 ghi một lượt `purge` và giữ `purged_stub`. |

### Quyết định của chủ dự án

- **Q1 và Q4** · N2 xác định mục đi cùng và kiểm Quyển rỗng. N1 bỏ qua mục đã lưu trữ riêng và chỉ khôi phục mục của lượt hiện tại. Quyển rỗng đi thẳng qua `purge_empty_volume`.
- **Q2** · Một sự kiện mỗi lượt, payload có `op_id` và danh sách UUID. `context_id` để trống theo Chia nhóm §6. Bổ sung trường khi có bên nhận cần.
- **Q3** · Khi quét, lấy mốc cao nhất đã cấp trong cùng snapshot WAL, kể cả khi dòng ứng với mốc đã bị cắt. Đặt `last_seq` và trạng thái chạy cùng giao dịch. Bên nhận mới bắt đầu ở mốc của lần dựng đầu.
- **Q5** · MHT-02 đưa ca tệp journal ngoài WAL về [P-A11](P-A11-don-dep-lan-a.md) theo quyết định của chủ dự án.
- **N12** · Build script dùng crate `toml` đã khai cấp workspace để đọc `[su_kien].giu_su_kien_nen.gia_tri`. Chuỗi số mili giây được đưa vào lõi khi biên dịch.
- Sinh bảng danh mục Rust và mở rộng đối chiếu validator với schema thuộc đợt TL dọn dẹp theo review vòng 1.

### Câu hỏi cho chủ dự án

Các câu hỏi Q1–Q5 đã được chốt trong Chia nhóm §6, XN-04 và PR #30.
