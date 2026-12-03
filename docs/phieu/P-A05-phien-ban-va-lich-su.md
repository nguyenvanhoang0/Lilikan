# P-A05 · Phiên bản, bản chính, khôi phục và dọn lịch sử tự động

- **Làn** A · **Bước** S2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A04](P-A04-vong-ghi-ban-van.md) · **Mở khóa** —

## Mục tiêu

`ver_list`, `ver_create`, `ver_set_main`, `ver_restore`, `ver_compare`; dọn mốc kỹ thuật theo tham số, giữ mốc được bảo vệ.

## Đọc

- [09 · N4](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#nen-phien-ban)
- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.3
- `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql`
- Bảng A13 (docs/thiet-ke)

## Phạm vi sửa

`crates/lilikan-core/src/nen/n4_phien_ban/`

## Hợp đồng

Không đổi.

## Dữ liệu

Giữ theo `tham_so [lich_su]`: 12 mốc/24 giờ, phiên ngày 30 ngày, tuần đến 180 ngày, ngân sách 512 MiB.

## Nghiệm thu

- [ ] Bản chính tự động theo lần ghi nội dung mới nhất khi `ver.main_auto` bật
- [ ] Khôi phục một mốc tạo revision mới, không xóa lịch sử
- [ ] Dọn không xóa mốc ghim, tip, căn cứ neo
- [ ] So sánh hai mốc trả khác biệt theo đoạn
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm nhánh, tuyến.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
