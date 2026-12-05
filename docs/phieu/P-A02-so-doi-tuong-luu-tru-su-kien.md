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

- Commit mã `a912d7e`.
- Đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (57 ca).
- Đạt `python3 docs/phat-trien/sqlite/kiem_tra.py` (1858 mục), `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` (211 mục), `python3 tools/check_boundaries.py` (102 mục) và `python3 tools/check_generated_ts.py`.
- Đạt `pnpm run check`, `pnpm run lint`, `pnpm run format:check` trong `app/`.
- Phiếu kế [P-A03](P-A03-cau-truc-thu-vien.md). P-A02 cũng mở khóa P-A04, P-A06 và P-C02 sau khi gộp.
- Hạn mức đã dùng chưa có số đo.

### Câu hỏi cho chủ dự án

- **LT-05, LT-12** · N1 nhận danh sách mục đi cùng từ phần sở hữu, kiểm cùng phạm vi, rồi khôi phục hoặc xóa vĩnh viễn cả lượt của gốc. N2 xác định Chương đi cùng Quyển theo nhánh nào nếu Chương có vị trí khác nhau giữa các nhánh? Có cần ca dùng cho một mục con riêng lẻ trong lượt?
- **Hợp đồng sự kiện §5** · Theo ca LT-05, mỗi lượt phát một sự kiện cho gốc. Payload chứa `op_id` và `items` là các UUID, gồm cả gốc. Cấu trúc này dùng được cho các bên nhận khi xử lý vòng đời và dọn dữ liệu của phần sở hữu sau `object.purged` chứ?
- **XN-04** · N1 đánh dấu `rebuild_needed` khi cắt mất sự kiện chưa xác nhận. Bên nhận xác nhận hoàn tất đối chiếu tại mốc nào để tiếp tục đọc?
- **MHT-02, P-A01** · Khi tệp có `application_id` khớp nhưng đang ở chế độ journal khác WAL, đường mở kho hiện có có thể chuyển tệp sang WAL. Nên đặt kiểm tra từ chối trước khi ghi ở P-A07 hay một phiếu riêng?
