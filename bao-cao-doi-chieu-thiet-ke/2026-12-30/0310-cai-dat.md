# Đối chiếu giao diện · Cài đặt chung · 30/12/2026 03:10 (UTC+07:00)

- **Main** d554516fa886ff77a3b90cb8fc2efbe1d8b3a340
- **Chuẩn dùng** theo bản sao: A22 mục 2, 6, 7, phần Cài đặt của A0, A1.1 mục 4, A1.2; P10b cho nguyên tắc chung. Canvas gốc đang ở `1798562687-fc68`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, bộ dữ liệu mẫu:
  - 1440 × 900 và 1100 × 900; thêm 1366 × 768, 1100 × 600, 820 × 800. Đủ sáu chủ đề khi đo màu; ảnh ở Sáng, Tối, Ngà.
  - Ba nhóm Giao diện, Phím tắt, Trợ giúp; kho chỉ đọc; đọc thiết lập lỗi; lưu thiết lập lỗi.
  - Menu Chủ đề, nút «?», ô tìm với 22 câu, ba hộp ở Trợ giúp. Tab hết một vòng, mũi tên, Enter, Esc, chỗ con trỏ về khi đóng hộp.
- **Chưa xem** Windows/WebView2; Tương phản cao; bên trong nhóm Dữ liệu (mục soát riêng `cai-dat-du-lieu`); nhóm Soạn thảo (app thật chưa có, P-E57); hộp Gán phím (app thật không có). Màn này không có tình huống «rỗng» hay «đang tải» riêng.
- **Tóm tắt** Lệch đáng sửa nhất: ô «Tìm trong Cài đặt» không tìm ra sao lưu, phục hồi, xuất hay phím nào, và báo «Không có thiết lập khớp». 🔴 0 · 🟠 7 · 🟡 3.

## Sai lệch

«A22», «A0», «P10b», «A1.1» là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là tệp cùng tên ở `docs/thiet-ke/bang/`. Tệp app nằm ở `app/src/lib/features/settings-general/` nếu không ghi khác. Mọi mục đều thấy ở hai lần mở màn.

### HD-102 · 🟠 · Tìm trong Cài đặt không ra sao lưu, phục hồi, xuất, hay phím tắt nào

- **Thiết kế** P10b dòng 15: tìm trong tên và mô tả của mọi nhóm, kể cả phím tắt. A22 HTML, danh sách `IDX`, có «Sao lưu ngay», «Phục hồi toàn Thư viện», «Nhập gói, nhập tệp», «Chuyển kho», «Xuất Markdown».
- **App** `settings.ts:63, 70–82` chỉ so tên dòng và tên nhóm; cả nhóm Dữ liệu là một mục tên «Dữ liệu». Đều ra «Không có thiết lập khớp. Thử từ khác.»:
  - Việc có thật ở nhóm Dữ liệu: «sao lưu», «phục hồi», «xuất markdown», «nhập», «kho».
  - Phím đang hiện ở nhóm Phím tắt: «ctrl+b», «in đậm», «bảng lệnh».
  - Lựa chọn và mục của dòng đang hiện: «màu», «tối», «ngà», «quyền sửa», «số tiếng».
- **Hại** Câu báo nghe như app không có sao lưu.
- **Đề xuất** Thêm mục cho từng việc ở nhóm Dữ liệu, từng lệnh ở Phím tắt; so cả mô tả và tên lựa chọn.
- **Phiếu đã dựng** P-B77, P-E03. P-E57 chỉ thêm ba dòng của Soạn thảo vào ô tìm. Chưa thấy phiếu nào nhận phần này.

### HD-103 · 🟠 · Ctrl+, rồi gõ thì không vào ô tìm; Enter không chọn kết quả

- **Thiết kế** A22 dòng 362: «Ctrl+, › gõ › chọn kết quả», ba thao tác. Dòng 395: «Enter chọn; focus vào điều khiển».
- **App** Mở bằng Ctrl+, thì con trỏ ở vùng trang, gõ «thanh» ngay thì ô tìm vẫn trống. Trong ô tìm, Enter và ↓ không làm gì. Từ ô tìm tới kết quả đầu phải Tab sáu lần, qua bốn nhóm và nút «Trở lại».
- **Đề xuất** Mở trang thì đưa con trỏ vào ô tìm. Enter mở kết quả đầu, ↓ xuống danh sách. Khi đang ghép chữ thì Enter thuộc bộ gõ.
- **Phiếu đã dựng** P-B77, P-E03. P-F32 làm đúng việc này cho trang Tìm kiếm, không cho Cài đặt.

### HD-104 · 🟠 · Danh sách Phím tắt thiếu mười phím app đang nhận

- **Thiết kế** A22 dòng 133: «Đủ phím đã dùng, kể cả phím của cột công cụ». P-E03, Hợp đồng: liệt kê lệnh app đang nhận thật, phiếu thêm phím thì thêm dòng.
- **App** `ShortcutsGroup.svelte:35` ghi cứng 10 lệnh, nhưng Trợ giúp nói «Danh sách đủ phím đang dùng».
  - Đã nhấn thật trong Soạn thảo và thấy chạy: Ctrl+T, Ctrl+W, Ctrl+Tab (và Ctrl+Shift+Tab), Ctrl+1…9 (thử 1 và 2), Ctrl+\, Ctrl+Shift+L, F6, Shift+F6.
  - Chỉ thấy trong mã, chưa nhấn thử: Ctrl+Shift+M, Ctrl+Shift+E (`studio-tabs/StudioTabs.svelte:426–431`).
- **Đề xuất** Thêm mười mã đã có sẵn trong `shortcuts.ts` và `vi.json`. Nên có ca thử so danh sách với phím app nhận, để phiếu sau không quên.
- **Phiếu đã dựng** P-B77, P-E03. Chưa thấy phiếu nào nhận.

### HD-105 · 🟠 · Nút đoạn: đi bằng bàn phím không thấy đang đứng ở đâu; viền gần như không thấy

- **Thiết kế** A1.1 dòng 8: viền điều khiển và vòng focus từ 3 : 1 ở mọi chủ đề. A1.1 mục 4 và A22 HTML dòng 52–56: khung viền `--ctl`, các ô ngăn bằng vạch.
- **App** `AppearanceGroup.svelte:64` dùng `SegmentedControl` kiểu mặc định, ở «Thanh cuộn» và «Số mục mỗi trang»:
  - Vòng focus cùng màu và nằm trong ô đang chọn. Sáng: vòng `rgb(50, 95, 75)` trên nền `rgb(50, 95, 75)`, tức 1 : 1; Tối và Ngà cũng vậy. So ảnh có và không có focus chỉ khác 97 điểm ảnh ở bốn góc.
  - Viền khung so với nền: 1,35 (Sáng, Giấy ấm), 1,28 (Ngà), 1,32 (Đồng cỏ), 1,60 (Tối). Không có vạch ngăn.
- **Cách thấy lại** Tab tới «Thanh cuộn», nhìn ô «Gọn».
- **Đề xuất** Dùng `variant="joined"` có sẵn từ P-E13: viền 3,42 : 1 trở lên, có vạch ngăn, vòng focus nằm ngoài ô. Trong app chỉ trang Tìm kiếm dùng kiểu này; 27 tệp khác dùng kiểu mặc định, nên TL cân nhắc đổi luôn mặc định.
- **Phiếu đã dựng** P-B77, P-E03. P-F22 chỉ sửa vòng focus trên thanh điều hướng.

### HD-106 · 🟠 · «Giấy phép phần mềm › Xem danh sách» chỉ hiện giấy phép của phông

- **Thiết kế** A22 dòng 180: «Thư viện mã nguồn mở dùng trong Lilikan», tách với dòng giấy phép phông.
- **App** `HelpGroup.svelte` đọc `app/public/THIRD-PARTY-NOTICES.txt`; tệp chỉ có giấy phép Source Serif 4. Hai hộp hiện chữ giống hệt nhau (4.509 ký tự), không nhắc Tauri, Svelte, Tiptap hay SQLite.
- **Đề xuất** Viết phiếu sinh danh sách thật từ `Cargo.lock` và `pnpm-lock.yaml`, xong trước bản phát cho người ngoài. Trong lúc chờ thì ẩn dòng này.
- **Phiếu đã dựng** P-E03 để ở «Không làm». P-B77 ghi danh sách thật «do phiếu riêng sinh trước khi màn vào app thật», nhưng chưa thấy phiếu đó.

### HD-107 · 🟠 · Đổi rồi thì không biết mặc định là gì, không có chỗ đặt lại

- **Thiết kế** A1.1 dòng 124, P10b dòng 10–11, A0 HTML dòng 2238, 2243, 2259: dòng khác mặc định có vạch màu nhấn và nút ↺ ghi giá trị mặc định; nhóm có số đã đổi và nút «Đặt lại N mục». A0 dòng 3245: đổi xong báo «Đã lưu trên máy».
- **App** Đổi Chủ đề sang Ngà: dòng chỉ còn nút «?» và ô chọn, không dấu, không nút, cột trái không có số, không thông báo. Rõ nhất ở «Mục trên thanh trạng thái», có mười ô: bấm nhầm vài ô thì không có đường về.
- **Ghi chú** A22 vẽ dòng rút gọn, không có ↺; A0 và A1.1 có. Nếu TL chọn theo A22 thì **nên sửa thiết kế** A0, A1.1 cho khớp.
- **Đề xuất** Ít nhất: ↺ ở từng dòng, tên gọi «Đặt lại Chủ đề», chú giải «Mặc định: Theo hệ thống».
- **Phiếu đã dựng** P-B77, P-E03; không ghi ở «Chỗ lệch». Chưa thấy phiếu nào nhận.

### HD-108 · 🟠 · Esc không quay lại nơi mở Cài đặt

- **Thiết kế** P10b dòng 16: «Esc ở trang Cài đặt cũng quay lại». A0 và A22 không nhắc.
- **App** Mở bằng Ctrl+, từ Soạn thảo hay Thư viện, nhấn Esc ở vùng trang hoặc ở nút nhóm: vẫn ở Cài đặt. Từ Soạn thảo, nút «Trở lại chỗ đang viết» thì đúng: về bài, con trỏ ở vùng viết.
- **Đề xuất** Esc quay lại khi không có hộp, menu hay chú giải đang mở và ô tìm trống; ô tìm có chữ thì Esc xóa chữ như nay.
- **Phiếu đã dựng** P-B77 chỉ nói Esc không rời trang khi nhúng trong tab. Chưa thấy phiếu nào nhận.

### HD-109 · 🟡 · Cửa sổ thấp: cột nhóm cuộn mất theo trang

- **Thiết kế** A22 HTML dòng 120, 135: cột nhóm đứng yên, chỉ phần nội dung cuộn.
- **App** `SettingsGeneral.svelte`: cả hai nằm chung một vùng cuộn. Phím tắt ở 1366 × 768: «Trở lại» ở y 798, dưới mép cửa sổ. Ở 1100 × 600, cuộn hết trang thì tiêu đề «Cài đặt» ở y −182. Nhóm Dữ liệu thì cột đứng yên, nên hai nhóm khác nhau.
- **Ghi chú** P-E18 đã biết trang này cuộn cả. Thêm mười phím của HD-104 thì danh sách dài hơn 900 px, lỗi thành thường gặp.
- **Đề xuất** Cho phần nội dung cuộn riêng như nhóm Dữ liệu.
- **Phiếu đã dựng** P-B77, P-E03.

### HD-110 · 🟡 · Chữ 16 px, đen tuyền; hai chỗ lệch lề

| Chỗ | Thiết kế (A22 HTML) | App |
|---|---|---|
| Tên nhóm ở cột trái | 13,5 px (dòng 132) | 16 px |
| Tên thiết lập | 14 px (dòng 142) | 16 px |
| Câu dưới tiêu đề | 14 px (dòng 136) | 16 px |
| Chữ trong ô tìm | 13,5 px (dòng 124) | 16 px |
| Dòng phím | 13,5 px (dòng 322) | 16 px |
| Màu chữ | `--ink` | `rgb(0, 0, 0)`; ở Tối `rgb(255, 255, 255)`, thay cho `--color-text` |
| Lề phải nội dung | 40 px (dòng 135) | 16 px |
| Phím ở nhóm Phím tắt | cột cuối dành cho nút Gán | nút Gán đã ẩn mà cột còn, phím cách mép dòng 124 px |

- **Đề xuất** Khi P-E57 đặt `--font-ui` ở gốc thì đặt luôn cỡ `--font-size-body` và màu `--color-text`. P-E57 nay chỉ ghi phông, nên phông có chân không tính là mục mới.
- **Phiếu đã dựng** P-B77, P-E03, P-E16.

### HD-111 · 🟡 · Năm thiết lập của V1 chưa phiếu nào nhận

- **Thiết kế** P10b mục 2 và A0 HTML dòng 4578–4584, 4628: Ngôn ngữ giao diện, Định dạng ngày và số, Múi giờ hiển thị, Chuyển động, Kiểu xem Thư viện.
- **App** Không có dòng nào. `ui.lang` và `lib.view` đã có khóa trong danh mục; ba mục còn lại chưa thấy khóa. P-E03 để ngôn ngữ và kiểu xem ngoài miền, P-E73 để kiểu xem danh sách ở «Không làm».
- **Đề xuất** TL chốt mục nào còn thuộc V1. App mới có tiếng Việt nên Ngôn ngữ có thể bỏ khỏi A0, tức **nên sửa thiết kế**; Chuyển động thì app đã theo Windows ở một số chỗ.
- **Phiếu đã dựng** Chưa có. Vị trí và cỡ thanh điều hướng, thanh trạng thái đã ở HD-76, HD-81.

## Đã khớp

- **Khung:** cột nhóm 272 px, tiêu đề «Cài đặt» 30 px phông Source Serif; nút nhóm cao 50 px, biểu tượng 20 px, vạch màu nhấn ở nhóm đang mở.
- **Dòng thiết lập:** tên, «?», một dòng mô tả, điều khiển bên phải; tiêu đề khối 12 px chữ hoa. Không cuộn ngang ở 1100 và 820 px.
- **Chủ đề:** menu sáu lựa chọn, có ✓, đổi là thấy ngay; Esc đóng menu, con trỏ về nút.
- **Trợ giúp:** ba hộp mở và đóng bằng bàn phím, Esc trả con trỏ về đúng nút; «Xem Phím tắt» đưa con trỏ vào ô lọc.
- **Kho chỉ đọc:** có dải báo và câu về Trợ giúp, điều khiển mờ, Trợ giúp vẫn đọc được.
- **Lỗi:** lưu lỗi thì về giá trị cũ và có câu báo; đọc lỗi cũng có câu báo.
- **Nợ hình:** P-E03 đã xem cột nhóm, ba dòng Giao diện, Phím tắt, hộp giấy phép trên Chromium: bố cục khớp, trừ các mục trên. P-B77 đã xem nhóm Giao diện, Phím tắt, Trợ giúp, kết quả tìm; hộp Gán phím và kho khóa chưa xem. Còn WebView2 và Tương phản cao.
- **Đã chốt khác thiết kế, không ghi:** tiêu đề nhóm 40 px phông giao diện (P-E16); không chia bốn tab con, không có Thư viện chức năng (P-B77); Phím tắt chỉ để xem, chữ ở nút «Trở lại» (P-E03).
- **Đã có phiếu, không ghi:** nhóm Soạn thảo và phông có chân (P-E57); phiên bản ở Trợ giúp (P-E67); Khoảng cách giữa các khung (P-F10); mở thành tab (P-F19); Ctrl+Shift+F (P-F32); chú giải của nút Cài đặt (P-F22).

## Mục cũ của màn này

Không có. Đây là lần soát đầu. HD-76 và HD-81 chạm trang này nhưng thuộc màn khác, vẫn chờ chủ dự án.
