# Lilikan · Quy chuẩn phiếu thiết kế màn (F5 lô 0–4)

- **Tạo lúc** 2026-12-16 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Phiếu thiết kế trên canvas [P-T08](../phieu/P-T08-thiet-ke-chot-muc-mac-dinh-a0.md) đến [P-T21](../phieu/P-T21-thiet-ke-chinh-hop-sau-moi-lo.md) (mọi phiếu này trỏ về đây thay vì chép lại); bảng [F5 Nhóm việc](../thiet-ke/van-ban/F5-Nhom-viec.md) (mỗi nhóm N… một phiếu); [phieu-viec.md](phieu-viec.md) mục «Phiếu UI/UX» (phiếu dựng làn B viết sau khi bảng chốt).
- **Bản sửa của** Không có.

Áp dụng cho phiếu Làn TL, dấu UI/UX (thiết kế trên canvas) do **Claude 1** (tài khoản mở được canvas gốc «Lilikan · Thiết kế UI/UX») nhận. Claude 1 thiết kế và chịu trách nhiệm chỉnh hợp các bảng với nhau. TL chép bảng về `docs/thiet-ke/`, cập nhật F5 và viết phiếu dựng (làn B) cùng phiếu nối dây. Đầu ra của phiếu thiết kế phải đủ để một AI khác dựng màn mà không mở canvas: mọi thứ cần biết nằm trong mục **Đặc tả màn** (§8).

## 1. Đọc gì, một lần mỗi phiên

Đọc theo thứ tự, chỉ các mục ghi ở đây; phiếu chỉ thêm phần riêng của nhóm.

| # | Bảng (bản chữ ở `docs/thiet-ke/van-ban/`) | Mục | Để làm gì |
|---|---|---|---|
| 1 | `He-thiet-ke.md` | Năm nguyên tắc, Thành phần nền, Phím tắt Windows | Nguyên tắc, nút, trạng thái lưu, hàng danh sách, trường nhập, cảnh báo |
| 2 | `A1-1-Nen-tang-chung.md` | §1–§5 | Token theo chủ đề, navbar, thanh trạng thái, điều khiển Cài đặt, khối thu gọn |
| 3 | `L3-Quy-tac-bo-cuc.md` | §4–§7, §10 | Vai trò khung, tab, bố cục trong tab, bảng phím đã có |
| 4 | `A11-Cac-dang-cua-so.md` | §1, §3, §4 | Chọn dạng cửa sổ theo số mục, quy tắc chung của cửa sổ |
| 5 | `A12-Mau-bo-chon.md` | §1, §4 | Chọn mẫu bộ chọn bằng bốn câu hỏi |
| 6 | `A3-Form-thiet-ke-lai.md` | §0, §1, §7 | Ba tầng của form, bộ icon, quy tắc nhập liệu (đoán rồi cho đổi, không vẽ ô trống, việc hoàn tác được thì không hỏi) |
| 7 | `Trang-thai.md` | toàn bảng | Trạng thái không được nói dối: trống, lỗi lưu, chỉ đọc |
| 8 | `F4-Mat-do-man-hinh.md` | §1, §4 | Cách đo và ngưỡng mật độ, nguyên nhân chung |
| 9 | `F2-Luong-thao-tac.md` | §1 | Cách đếm thao tác, các nhóm Có chỗ đứng, Nhiều thao tác, Lối vào cụt |
| 10 | `A1-2-Quyet-dinh-va-lo-trinh.md` | tra theo số hàng phiếu ghi | Quyết định đã chốt; không chốt lại |

## 2. Tái dùng trước, vẽ mới sau

Trước khi vẽ một điều khiển, tra hai nơi theo thứ tự:

1. **Thành phần đã có trong app** (dựng theo canvas, đã gộp): `app/src/lib/ui/basic/` (Button, Checkbox, Switch, TextField, Tabs, SelectableList, EmptyState, ErrorState, LoadingState, Spinner) và `app/src/lib/ui/overlay/` (Dialog, Dropdown có ô lọc, nhóm và chọn nhiều của P-B39, MenuButton, MenuList, ContextMenu, Picker). Token màu thanh và toast: P-B40. Thanh cuộn: P-B38.
2. **Mẫu đã chốt trên canvas**: dạng cửa sổ theo số mục (A11 §1: menu ≤ 7 mục ổn định, popover có ô lọc 8–30, cửa sổ vừa 30–150, cửa sổ lớn cho Wiki, nhân vật, ảnh); bộ chọn (A12); form Tạo mới, Ghi và sửa, «Xóa và hoàn tác», «Xóa vĩnh viễn» (A3, F24); hộp Dời, Sao chép, Liên kết trích dẫn (Trang-thai §5); thẻ việc nền, bảng lỗi (B4); khối thu gọn (A1.1 §5).

Cần biến thể mới thì ghi vào mục **Thành phần mới** của Đặc tả màn: tên, khác mẫu gần nhất ở đâu, mọi chỗ sẽ dùng. Một thành phần mới chỉ dùng ở một chỗ là dấu hiệu nên dùng lại mẫu cũ.

## 3. Chỉ số đích của mỗi màn

Đo như F4 (khung 1440 × 900, mỗi trạng thái mở là một màn, chỉ đếm phần trong khung nhìn) và đếm thao tác như F2 (từ thanh điều hướng, mỗi lần bấm hoặc một phím tắt là 1).

| Chỉ số | Đích | Ngoại lệ |
|---|---|---|
| Thao tác tới việc thường dùng | ≤ 3 | Việc hiếm được 4, khi có thêm đường qua Bảng lệnh hoặc phím |
| Lối vào cụt (nút bấm ra toast «bước sau», trang giữ chỗ) | 0 | Việc thuộc N13 «Để sau»: ẩn nút, không để nút cụt |
| Mật độ | Thoáng: ≤ 40 điều khiển và ≤ 1.200 ký tự | Dày (41–70 hoặc 1.201–2.000) phải ghi lý do; không có màn Ngợp |
| Đích bấm | ≥ 24 px | Đích nằm trong dòng chữ |
| Cỡ chữ trên một màn | ≤ 4 | — |
| Nút lặp theo từng dòng | Hiện khi rê chuột hoặc focus dòng | Nút chính duy nhất của dòng |
| Bề rộng 1100 px | Không vỡ, cửa sổ lớn chiếm khung nội dung (A11 §4) | — |

Mỗi màn có đổi ghi số **trước → sau** (điều khiển, ký tự, thao tác) như bảng N7 ở F5.

## 4. Luồng vào và ra

Mỗi màn ghi đủ:

- **Lối vào**: thanh điều hướng, menu ⋯ của hàng hay trang, chuột phải, Bảng lệnh (Ctrl+Shift+P), phím tắt, liên kết từ màn khác, việc trong Cần xử lý. Ghi số thao tác của từng lối.
- **Lối ra**: Esc, Quay lại, sau khi xong đi đâu, focus trả về đâu.
- **Cập nhật F1** (sơ đồ điều hướng) và **F2** (hàng chức năng, cột đường vào và số thao tác) cho mọi chức năng có lối mới.

## 5. Bảng tương tác (bắt buộc mỗi màn)

Một hàng cho mỗi phần tử bấm được hoặc nhận phím; ô không áp dụng ghi «—».

| Phần tử | Chuột: bấm · nhấp đôi · chuột phải · kéo | Rê chuột, focus | Bàn phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| ví dụ: hàng Chương ở mục lục | bấm mở · nhấp đôi đổi tên tại chỗ · chuột phải menu ⋯ · kéo đổi thứ tự | hiện ⧉ và ⋯ | ↑↓ chọn, Enter mở, F2 đổi tên, Shift+F10 menu | đổi thứ tự: hàng đứng ở chỗ mới, không toast | Ctrl+Z |

Quy tắc điền:

- **Rê chuột**: chỉ để lộ thao tác phụ hoặc chú thích. Thứ gì hiện khi rê cũng hiện khi focus bàn phím. Không đặt thao tác duy nhất chỉ ở trạng thái rê.
- **Chuột phải**: mở đúng các mục của menu ⋯ cùng chỗ, cùng thứ tự.
- **Kéo**: luôn có đường không kéo (lệnh trong menu ⋯ hoặc phím) và ghi đường đó trong cùng hàng.
- **Nhấp đôi**: chỉ đổi tên tại chỗ hoặc mở; ghi rõ là việc nào.
- **Phím tắt**: tra bảng phím ở L3 §10, He-thiet-ke và A1.2 (#11 Ctrl+,; #17 Ctrl+Shift+F; #83 Ctrl+K giữ cho Liên kết, Ctrl+P Mở nhanh, Ctrl+Shift+P Bảng lệnh). Không lấy phím mà bộ gõ Telex, VNI đang xử lý (He-thiet-ke). Phím mới ghi vào bảng **Phím mới** của Đặc tả màn và hiện trong chú thích nút, mục menu.
- **Phản hồi**, chọn theo bậc:
  1. *Tại chỗ*: lỗi nhập ngay dưới trường; việc nền hiện tiến độ trong khối của nó.
  2. *Toast*: chỉ báo việc đã xong mà hoàn tác được, kèm nút Hoàn tác. Toast không mang thông tin không có ở nơi khác, không phải lối cụt. Màu theo `--color-toast` (P-B40).
  3. *Xem trước tác động*: việc chạm nhiều mục (gộp, dời hàng loạt, xóa có dây chuyền) vẽ ra cái sẽ đổi trước khi bấm, theo A3 §7.
  4. *Hộp xác nhận*: chỉ cho việc không hoàn tác được (xóa vĩnh viễn, ghi đè). Việc hoàn tác được thì không hỏi.
- **Cửa sổ**: chọn dạng theo số mục (A11 §1). Mở là focus ô đầu hoặc ô tìm; Esc đóng; Tab không lọt ra ngoài; đóng thì trả focus về nút đã mở; không lồng quá một cấp.

## 6. Trạng thái phải vẽ

Mỗi màn có: bình thường; trống (lần đầu và sau khi lọc); đang tải hoặc việc nền đang chạy; lỗi (theo mã ở `loi.toml`, đúng câu chữ, có việc làm tiếp); chỉ đọc hoặc kho khóa; mô-đun hay mức đang tắt (lối vào ẩn, không cụt); nhiều dữ liệu (500 Chương, 300 hồ sơ, tên tiếng Việt dài); năm chủ đề (Sáng, Giấy ấm, Ngà, Đồng cỏ, Tối) và Tương phản cao của Windows.

## 7. Dữ liệu và chữ

- Mỗi chữ hay số trên màn ứng với một trường đã có (DDL, `lenh_nen_v0.toml`, hợp đồng đọc). Chưa có thì ghi dòng **Cần chốt** trong bảng đối chiếu dữ liệu, không dừng chờ và không tự đặt mã, tên lệnh hay số.
- Chữ giao diện viết như sẽ hiện thật; TL chép vào `vi.json` khi chốt.

## 8. Đầu ra: mục «Đặc tả màn» trên bảng

Mỗi màn một khối chữ trên bảng canvas, theo đúng thứ tự:

1. **Màn** — tên, bảng, phạm vi (Truyện, Quyển, Chương, Thư viện).
2. **Lối vào và lối ra** — §4, kèm số thao tác.
3. **Bố cục** — vùng, thứ tự đọc, cái gì thu gọn, khung dạng gì (A11).
4. **Thành phần tái dùng** — tên thành phần trong app hoặc mẫu canvas; **Thành phần mới** nếu có (§2).
5. **Bảng tương tác** — §5.
6. **Phím mới** — phím, lệnh, nơi có hiệu lực, đã kiểm xung đột với bảng nào.
7. **Trạng thái** — §6, mỗi trạng thái một câu chữ thật.
8. **Chỉ số** — §3, trước → sau.
9. **Bảng đối chiếu dữ liệu** — chữ, số ↔ trường; dòng Cần chốt.

Bàn giao của phiếu ghi phiên bản canvas, các bảng đã đổi, số đo trước → sau, phím mới và các dòng Cần chốt.

## 9. Chỉnh hợp

Claude 1 chịu trách nhiệm để các bảng nói cùng một ngôn ngữ: một việc một tên, một thành phần một hình, một phím một lệnh. Mỗi phiếu tự rà phần mình chạm; sau mỗi lô có lượt rà chéo [P-T21](../phieu/P-T21-thiet-ke-chinh-hop-sau-moi-lo.md). Thấy lệch với quyết định đã chốt ở A1.2 thì ghi vào A1.2 thành hàng mới, không tự sửa quyết định cũ.

## 10. Nhóm không có phiếu

N7, N12 đã xong 16/12. N13 «Để sau» (tiện ích AI, bản đồ, hướng dẫn lần đầu, trạng thái khó còn lại) chưa có phiếu; các màn khác giữ lối vào hiện tại cho các việc này hoặc ẩn nút, không vẽ nút cụt mới.
