# P-A07 · Một luồng ghi, đọc song song và từ chối migration bị sửa

- **Làn** A · **Bước** S0 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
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
Chỉ các mã MHT ([mien-ho-tro.md](../quy-trinh/mien-ho-tro.md)).

## Tiến độ

- [ ] Luồng ghi riêng mỗi tệp, nhận việc qua kênh, trả kết quả cho bên gọi
- [ ] Kết nối đọc song song, không chặn khi đang ghi (WAL)
- [ ] Kiểm checksum và migration lạ khi mở

## Nghiệm thu

- [ ] Nhiều luồng cùng gọi `Vault::write`: các giao dịch chạy tuần tự, không `SQLITE_BUSY`
- [ ] Đọc trong lúc một giao dịch ghi dài đang chạy trả ngay dữ liệu đã commit trước đó
- [ ] Sửa một tệp migration giả lập rồi mở kho: `internal.bug`
- [ ] Thêm dòng `schema_migrations` lạ rồi mở kho: `vault.format_newer`
- [ ] Bộ thử của P-A01 (và phiếu A khác đã gộp) vẫn đạt không sửa
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi chữ ký API; không viết ca dùng nghiệp vụ.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
