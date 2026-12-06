# P-B06 · Thành phần cơ bản: nút, trường, danh sách, tab và các trạng thái

- **Làn** B · **Bước** 2 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B02](P-B02-bo-ui-chung.md) · **Mở khóa** [P-B03](P-B03-vo-app-thu-vien.md)

## Mục tiêu

`app/src/lib/ui/basic/`: nút (các vai trò, có icon, đang chạy), trường chữ, ô chọn, công tắc, danh sách có chọn, tab, trạng thái rỗng, lỗi, đang tải; mỗi thành phần có tệp `*.catalog.svelte`.

## Đọc

- [Hệ thiết kế](../thiet-ke/van-ban/He-thiet-ke.md) phần thành phần
- [Trạng thái](../thiet-ke/van-ban/Trang-thai.md)
- [L3 · Quy tắc bố cục](../thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md) phần tab
- Mục Hợp đồng của [P-B02](P-B02-bo-ui-chung.md)

## Phạm vi sửa

`app/src/lib/ui/basic/`

## Hợp đồng

Không đổi. Chỉ dùng biến token của P-B02.

## Dữ liệu

—

## Miền hỗ trợ
- Trong miền: các chủ đề P-B02 đã dựng (`sys`, `giay_am`, `dark`); bàn phím; cửa sổ thường và hẹp; lỗi là `AppError` theo `loi.toml` (MHT-03).
- Ngoài miền: chế độ tương phản cao của Windows chỉ cần không mất focus và không mất chữ, chưa cần màu riêng (đến phiếu vỏ).
- Đã chốt 05/12 ([Tổng hợp quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md) XII): ba chủ đề `sys`, `giay_am`, `dark`; thang khoảng cách 4–72 px; khóa dịch trong khối `ui.basic.*` của `vi.json` ([quy-uoc-ma.md](../quy-trinh/quy-uoc-ma.md) §5).

## Tiến độ

- [ ] Nút, trường, ô chọn, công tắc
- [ ] Danh sách có chọn, tab
- [ ] Trạng thái rỗng, lỗi, đang tải
- [ ] Tệp catalog cho từng thành phần

## Nghiệm thu

- [ ] Bàn phím: Tab đi qua mọi thành phần; mũi tên đổi tab và mục danh sách; Space/Enter kích hoạt
- [ ] Vòng focus thấy rõ ở cả 3 chủ đề
- [ ] Trạng thái lỗi nhận một `AppError` và hiện theo `hien` trong `loi.toml`
- [ ] `svelte-check` không cảnh báo a11y
- [ ] **Người kiểm:** ảnh chụp catalog các thành phần ở chủ đề sáng và tối
- [ ] Mọi chữ hiện cho tác giả đi qua `t()` ([quy-uoc-ma.md](../quy-trinh/quy-uoc-ma.md) §5), khóa thêm vào `vi.json`
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm dropdown, dialog, menu (P-B07).

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
