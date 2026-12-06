# P-A05 · Phiên bản, bản chính và khôi phục mốc

- **Làn** A · **Bước** S2 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A04](P-A04-vong-ghi-ban-van.md) · **Mở khóa** [P-A08](P-A08-don-lich-su-va-so-sanh.md)

## Mục tiêu

Ca dùng N4 cho `ver_list`, `ver_create`, `ver_set_main`, `ver_restore`: tạo phiên bản v2 từ bản đang có, đặt bản chính (tự động hoặc chọn), khôi phục một mốc thành bản làm việc.

## Đọc

- [09 · N4](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#nen-phien-ban)
- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.3
- `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql`
- [A13 · Phiên bản và luồng mở](../thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/`; kiểu Req/Res sinh vào `app/src/lib/types/gen/`.

## Hợp đồng

Tên lệnh theo `lenh_nen_v0.toml`; mutation có `op_id`.

## Dữ liệu

Khôi phục là ghi revision mới trỏ về nội dung mốc cũ; không xóa, không sửa revision cũ.

## Tiến độ

- [x] `ver_list`
- [x] `ver_create`
- [x] `ver_set_main` và bản chính tự động
- [x] `ver_restore`

## Nghiệm thu

- [x] Bản chính tự động theo lần ghi nội dung mới nhất khi `ver.main_auto` bật; tắt thì giữ bản đã chọn
- [x] `ver_create` tạo v2 cùng nội dung, sửa v2 không đổi v1
- [x] Khôi phục một mốc tạo revision mới, lịch sử trước đó còn nguyên
- [x] Gửi lại cùng `op_id` không tạo phiên bản thứ hai
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không dọn lịch sử, không so sánh (P-A08). Không làm nhánh, tuyến.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
