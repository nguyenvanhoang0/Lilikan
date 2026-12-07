# P-A08 · Dọn lịch sử tự động theo tham số và so sánh hai mốc

- **Làn** A · **Bước** S2 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A05](P-A05-phien-ban-va-lich-su.md), [P-A09](P-A09-mo-kho-va-viet-tiep.md) · **Mở khóa** —

## Mục tiêu

Việc dọn mốc kỹ thuật theo `tham_so [lich_su]` giữ mốc được bảo vệ, và `ver_compare` trả khác biệt theo đoạn giữa hai mốc.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.3
- `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` mục `[lich_su]`
- `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql`
- `docs/phat-trien/sqlite/json/noi_dung.schema.json` (đơn vị đoạn)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/`

## Hợp đồng

`ver_compare` theo `lenh_nen_v0.toml`. Dọn lịch sử là hàm lõi gọi được từ việc nền (P-A06), không phải lệnh Tauri.

## Dữ liệu

Giữ theo `tham_so [lich_su]`: `moc_ky_thuat_so_luong` trong `moc_ky_thuat_cua_so`, một phiên mỗi ngày đến `moc_phien_hang_ngay`, một phiên mỗi tuần đến `moc_phien_hang_tuan_den`, tổng không quá `ngan_sach_tu_dong`. Đọc giá trị từ tệp tham số, không chép số vào mã. Blob không còn ai trỏ tới mới được xóa.

## Tiến độ

- [ ] Chọn mốc giữ theo từng tầng
- [ ] Ngân sách byte và xóa blob mồ côi
- [ ] `ver_compare` theo đoạn
- [ ] Thêm 06/12 (duyệt P-A05, [Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 4): `ver_create` phát `version.created`; khôi phục đổi nội dung phát `doc.saved`
- [ ] Thêm 06/12: dọn không xóa revision mới nhất có `is_content_write = 1` của mỗi Doc và nhánh
- [ ] Thêm 06/12: khôi phục gọi ca dùng của N3 trong cùng giao dịch để cập nhật quyền sửa khung và `docs.updated_utc_ms`
- [ ] Thêm 07/12 (A05-B1): `ver_set_main` gọi ca dùng điểm Viết tiếp của N3 (P-A09) trong cùng giao dịch: điểm của Doc chuyển sang tip bản được chọn, điểm không gian cập nhật nếu đang trỏ đúng Doc và nhánh (09 "Mở tài liệu và Viết tiếp", 17 §5.1). Kiểm cả hai phạm vi qua `ed_resume_get`

## Nghiệm thu

- [ ] Dọn không xóa mốc ghim, tip của phiên bản, mốc là căn cứ neo
- [ ] Bộ thử dựng lịch sử 200 ngày giả lập: số mốc còn lại đúng từng tầng
- [ ] Vượt ngân sách: xóa mốc tự động cũ nhất trước, không đụng mốc bảo vệ
- [ ] So sánh hai mốc trả đoạn thêm, bỏ, sửa; hai mốc giống nhau trả rỗng
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm giao diện Phiên bản; không lên lịch việc nền (chỉ đưa hàm).

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
