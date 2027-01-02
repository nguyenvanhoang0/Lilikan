# Đối chiếu giao diện · Cài đặt soạn thảo (mẫu) · 30/12/2026 05:10 (UTC+07:00)

- **Main** 351741b2ffce68b1de2c06263abf02565c9cebbe
- **Chuẩn dùng** theo bản sao: A22 mục 2 (nhóm Soạn thảo), mục 3 (khối Bộ danh sách), mục 4 đến 7; A1.1, A1.2 #103, #119; P10b cho nguyên tắc chung. Canvas gốc đang ở `1798562687-fc68`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, hai màn mẫu cùng thư mục mã: `#/p/settings-writing` và `#/p/story-settings`.
  - 1440 × 900 và 1100 × 900; thêm 820 × 900 cho Cài đặt của Truyện. Ảnh ở Sáng, Tối; đo màu ở Sáng, Giấy ấm, Ngà, Đồng cỏ, Tối; giả lập Tương phản cao.
  - Tình huống: bình thường, lần đầu (danh sách trống), kho chỉ đọc, kho khóa, 200 thẻ, không khớp lọc.
  - Hộp: Thêm mục, trùng tên, Sửa mục, Xem trước (đổi màu, ẩn), Áp bộ của Thư viện (chọn và xem trước), Chuyển thành bản riêng. Tab hết một vòng, mũi tên ở ô màu, Enter, Esc, chỗ con trỏ về khi đóng hộp và khi Hoàn tác.
- **Chưa xem** Windows/WebView2; hộp Sửa mục khi gộp hai mục đang dùng (chỉ đọc ca thử); gõ Telex thật. Màn mẫu không dựng riêng «đang tải» và «lỗi»: hai tình huống đó hiện y như bình thường, phiếu nối lệnh phải làm. App thật chưa có nhóm Soạn thảo (P-E57).
- **Tóm tắt** Lệch đáng sửa nhất: màu thẻ hiện không đúng tên màu, chọn «Tím» ra màu cam nhạt. 🔴 0 · 🟠 4 · 🟡 4.

## Sai lệch

«A22», «A1.1», «A1.2» là bản chữ ở `docs/thiet-ke/van-ban/`; «A22 HTML» là `docs/thiet-ke/bang/A22-Cong-cu-va-Cai-dat.dc.html`. Tệp app nằm ở `app/src/lib/features/settings-writing/` nếu không ghi khác. Mọi mục đều thấy ở hai lần mở màn.

### HD-122 · 🟠 · Màu thẻ không đúng tên màu

- **Thiết kế** A22 HTML dòng 602: sáu màu có mã riêng, một bộ cho mọi chủ đề.
- **App** `colors.ts:4–11` mượn token của thứ khác: Xanh lam lấy màu nền thanh điều hướng, Tím lấy màu chấm logo.

| Màu | Thiết kế | App, Sáng | App, Ngà | App, Tối |
|---|---|---|---|---|
| Tím | `#7B5AA6` | `rgb(224, 174, 138)`, cam nhạt | như Sáng | như Sáng |
| Xanh lam | `#2F6DB5` | `rgb(35, 61, 50)`, xanh lá rất đậm | `rgb(239, 234, 218)`, kem | `rgb(18, 35, 28)`, gần đen |
| Vàng đất | `#B7791F` | `rgb(226, 190, 94)`, vàng tươi | như Sáng | `rgb(184, 145, 58)` |

- **Hại** Chọn «Tím» thì thẻ ra cam. Ở Sáng, chấm Xanh lam và Xanh lá chỉ khác nhau 1,61 : 1, nhìn như một màu. Ở Tối, chấm Xanh lam so với nền là 1,01 : 1, chỉ còn cái viền; Giấy ấm, Ngà, Đồng cỏ là 1,11 đến 1,13 : 1.
- **Cách thấy lại** «Thêm mục», nhìn hàng Màu, rồi đổi chủ đề.
- **Đề xuất** Thêm năm token màu thẻ, ghi mã cho từng chủ đề, tên theo thiết kế. Nên làm trước khi phiếu nào lưu mã màu vào kho hoặc hiện màu thẻ ở Wiki.
- **Phiếu đã dựng** P-B78. Nợ hình của phiếu đã nêu Xanh lam và Tím, ghi «chưa duyệt»; nay đã xem, **lệch**, và thêm Vàng đất. Chưa thấy phiếu nào nhận token màu thẻ.

### HD-123 · 🟠 · Bộ danh sách, Cài đặt của Truyện, bộ định dạng vai trò: chưa phiếu nào nhận phần nối

- **Thiết kế** A22 dòng 289, 323, A1.2 #119: Cài đặt của Truyện là hộp lớn mở từ ⋯ của Truyện, có khối Bộ danh sách và khối Vai trò. A22 dòng 97: khối Quy ước biên tập ở nhóm Soạn thảo.
- **App** `register.sample.ts` đăng ký cả hai màn chỉ trong bộ mẫu. Cài đặt của Truyện vẫn là một trang riêng, có tiêu đề 34 px.
- **Phiếu**
  - P-E57 chỉ nối phông, cỡ chữ, độ dài Chương, và ghi ba khối còn lại «chưa có lõi hoặc thuộc phiếu khác». Trong ba khối đó chỉ Bộ công cụ có phiếu (P-E04).
  - Kế hoạch (tài liệu 15, dòng 137) chỉ ghi «bộ danh sách của Thư viện cần thêm cột ở lõi».
  - `docs/thiet-ke/README.md` dòng 45 ghi P-B78 «cần phiếu sửa hình» theo #119, chưa có phiếu đó. Menu ⋯ ở P-E82 không kể Cài đặt của Truyện.
  - Khóa `ed.highlight_roles` đã có trong danh mục mã nhưng chưa phiếu nào dùng.
- **Hại** Trong app, tác giả không đổi tên, đổi màu, ẩn được thẻ, nhãn loại, loại cảnh theo một bộ chung, và không có gì nhắc việc này còn thiếu.
- **Đề xuất** TL chọn: vào bản đầu thì viết phiếu lõi (cột màu của nhãn loại, cờ ẩn của loại cảnh, chỗ ghi Truyện đang Tham chiếu), rồi phiếu nối đổi Cài đặt của Truyện thành hộp. Không vào bản đầu thì ghi rõ ở Kế hoạch.
- **Phiếu đã dựng** P-B78, Bàn giao mục «Còn mở».

### HD-124 · 🟠 · Kho chỉ đọc: công tắc trông vẫn bấm được

- **Thiết kế** A22 dòng 312: «công tắc, mức và nút sửa mờ đi». A22 HTML dòng 65: công tắc khóa mờ 50 %.
- **App** `app/src/lib/ui/basic/Switch.svelte:98` chỉ đổi màu nhãn, mà ở đây nhãn ẩn. Đo ở `?state=read_only`: công tắc đã khóa, nhưng khung, nền và nút tròn đúng từng màu như lúc bình thường, độ mờ 1. Các nút bên cạnh thì mờ.
- **Hại** Bấm «Tô vai trò» không có gì xảy ra, không có dấu nào cho biết là đang khóa.
- **Đề xuất** Sửa ở `Switch` để mọi màn cùng hết. P-F35 hàng 4 yêu cầu công tắc nhật ký «mờ kèm lý do», nên phiếu đó cần sửa này trước.
- **Phiếu đã dựng** P-B02 (thành phần chung), P-B78. Chưa thấy phiếu nào kể `Switch`.

### HD-125 · 🟠 · Tương phản cao của Windows: công tắc bật và tắt giống hệt nhau, sáu ô màu không phân biệt được

- **Thiết kế** Bảng không vẽ chế độ này. Mã đã có quy tắc cho nó ở thanh tiêu đề, thanh điều hướng, vùng viết. A1.1 dòng 8 đòi thấy được điều khiển ở mọi chủ đề.
- **App** Giả lập `forced-colors: active`:
  - Công tắc mất nút tròn. Ảnh lúc bật và lúc tắt giống nhau từng điểm ảnh. Thấy cả ở app thật: Cài đặt › Dữ liệu, «Đưa nhật ký vào bản sao lưu kho».
  - Năm ô màu thành trắng, ô Tím thành đen. Vòng quanh màu đang chọn mất, vì vẽ bằng bóng (`ItemDialog.svelte`, `.swatches label:has(:checked)`).
- **Đề xuất** `Switch`: nút tròn dùng màu hệ thống `ButtonText`, khi bật dùng `Highlight`. Ô màu: `forced-color-adjust: none` và vòng chọn bằng `outline`. Miền hỗ trợ chưa nhắc chế độ này; nếu TL không nhận thì nên ghi vào miền.
- **Phiếu đã dựng** P-B02, P-B78.

### HD-126 · 🟡 · Viền ô «Tìm trong danh sách» và ô «Tên» gần như không thấy

- **Thiết kế** A22 HTML dòng 124, 125, 211: viền 1,5 px `--ctl`, chữ gợi ý màu `--muted`. A1.1 dòng 8: viền điều khiển từ 3 : 1, chữ từ 4,5 : 1.
- **App** Cả hai dùng màu đường kẻ: `ListSet.svelte:226`, `app/src/lib/ui/basic/TextField.svelte:89`. Viền ô tìm so với nền: 1,35 (Sáng, Giấy ấm), 1,28 (Ngà), 1,32 (Đồng cỏ), 1,60 (Tối). Chữ gợi ý không đặt màu nên là xám của trình duyệt, ở Tối chỉ 3,02 : 1.
- **Đề xuất** Dùng `--color-control-line`, chữ gợi ý `--color-text-muted`, như ô tìm của `settings-general/SearchBox.svelte`. `TextField` là thành phần chung, sửa một chỗ là đủ.
- **Phiếu đã dựng** P-B78. P-F03 chỉ sửa ô Tìm ở Soạn thảo, P-F33 hàng 4 chỉ sửa nút đoạn.

### HD-127 · 🟡 · Dải trùng tên và dải kho chỉ đọc nền hồng, thiết kế nền hổ phách

- **Thiết kế** A22 HTML dòng 200 và `--warnBg`: `#FBF1DC` ở Sáng, `#3A3020` ở Tối.
- **App** `ItemDialog.svelte:321–323` và `app/src/lib/shell/ViewStateNotice.svelte:47–66` pha từ `--color-warm`; ở Sáng ra khoảng `rgb(246, 238, 234)`, trông gần dải lỗi. Lúc dựng chưa có token; nay P-E14 đã thêm `--color-warning`, `--color-warning-bg` đúng mã thiết kế, nhưng 14 tệp trong `app/src` vẫn pha kiểu cũ.
- **Đề xuất** Đổi `ViewStateNotice` trước vì nhiều màn dùng, rồi các tệp còn lại: tìm `color-warm) 1` trong `app/src`.
- **Phiếu đã dựng** P-B62, P-B77, P-B78. P-E14 chỉ sửa ba tệp của Sự cố và Chưa mở kho.

### HD-128 · 🟡 · Mục đã ẩn mờ tới mức khó đọc · nên sửa thiết kế

- **Thiết kế** A22 HTML dòng 315: tên và dòng phụ mờ 50 %. A1.1 dòng 8: chữ từ 4,5 : 1.
- **App** `ListSet.svelte`, `.hidden`, làm đúng 50 %. Đo được: tên 2,92 : 1, dòng phụ 2,10 : 1 ở Sáng; 4,47 và 2,99 ở Tối.
- **Hại** Đây là chỗ duy nhất để tìm một mục đã ẩn và bấm «Hiện lại», nên tên vẫn phải đọc được.
- **Đề xuất** Sửa A22 trước: giữ chữ màu `--muted`, bỏ độ mờ; chữ «Đã ẩn» ở dòng phụ đã đủ phân biệt.
- **Phiếu đã dựng** P-B78.

### HD-129 · 🟡 · Tiêu đề và cỡ chữ lệch với bảng và với các nhóm Cài đặt đang chạy

| Chỗ | A22 HTML | App |
|---|---|---|
| Tiêu đề «Soạn thảo» | 30 px, phông có chân (dòng 304) | 34 px, phông có chân |
| Tên dòng thiết lập | đậm 600 (dòng 142) | 500 |
| Câu dẫn dưới «Mặc định cho Truyện mới» | `--ink2` `#3A4A42` (dòng 136) | `--color-text-muted` `#58655E` |
| Ô «Tìm trong danh sách» | cao 38 px (dòng 124) | 32 px |

- **Ghi chú** App thật đang để tiêu đề nhóm 40 px phông giao diện (chốt ở P-E16). Đưa màn mẫu vào nguyên như nay thì nhóm Soạn thảo khác hẳn ba nhóm kia.
- **Đề xuất** P-E57 ghi một câu: tiêu đề nhóm Soạn thảo theo các nhóm đang có. Ba dòng còn lại làm cùng khi nối Bộ danh sách.
- **Phiếu đã dựng** P-B78; P-E57 chưa nói về tiêu đề.

## Đã khớp

- **Bố cục:** ba khối đúng thứ tự; Bộ danh sách của Thư viện rồi Bộ công cụ; ba danh sách, ô tìm 260 px, «Thêm mục»; hàng 48 px, chấm 12 px, dòng phụ «màu · số chỗ dùng · Đã ẩn».
- **Trùng tên (A1.2 #103):** «ben song» trùng «Bến sông»; đúng câu, đủ ba nút và Hủy; Áp dụng mờ; «Đổi tên» xóa ô tên và giữ con trỏ ở đó; «Giữ cả hai» ra «Bến sông (2)».
- **Xem trước:** nêu số Truyện tham chiếu và số hồ sơ, có Quay lại, Hủy, Áp thay đổi; thông báo có Hoàn tác, bấm là về như cũ.
- **Cài đặt của Truyện:** nhãn cách nhận, câu mô tả, hai hộp «Chọn cách nhận bộ của Thư viện» và «Chuyển thành bản riêng?» đúng chữ A22; thành bản riêng rồi thì nút chuyển ẩn đi.
- **Tình huống:** câu danh sách trống, không khớp, kho chỉ đọc, kho khóa đúng; lệnh ghi trong danh sách mờ, vẫn đổi danh sách và tìm được.
- **Bàn phím:** Tab theo đúng thứ tự nhìn; mũi tên đổi màu; Esc đóng hộp, con trỏ về đúng nút; Hoàn tác bằng phím xong con trỏ về nút của hàng đó.
- **Cửa sổ hẹp:** 1.100 và 820 px không tràn ngang, điều khiển tự xuống dòng; 200 thẻ cuộn trong khối cao 432 px.
- **Nợ hình P-B78:** đã xem cả hai màn và các hộp trên Chromium; khớp trừ các mục trên. Còn WebView2.
- **Đã chốt khác thiết kế, không ghi:** các dòng ở bảng «Chỗ lệch bản sao» của P-B78 (câu dẫn mới, Bộ công cụ một dòng, ẩn và gộp qua xem trước, hộp 480 px, dòng đường dẫn dưới tiêu đề, công tắc không có chữ «Tắt»).
- **Đã có phiếu, không ghi:** nối phông, cỡ chữ (P-E57); viền và vòng focus của nút đoạn (HD-105, P-F33); Bộ công cụ mặc định (P-E04).

## Mục cũ của màn này

Không có, đây là lần soát đầu.
