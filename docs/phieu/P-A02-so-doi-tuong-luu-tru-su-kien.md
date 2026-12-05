# P-A02 · Sổ đối tượng, Lưu trữ và sự kiện nền chạy đúng bất biến

- **Làn** A · **Bước** S1 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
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

- [ ] Tạo đối tượng và đọc sổ
- [ ] Lưu trữ, khôi phục (bảng `archive_*`)
- [ ] Xóa vĩnh viễn để `purged_stub`
- [ ] `core_events` cùng giao dịch, con trỏ `event_consumers`, cắt sự kiện cũ

## Nghiệm thu

- [ ] LT-05: lưu trữ rồi khôi phục Quyển kèm Chương không đổi dòng bảng khác ngoài `objects`, `archive_*`, `core_events`
- [ ] LT-12: xóa dòng `objects` bị chặn; xóa vĩnh viễn để `purged_stub`
- [ ] Sự kiện chỉ thấy sau khi giao dịch commit; rollback không để lại sự kiện
- [ ] Con trỏ: bên nhận đọc tiếp đúng từ `last_seq`; cắt sự kiện cũ thì bên nhận chậm vào `rebuild_needed`
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm việc nền, gói, sao lưu.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
