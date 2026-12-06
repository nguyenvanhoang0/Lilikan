# P-B07 · Lớp phủ và bộ chọn: dropdown, dialog, menu

- **Làn** B · **Bước** 2 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B02](P-B02-bo-ui-chung.md) · **Mở khóa** [P-B03](P-B03-vo-app-thu-vien.md)

## Mục tiêu

`app/src/lib/ui/overlay/`: lớp đặt vị trí nổi dùng chung, dropdown chọn một (có tìm khi danh sách dài), dialog, menu ngữ cảnh và menu nút; theo các mẫu chọn một của A12. Mỗi thành phần có tệp `*.catalog.svelte`.

## Đọc

- [A12 · Mẫu bộ chọn](../thiet-ke/van-ban/A12-Mau-bo-chon.md)
- [Hệ thiết kế](../thiet-ke/van-ban/He-thiet-ke.md) phần thành phần
- [A11 · Các dạng cửa sổ](../thiet-ke/van-ban/A11-Cac-dang-cua-so.md) phần hộp thoại
- Mục Hợp đồng của [P-B02](P-B02-bo-ui-chung.md)

## Phạm vi sửa

`app/src/lib/ui/overlay/`

## Hợp đồng

Không đổi. Chỉ dùng biến token của P-B02. Có thể chạy song song P-B06 (khác thư mục, catalog tự gom).

## Dữ liệu

—

## Miền hỗ trợ
- Trong miền: như P-B06; thêm cửa sổ hẹp tới bề rộng tối thiểu của vỏ.
- Ngoài miền: như P-B06.
- Đã chốt 05/12: như P-B06, khóa dịch trong khối `ui.overlay.*`.
- Đã chốt 05/12: cửa sổ hẹp để kiểm là **760 px** bề rộng (dưới ngưỡng 840 px của L3, cùng mức người duyệt P-B02 đã dùng).

## Tiến độ

- [ ] Lớp đặt vị trí nổi (lật khi sát mép cửa sổ)
- [ ] Dropdown chọn một
- [ ] Dialog có bẫy focus
- [ ] Menu ngữ cảnh, menu nút

## Nghiệm thu

- [ ] Nhóm lựa chọn đơn trên 3 mục dùng dropdown; catalog có ví dụ đúng và sai
- [ ] Dialog: focus vào trong khi mở, Tab không thoát ra ngoài, Esc đóng, đóng trả focus về nút mở
- [ ] Dropdown, menu: mũi tên chọn, gõ chữ nhảy tới mục, Esc đóng không đổi giá trị
- [ ] Lớp nổi không tràn khỏi cửa sổ hẹp (760 px)
- [ ] **Người kiểm:** ảnh chụp dropdown, dialog, menu ở cửa sổ thường và hẹp (760 px)
- [ ] Mọi chữ hiện cho tác giả đi qua `t()` ([quy-uoc-ma.md](../quy-trinh/quy-uoc-ma.md) §5), khóa thêm vào `vi.json`
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm bộ lọc nhiều chọn, bảng màu, thanh nấc (đợt sau nếu màn hình cần).

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
