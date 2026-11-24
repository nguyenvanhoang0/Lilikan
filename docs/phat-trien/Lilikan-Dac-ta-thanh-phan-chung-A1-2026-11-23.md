# Đặc tả thành phần chung Lilikan (A1.1, A1.2)

- **Tạo lúc** 2026-11-23 08:43 (UTC+07:00)
- **Ảnh hưởng đến** [16 · Bản đồ trang và điều hướng](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md) §3 P01/P10 và §2 Quy tắc mở và quay lại về navbar, thanh trạng thái, chế độ xem Thư viện và phím tắt. [09 · Đặc tả 8 mô-đun](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) §01 Thư viện về Mở gần nhất, bộ lọc nguồn Wiki và Timeline dùng chung ở Độc lập (Phần 2 §2.1). [Tổng hợp quyết định đã chốt](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md): mục X ghi các quyết định UI đã đồng bộ, Phần 2 §2.1 giữ chi tiết thiết kế. [Rà soát tài liệu lỗi thời và còn thiếu](Lilikan-Ra-soat-tai-lieu-loi-thoi-va-thieu-2026-11-22.md) § 1 Lỗi thời hoặc mâu thuẫn và § 2 Thiết kế đã quyết, tài liệu chưa có: các quyết định trước đây “chỉ có trong A1” nay có bản chữ ở đây.
- **Bản sửa của** Không có. Chép từ bảng A1 trên canvas *Lilikan · Thiết kế UI/UX*, nay tách thành A1.1 và A1.2.

Tài liệu gom toàn bộ đặc tả của hai bảng A1.1 và A1.2, kèm ví dụ lấy từ bản chạy thử. Bảng trên canvas vẫn là bản vẽ chuẩn; khi bảng đổi, cập nhật tài liệu này theo. **Cập nhật đối chiếu** 2026-11-23 22:07 (UTC+07:00). Các quyết định đã phản ánh trong 09/16/19 có thể tra ở [mục lục hiện hành](../hien-hanh/README.md). Phạm vi giao theo 13–15 và việc còn mở theo [danh sách 23/11](Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md).

| Phần | Bảng | Nội dung |
|---|---|---|
| [Phần 1](#phần-1--a11-nền-tảng-chung) | A1.1 · Nền tảng chung | Token màu 5 chủ đề, navbar, thanh trạng thái, 6 loại điều khiển trong Cài đặt, quy tắc trạng thái chọn, khối và thẻ thu gọn được |
| [Phần 2](#phần-2--a12-quyết-định-và-lộ-trình-ghép) | A1.2 · Quyết định và lộ trình ghép | Các chỗ từng nói khác nhau và cách chốt, hai cách trình bày Thư viện, thiết lập đã chuyển vào Cài đặt, thứ tự ghép vào A0 |

Quy ước: `--tên` là token màu; `aria-checked`, `aria-current`, `aria-disabled` là thuộc tính trạng thái mà mọi điều khiển dùng để vẽ trạng thái. “Ví dụ” là giá trị lấy từ bản chạy thử trên canvas.

## Phần 1 · A1.1 Nền tảng chung

Một khung, một bộ token, một bộ điều khiển. Bảng A0 là khung chuẩn chạy được; các mục khác ghép dần vào khung này và chỉ dùng token, lớp CSS ở đây.

### 1.1 · Token màu theo chủ đề

Theo hệ thống lấy Sáng hoặc Tối theo Windows. Màu ở mọi màn phải đi qua token; cặp chữ / nền đã kiểm ≥ 4,5:1, viền điều khiển và vòng focus ≥ 3:1 ở cả 5 chủ đề.

| Token | Sáng | Giấy ấm | Ngà | Đồng cỏ | Tối |
|---|---|---|---|---|---|
| **--bg** · Nền app | #F3F5F2 | #F4EFE3 | #FAF8F0 | #EEF2E8 | #19231F |
| **--bg2** · Nền phụ · thanh trạng thái, cột Cài đặt | #E9EEE9 | #EFE9DB | #F2F4EC | #E4EEE3 | #141C18 |
| **--surface** · Bề mặt điều khiển, thẻ | #FFFFFF | #FFFAEE | #FFFCF4 | #FCFAF4 | #232F28 |
| **--paper** · Giấy viết | #FFFFFF | #FFFAEE | #FFFCF4 | #FCFAF4 | #232F28 |
| **--ink** · Chữ chính | #20302A | #2C332A | #26382C | #24312B | #E7EFE8 |
| **--muted** · Chữ phụ ≥ 4,5:1 | #58655E | #5C6558 | #5F6F62 | #56655C | #A9B8AD |
| **--ctl** · Viền điều khiển ≥ 3:1 | #77857D | #7A8274 | #7A887D | #76857B | #8C9C92 |
| **--accent** · Nhấn, đang chọn | #325F4B | #3C624F | #3E6B56 | #3E6B56 | #ABD2B8 |
| **--sel** · Nền đang chọn | #E3EAE4 | #E6E2D0 | #E9EEE5 | #DAE8DD | #2D4034 |
| **--btn** · Nút chính | #233D32 | #233D32 | #233D32 | #24312B | #ABD2B8 |
| **--rail** · Navbar | #233D32 | #233D32 | #233D32 | #F7F5EE | #12231C |
| **--railOn** · Navbar · đang ở | rgba(210,231,201,.22) | rgba(210,231,201,.22) | rgba(210,231,201,.2) | #3E6B56 | rgba(171,210,184,.2) |
| **--warn** · Cảnh báo | #8F5409 | #8F5409 | #8F5409 | #8F5409 | #E8C27A |
| **--err** · Lỗi (viền, biểu tượng) | #A83A2A | #A83A2A | #A83A2A | #A83A2A | #F09A8A |
| **--errText** · Chữ lỗi | #8A2A1D | #8A2A1D | #8A2A1D | #8A2A1D | #F4B3A6 |
| **--onaccent** · Chữ trên nền accent | #FFFFFF | #FFFFFF | #FFFFFF | #FFFFFF | #12231C |
| **--focus** · Vòng focus + quầng halo | #1D5FD0 | #1D5FD0 | #1D5FD0 | #1D5FD0 | #8DB8FF |

### 1.2 · Navbar điều hướng

Cùng cấu trúc ở mọi chủ đề; Đồng cỏ dùng navbar sáng.

Từ trái: Gọn (Sáng) · Vừa (Giấy ấm) · Vừa (Đồng cỏ) · Lớn có nhãn (Tối). Mẫu nào cũng có Thư viện đang ở, Viết bị tắt vì chưa mở tài liệu.

| Thuộc tính | Quy tắc | Ghi chú |
|---|---|---|
| Thứ tự | Logo · Thư viện · Tìm kiếm · Trở lại vùng viết · (khoảng trống) · Cài đặt | Ý tưởng, Wiki, Timeline thêm sau Tìm kiếm khi mô-đun được giao; không thêm mục nào dưới Cài đặt. |
| Vị trí | Trái (mặc định), Phải, Trên, Dưới | Ngang: logo bên trái, Cài đặt sát mép phải. Thanh trạng thái giữ vị trí riêng. |
| Cỡ | Gọn 52 / nút 38 px · Vừa 64 / 44 px · Lớn 84 / 60 px có nhãn | Ngang cao bằng 86 % bề rộng dọc. Vùng bấm tối thiểu 38 px. |
| Trạng thái | Thường · Rê chuột (railHover) · Đang ở (railOn, aria-current="page") · Tắt (45 %, aria-disabled) | Không dùng gạch dưới hay chấm màu riêng; trạng thái đi theo thuộc tính ARIA. |
| Trở lại vùng viết | Nhãn ghi tài liệu đang mở; tắt khi chưa mở gì, bấm thì báo cách mở | Không phải nút “Soạn thảo” mở trang trống. |
| Phím | Ctrl+, mở Cài đặt; F6 đi qua navbar → nội dung → thanh trạng thái | Phím đổi được ở Cài đặt › Phím tắt. |

### 1.3 · Thanh trạng thái

Cao 30 px. Thứ tự cố định: Lưu → ngữ cảnh trang → (khoảng trống) → Sao lưu. Mỗi ô là nút dẫn tới nơi xử lý.

- Ví dụ: `Đã lưu trên máy · 20:34` (ổn) │ `1.284 tiếng` │ `VI v2 · bản chính` │ `Sao lưu hôm nay 11:44`

- Ví dụ: `Đang lưu…` (đang chờ) │ `1.284 tiếng` │ `VI v2 · bản chính` │ `Sao lưu hôm nay 11:44`

- Ví dụ: `Chưa lưu được · Thử lại` (lỗi) │ `1.284 tiếng` │ `Sao lưu lỗi · ổ đích đầy` (lỗi)

- Ví dụ: `Mọi thay đổi đã lưu` (ổn) │ `7 Truyện · 7 bản thảo độc lập` │ `Sao lưu hôm nay 11:44`

| Ô | Hiện khi | Bấm vào |
|---|---|---|
| Lưu (luôn có, đầu thanh) | Vùng viết: Đã lưu · giờ / Đang lưu… / Chưa lưu được · Thử lại. Trang khác: Mọi thay đổi đã lưu | Lỗi: thử lại ngay. Còn lại: giải thích cách lưu |
| Số tiếng | Đang viết và bật trong Cài đặt (mặc định bật). Đơn vị theo Cài đặt › Soạn thảo | Cột công cụ › Kiểm tra |
| Phiên bản | Đang viết, mặc định bật | Cột công cụ › Phiên bản |
| Ngôn ngữ · Thời gian phiên | Đang viết, mặc định tắt | Phiên bản / Hoạt động |
| Ngữ cảnh trang | Thư viện: số Truyện và bản thảo · Tìm kiếm: giờ cập nhật chỉ mục · Cài đặt: số mục khác mặc định | Không bấm được |
| Sao lưu (cuối thanh) | Lần sao lưu gần nhất nếu bật; lỗi sao lưu luôn hiện dù tắt | Cài đặt › Dữ liệu › Kho và sao lưu |

Ba sắc thái không chỉ khác màu mà khác hình: chấm tròn đặc = ổn, vòng rỗng = đang chờ, ô vuông + chữ đậm = lỗi. Thanh ở Trên thì đổi viền xuống dưới; Ẩn thì trạng thái lưu vẫn ở đầu khung viết và lỗi sao lưu báo bằng thông báo.

### 1.4 · Điều khiển trong Cài đặt

Sáu loại điều khiển, không thêm loại mới. Danh sách thả xuống chỉ dùng khi quá 6 lựa chọn.

**Chọn một trong vài · seg.** Một khung viền ctl, các ô ngăn bằng vạch line; ô chọn tô kín accent, chữ onaccent, không đổi độ đậm, không viền riêng. Mục tắt mờ 45 % kèm lý do ở title.

- Ví dụ: `Trái` · `Phải` (đang chọn) · `Trên` · `Dưới` (tắt)

**Bật / tắt · switch.** Luôn có chữ Bật / Tắt bên cạnh, không chỉ dựa vào màu.

- Ví dụ: `Bật` (đang chọn) · `Tắt` · `Ghi` (đang chọn, tắt)

**Số · stepper.** Giá trị kèm đơn vị; chạm biên thì nút tắt.

- Ví dụ: `−` · `18 px` · `+` (tắt)

**Nhiều lựa chọn · checks.** Dùng khi các mục độc lập, ví dụ mục trên thanh trạng thái.

- Ví dụ: `Số tiếng` (đang chọn) · `Ngôn ngữ`

**Nút.** Mỗi vùng tối đa một nút chính. Nút xóa luôn qua hộp xác nhận.

- Ví dụ: `Lưu gói…` · `Mở thư mục` · `Xóa lịch sử…` · `Hủy`

**Nhãn phạm vi và mốc.** “Trên máy này” là mặc định nên không gắn nhãn. Mốc chỉ hiện ở nền V1.

- Ví dụ: `Cả ứng dụng` · `Cho Truyện mới` · `Có từ Bước 7A`

- Ví dụ hàng cài đặt: nhãn `Vị trí thanh điều hướng`, nhãn phạm vi `Cả ứng dụng`, mô tả một câu ("Mô tả một câu: làm gì, áp ở đâu, có ngoại lệ gì."), điều khiển nút đoạn Trái / Phải / Trên (đang chọn) / Dưới; hàng khác mặc định có vạch accent bên trái và nút ↺.

Vạch accent bên trái + nút ↺ chỉ khi khác mặc định; ↺ ghi giá trị mặc định ở title. Nhóm có thay đổi hiện số ở danh sách nhóm và nút “Đặt lại N mục” ở đầu nhóm.

#### Quy tắc trạng thái chọn

Chốt ngày 23/11 sau khi rà mọi bảng A0–A12. Áp cho mọi điều khiển có trạng thái chọn: nút đoạn, chip, tab, mục menu, thẻ lựa chọn.

| Quy tắc | Nội dung | Ví dụ |
|---|---|---|
| Không đổi độ đậm khi chọn | Mục đang chọn giữ nguyên độ đậm chữ. Phân biệt bằng nền, màu chữ, gạch chân (tab) hoặc dấu ✓ (menu). Chữ đậm rộng hơn 1–3 px, làm nút giãn và đẩy các nút bên cạnh. | Nút đoạn `Trạng thái · Quan hệ · Người biết`: bấm `Người biết` chỉ đổi nền sang accent; ba nút đứng yên. Tab `Tất cả 6 · Đang mở 4`: tab chọn có gạch chân accent 2,5 px, chữ không đậm lên. |
| Không viền lồng viền | Nút đoạn chỉ có một khung viền ngoài; ô chọn tô kín sát viền, không đệm, không viền hay vòng sáng riêng. Các ô ngăn bằng vạch `line` 1 px. | `[ Trái │ Phải │ ■Trên■ │ Dưới ]`: ô Trên tô accent tới sát khung, hai ô đầu cuối bo theo góc khung. Kiểu nhạt (A12 · P1) dùng nền `sel` + chữ accent, cũng không viền trong. |
| Màu ô chọn theo chủ đề | Ô chọn tô `accent`, chữ `onaccent`; không dùng trắng cố định. | Chủ đề Tối: accent `#ABD2B8`, chữ `#12231C`; các chủ đề sáng: chữ trắng. |
| Viền ô chọn không làm đổi cỡ | Viền, vòng chọn vẽ bằng `box-shadow` hoặc giữ cùng độ dày ở mọi trạng thái; nút radio dùng `box-sizing: border-box`. | Thẻ lựa chọn (A12 · P4): thường viền `line` 1 px, chọn viền accent 1 px + vòng 1 px bằng box-shadow; kích thước thẻ không đổi. |
| Kiểu không chạm vào chữ thay đổi | Trình hiển thị có thể bọc mỗi đoạn chữ thay đổi được trong một `span` phụ. Quy tắc CSS cho thẻ, chip viết `.khoi > span` (con trực tiếp) hoặc đặt tên lớp riêng, không viết `.khoi span`. Khi chữ nằm cạnh một thẻ con trong cùng phần tử, thẻ con phải có tên lớp. | Đáp án mệnh đề A8: `.md-ans > span` thay cho `.md-ans span`; trước khi sửa, mỗi đáp án hiện viền đôi. Ô kiểm nhóm lọc: `<span class="bx">✓</span>Người tham gia` với `.mdl-ck > .bx`. |

### 1.5 · Khối, thẻ thu gọn được

Mọi khối có tiêu đề và mọi hàng thẻ đều tắt mở được để giải phóng không gian cho chủ thể chính của trang. Thu gọn không mất thông tin quan trọng: dòng còn lại vẫn báo số mục, thay đổi, lỗi.

| Quy tắc | Nội dung |
|---|---|
| Mọi khối có tiêu đề | Có nút ▾ ở đầu khối (bấm cả tiêu đề cũng được). Thu gọn chỉ còn một dòng: tên khối, số mục, dấu hiệu quan trọng (◆ có thay đổi, ! lỗi, số chưa xử lý). Không có khối nào chỉ đóng được bằng cách xóa. |
| Mọi hàng thẻ, chip | Hàng Arc, thẻ Wiki, chú giải màu, bộ lọc nhanh, gợi ý: ẩn được cả hàng; khi ẩn để lại một nút nhỏ “Thẻ · 3 đang lọc” để mở lại. Bộ lọc đang bật vẫn chạy khi hàng bị ẩn. |
| Khung bên | Khung chi tiết, Tại mốc, xem trước, cột lọc: đóng hoặc gập thành dải 36 px có icon; vùng chính giãn ra chiếm chỗ. |
| Đầu trang lớn | Đầu trang Truyện, Wiki, Hồ sơ (bìa, mô tả, số liệu): thu gọn thành một thanh tên + nút chính khi cuộn xuống, hoặc bằng nút; giữ chỗ cho chủ thể chính. |
| Thu gọn tất cả | Trang có từ 4 khối trở lên có “Thu gọn tất cả / Mở tất cả”. Phím: Ctrl+Shift+[ thu gọn khối đang focus, Ctrl+Shift+] mở. |
| Nhớ trạng thái | Nhớ theo máy và theo nơi (trang Truyện khác trang Wiki); mỗi Truyện nhớ riêng. Đặt lại ở Cài đặt › Giao diện. Khối có lỗi mới hoặc dữ liệu cần xử lý tự mở lại một lần. |
| Mặc định theo chủ thể | Khối gần chủ thể chính mở sẵn; khối phụ (giải thích, số liệu tổng, gợi ý, ca kiểm) thu gọn sẵn khi màn thấp hơn 900 px hoặc khi đã mở trang trên 3 lần. |

#### Rà các bảng hiện có

| Bảng | Khối, thẻ | Đề xuất khi thu gọn · chủ thể chính được giữ | Hiện có |
|---|---|---|---|
| A0 · Thư viện Kệ | Các mục Truyện, Bản thảo, Wiki… | Đã có ▾ ở đầu mục. Thêm: nhớ theo máy, Thu gọn tất cả | **Một phần** |
| A0 · Trang Truyện | Đầu trang: bìa, thẻ, số liệu, mô tả | Gập thành thanh tên + Viết tiếp khi cuộn; danh sách Quyển, Chương là chủ thể chính | **Chưa** |
| A0 · Trang Truyện | Các Quyển | Mỗi Quyển gập được (đã có); mặc định chỉ mở Quyển đang viết | **Một phần** |
| A0 · Soạn thảo | Thanh định dạng, cột công cụ, khung phụ | Đã ẩn được (tập trung, đóng cột, đổi bố cục). Thêm: gập cột công cụ còn ray icon | **Một phần** |
| A0 · Tài liệu | Nhóm Quyển, nhóm loại Wiki, khối “Mở thành tab” | Mỗi nhóm gập được; khối Mở thành tab gập thành một nút ⇱ | **Chưa** |
| A0 · cột Wiki | Hàng thẻ, khu Quản lý thẻ, Gợi ý | Hàng thẻ ẩn được (để lại nút Thẻ · n); Gợi ý gập sẵn | **Chưa** |
| A0 · Timeline | Hàng Arc, chú giải màu, ghi chú dưới Chữ T, khung chi tiết | Hàng Arc, chú giải ẩn được; ghi chú gập sẵn; khung chi tiết gập thành dải | **Chưa** |
| A0 · Wiki × Timeline | Thanh công cụ 2 dòng, khung Tại Ch.N, 8 mục Một chủ thể | 8 mục đã gập được. Thêm: thanh công cụ còn một dòng, khung Tại Ch.N gập thành dải | **Một phần** |
| A0 · Chi tiết Wiki | Đầu trang, mốc, ghim, thẻ, các mục hồ sơ | Đầu trang gập khi cuộn; mỗi mục hồ sơ gập được như A9 | **Chưa** |
| A5 | Băng thông báo, khung Tại mốc, nhóm chủ thể ở lớp Trạng thái | Băng thông báo gập còn một dòng; mỗi chủ thể (các thuộc tính) gập được; khung Tại mốc gập thành dải | **Một phần** |
| A7 | Các bước, mục hồ sơ (Thông tin, Sở hữu, Mệnh đề, Xuất hiện) | Mỗi mục hồ sơ gập được; bước đã xong gập còn tóm tắt | **Chưa** |
| A8 | Làn mệnh đề, Lượt, Thêm lượt, Kiểm lỗi, thẻ trường hợp | Làn gập còn mệnh đề đang chọn; Lượt tắt gom thành một dòng; Thêm lượt, Kiểm lỗi gập được; khung lọc đã ẩn được | **Một phần** |
| A9 | Thẻ mục hồ sơ, thanh mốc, gợi ý | Đã có ẩn, sắp xếp, hiện thêm; thanh công cụ dính trên | **Có** |
| A10 | Bước 3 Tinh chỉnh, nhóm gói | Bước 3 đã gập khi tạo Truyện. Thêm: nhóm gói, mô-đun gập được | **Một phần** |
| A11 | Cột lọc, khung xem trước trong cửa sổ lớn | Cột lọc gập thành dải icon, xem trước ẩn được để danh sách rộng hơn | **Chưa** |
| A6 | Gợi ý theo Chương | Mỗi Chương gập còn số gợi ý; gợi ý đã xử lý gom một dòng | **Chưa** |

## Phần 2 · A1.2 Quyết định và lộ trình ghép

Chỗ nào từng nói khác nhau, giờ chốt một cách. Mỗi lần ghép một mục vào A0: chuyển sang token và lớp chung, đối chiếu với tài liệu, ghi bất đồng vào bảng ở § 2.1.

### 2.1 · Đã làm sạch ở bước này

Những chỗ các bản trước nói khác nhau hoặc làm chưa gọn, và cách trang tổng chốt.

| # | Trước đây | Trang tổng chốt |
|---|---|---|
| 1 | Bản ghép thử trước (S0, đã gỡ) thay màu cứng của P01, T3, P10 bằng biến; mỗi artboard một kiểu nút, kiểu chọn | Viết lại một lần: token chung + lớp CSS dùng chung (.btn, .seg, .sw, .step, .chk, .nb, .si); trạng thái vẽ theo aria-checked, aria-current, aria-disabled |
| 2 | Thanh trạng thái vẽ hai lần (trên và dưới) trong bản ghép thử | Một phần tử; vị trí đổi bằng CSS, Ẩn thì không vẽ |
| 3 | Cỡ chữ ghi “pt” nhưng vẽ như px | Ghi và vẽ bằng px (14–26, mặc định 18). Cần sửa P10b |
| 4 | Nhãn phạm vi “Trên máy này” ở mọi hàng | Chỉ gắn nhãn khi khác mặc định: Cả ứng dụng, Cho Truyện mới |
| 5 | Ô Xem trước ở Giao diện vẽ một khung thu nhỏ | Bỏ: cả khung là bản xem trước. Xem trước giấy viết chuyển sang Soạn thảo |
| 6 | Kiểu trình bày nằm ở Giao diện, các tùy chọn giấy ở Soạn thảo | Gom về Soạn thảo › Vùng viết |
| 7 | Nền V1 làm mờ mục đang chọn của công cụ chưa có | Vẫn đặt trước được cho Truyện mới, kèm nhãn “Có từ Bước …” |
| 8 | Sao lưu chỉ thấy trong Cài đặt | Thanh trạng thái có ô Sao lưu; lỗi luôn hiện và mở thẳng Kho và sao lưu |
| 9 | Chủ đề Theo hệ thống luôn ra Sáng | Theo Sáng / Tối của Windows (thử bằng ô Xem thử) |
| 10 | Lề sổ vẽ bằng viền trái của tờ giấy | Đường lề riêng (token marginLine), cách mép chữ 22 px; kẻ dòng vẽ chung một lớp nền |
| 11 | Phím mở Cài đặt chưa có | Ctrl+, (thêm vào danh mục phím) |
| 12 | Main, M01 có nhóm Gần đây; P01 không có | Thành cách sắp xếp “Mở gần nhất”. Phạm vi cập nhật tại quyết định 64 |
| 13 | Main, M01 có nhóm Dùng chung | Thành bộ lọc Nguồn: Riêng / Dùng chung trong Wiki; Timeline dùng chung nằm ở phạm vi Độc lập |
| 14 | Main, M01 đặt nút Trợ giúp (?) trên navbar | Trợ giúp nằm trong Cài đặt › Trợ giúp; navbar giữ 4 mục |
| 15 | Main ghi sao lưu và Nhập dự án / Phục hồi ở chân Thư viện | Sao lưu ở thanh trạng thái; Nhập, Phục hồi, Sao lưu toàn Thư viện vào menu ⋯ cạnh Tạo nháp |
| 16 | M01 mở thao tác phụ bằng menu chuột phải | Giữ menu chuột phải; khi bật bảng chi tiết, cùng danh sách lệnh nằm trong bảng |
| 17 | Tìm toàn kho Ctrl+Shift+F có ở Hệ thiết kế nhưng thiếu trong danh mục phím | Thêm vào Cài đặt › Phím tắt |
| 18 | Navbar Gọn 52 px với nút 38 px (bản ghép thử) trái quy tắc nút ≥ 40 px của L3 | Theo L3: Gọn 56 / nút 40, Vừa 72 / nút 48; ngang 44 / 52 px |
| 19 | L1, L3 có cỡ Rộng (nhãn bên cạnh); P10 có cỡ Lớn (nhãn dưới) | Giữ cả hai: Gọn · Vừa · Lớn · Rộng |
| 20 | P10 có 3 chế độ viết; Hệ thiết kế có 4 (Tập trung 1, 2) | Theo Hệ thiết kế: Bình thường, Đơn giản, Tập trung 1, Tập trung 2; đổi ở đầu khung viết |
| 21 | T1 có cột công cụ 6 nút riêng (Mục lục, Thống kê…); M02 có bảng “Kiểm tra trong lúc viết” | Một ray theo T3; Thống kê và Kiểm tra trong lúc viết gộp vào bảng Kiểm tra, người dùng tự xếp |
| 22 | M02 đặt “Xuất Markdown” trên thanh định dạng | Không ở thanh định dạng (T2 không có); để dành cho menu xuất khi ghép |
| 23 | M05 và M05c vẽ 13 Chương với tên khác Thư viện (31 Chương) | Timeline lấy Chương từ Thư viện; cảnh của M05c gắn theo Chương cùng tên; Quyển 1 · Mùa nước nổi (1–6), Quyển 2 · Gió chướng (7–31) |
| 24 | M05 có ô Phạm vi riêng; M05c có “Danh sách \| Bản đồ”; M05b gọi năm kiểu A–E | Một thanh kiểu xem: Danh sách mục · Cây (B) · Chữ T (C) · Lưới (E) · Ngang (A) · Làn (D); phạm vi theo Thư viện, trục tách riêng: Thứ tự kể / Thời gian thế giới (sau) |
| 25 | Ngang, Làn, lớp Bản dịch, lớp POV thuộc mức hoặc bước sau | Vẫn hiện trong danh sách nhưng tắt kèm lý do (Timeline Nâng cao, Bước 10) |
| 26 | Giao diện là một trang dài 6 khối | Chia 4 tab con: Chung · Thanh điều hướng và trạng thái · Soạn thảo: tab, khung, cột · Thư viện |
| 27 | L2 đặt chủ đề, kiểu trình bày và tùy chọn giấy ngay trên thanh tab | Thanh tab chỉ giữ tab và bố cục của tab; giao diện chỉnh ở Cài đặt |
| 28 | T3 tối đa 2 khung phụ; L3 tối đa 3 khung mỗi tab | Thống nhất: 3 khung mỗi tab (1 chính + 2 phụ); khung thừa khi đổi bố cục thu vào tab con, không đóng |
| 29 | Timeline trong Soạn thảo chỉ mở được ở khung phụ (T3, L3): hẹp, Chữ T và Lưới bị bóp | Thêm loại tab toàn không gian: che thanh định dạng, khung và cột công cụ; giữ thanh tab, đầu trang, thanh trạng thái. Mỗi Truyện một tab Timeline; mở từ nút +, ray Cảnh, Bản thảo phụ, hoặc nút “Mở thành tab Soạn thảo” ở Thư viện |
| 30 | Mở Chương từ Timeline nhảy sang trang Soạn thảo và mất chỗ đang xem | Trong tab toàn không gian: Chương mở ở tab viết (có ★), tab Timeline giữ nguyên kiểu xem, Chương chọn; Duyệt nhanh đi theo thứ tự Timeline |
| 31 | Thư viện chia nhóm thành tab; Truyện chỉ là một tab ngang hàng Wiki, Ảnh | Bố cục Kệ (mặc định): danh sách Truyện ở đầu; Bản thảo độc lập, Wiki, Timeline, Ý tưởng, Ảnh, Tất cả thành hàng tab ngang bên dưới, mở từng mục, hàng tab dính đầu khi cuộn; “Xem tất cả ›” mở danh sách có lọc. Kiểu Xếp dọc (gập từng mục) và bố cục Nhóm theo tab giữ ở Cài đặt |
| 32 | Bấm Truyện chỉ lọc danh sách theo nhóm; chưa có trang Chi tiết Truyện (P02) | Trang Truyện: bìa, tên, thể loại, số Quyển · Chương · tiếng · Wiki, mô tả, giới thiệu (Xem thêm); bên dưới hàng tab Quyển (mở sẵn, quá 10 Chương thì Hiện thêm), Chương ngoài Quyển, Bản thảo chưa thành Chương (nút Tạo Chương…), Wiki, Timeline, Ý tưởng, Ảnh |
| 33 | T3 vẽ Timeline cột, Wiki theo thẻ riêng; T1 vẽ lưới Công cụ nâng cao riêng, chưa nối với ray | Ghép vào cột công cụ của A0: Timeline cột (khối cao theo số đoạn, + giữa hai khối tạo cảnh dự kiến, bấm khối tô đoạn trên trang, ‹ › đổi Chương không đổi khung viết); Wiki theo thẻ (Chương này / Toàn truyện, lọc theo thẻ, ứng viên chờ xác nhận, Quản lý thẻ: thẻ mặc định chỉ ẩn hoặc đổi màu); Thêm công cụ (thứ tự và ẩn trên ray, mục Có ở đợt sau); Công cụ nâng cao mở bằng Ctrl+Shift+P, xem trước mức mà không đổi gì |
| 34 | Wiki hiện chữ cái đầu trong ô tròn; cảnh Timeline chỉ là chấm màu — nhiều mục trùng chữ, khó lướt | Bộ icon gắn mục A4 (106 icon, 9 nhóm, nét 1,75 lưới 24): hồ sơ Wiki, cảnh ở Cây và Timeline cột, Ý tưởng mang icon theo màu thẻ / loại cảnh; gán theo từ khóa đầu tiên trong tên rồi theo thẻ, đổi ở bảng chọn F24. Cài đặt Biểu tượng mục: Icon / Chữ cái đầu |
| 35 | Wiki và Timeline là hai trang riêng; trạng thái theo mốc (WIKI-07–09) chưa có chỗ hiện | Trang ghép A5 Wiki × Timeline: hàng là chủ thể Wiki, cột là mốc (trục Được kể theo Chương hoặc Xảy ra theo thời gian thế giới), băng là giá trị có hiệu lực; ba lớp Trạng thái · Quan hệ · Người biết; góc nhìn Sự thật (mặc định) / Độc giả / POV của Chương / từng nhân vật — “mất tích” là điều người khác biết, sự thật ghi riêng; khung Tại mốc, thử / chốt mốc. Ba cấu hình: đủ, TH22 (Timeline Cơ bản, neo tạm theo Chương), Wiki Cơ bản (Có mặt / Được nhắc) |
| 36 | Niềm tin ghi theo từng người × thuộc tính, một hiểu lầm sinh hàng chục bản ghi phải cập nhật tay | Ghi chính hiểu lầm: Phiên bản (giá trị ngầm, nguồn lan truyền) + Nhóm tin + ngoại lệ; ô còn lại suy ra. Gợi ý tự động 4 mức (A cấu trúc, B mẫu câu, C mâu thuẫn, D hồ sơ mới), theo lô, có căn cứ, không tự ghi. Mô phỏng A6: 7 chương, 17 thẻ, dời cảnh camera tốn 1 thao tác thay cho 6 bản ghi sửa tay |
| 37 | Sau mỗi Chương tác giả tự nhớ ai xuất hiện, ai đổi gì; hồ sơ chỉ là bản cuối, không đọc được tại một Chương cũ | Luồng Duyệt Wiki A7 (6 bước, mở khi đánh dấu xong Chương): Xuất hiện theo cảnh (Tham gia / Chỉ nhắc, khớp chữ nghi ngờ hiện vàng) → Hồ sơ mới → Cập nhật chỉ cái thật sự đổi → Mệnh đề dùng chung (một câu hỏi, mỗi hồ sơ một câu trả lời theo góc nhìn) → Điều giấu, manh mối → Ghi một lượt. Hồ sơ tại Chương N: thông tin đúng mốc, điều giấu có manh mối, mệnh đề, Xuất hiện bỏ Chương vắng; mục trống thì ẩn; góc nhìn Tác giả / Độc giả |
| 38 | Niềm tin ghi như một trường trong hồ sơ (tài liệu 09, 11); câu hỏi chung cho nhiều người phải chép sang từng hồ sơ, độc giả không có chỗ | Mệnh đề là bản ghi riêng thuộc Wiki Nâng cao (WIKI-09), không phụ thuộc Timeline: mẫu câu hỏi + đối tượng gắn (nhận diện không bằng chữ), đáp án chọn từ Wiki, có “Không phải …” và “Chưa rõ”; không phải thành viên khác Chưa rõ. Tác giả nhập lượt (chứng kiến, nói, phản bác, giả vờ, tuyên truyền, bằng chứng, lật vỏ), app suy câu trả lời bằng 15 luật không cần AI: tự gắn nói dối, hai tầng Tin thật / Thể hiện, mệnh đề lồng, vỏ bọc nhiều tầng, nhóm tin cứng, đánh giá dựa trên mệnh đề khác. Bảng A8; A5 đổi mệnh đề sang dạng câu hỏi; A6, A7 ghi nguồn gợi ý Luật / Cần AI |
| 39 | Một nửa sự thật (câu đúng mà ngụ ý sai, lời ghép, lỗi thời, phóng đại) bị gắn là nói thật | Lượt mang thêm phần Ngụ ý do tác giả chọn (2 bấm); thêm luật R16–R20: đánh lừa bằng sự thật, lời ghép đúng k/n và bác từng phần, sự thật theo mốc (lỗi thời), lượng từ theo nhóm tính từ thành viên (phóng đại, giảm nhẹ), biết một phần. Có trong A8 |
| 40 | Hồ sơ Wiki chưa có trang đầy đủ; mỗi bảng thiết kế tự đặt mục riêng | Trang hồ sơ A9: 8 mục lớn dùng chung cho mọi loại (Tổng quan · Tình trạng tại mốc · Chỉ số và năng lực · Tính cách và động cơ · Quan hệ · Ai biết gì · Hành trình và dấu vết · Nguồn và ghi chú), tự phân loại từ tài liệu 02, 09, 10; mục không áp dụng thì mờ, mục trống ẩn. Mục nhỏ tự tạo (chỉ số, kỹ năng, túi đồ…) có kiểu trường, theo mốc, ghim, áp cho mọi hồ sơ cùng loại. Khung tài liệu: Ở cảnh này → Đã ghim → mục lớn gập; mốc theo con trỏ, khóa được |
| 41 | A2 (form bản đầu) đã lỗi thời; bảng cũ không ghi trạng thái; A7 và A9 cùng vẽ hồ sơ | Gỡ A2 khỏi canvas (A3 thay thế, quy tắc còn dùng gộp vào A3 §7); các bảng A dồn lại; M04 ghi đã thay bằng A9, M03, M06–M08 ghi chưa ghép A0; P10b đổi cỡ chữ sang px; A7 mục 2 là bản rút gọn, bố cục đầy đủ theo A9 |
| 42 | Trang hồ sơ nhiều thao tác: sửa một giá trị phải qua form, xem thay đổi phải dò từng mốc | Hồ sơ kiểu Hiện đại (mặc định, Cổ điển ở Cài đặt): thẻ ghim lớn có nhãn ↑ từ Ch.N, thanh mốc đánh dấu mốc có thay đổi, bấm thẳng vào giá trị để sửa bằng gợi ý (3 bấm, không gõ, mốc mặc định là mốc đang xem), gõ nhanh “/ tên trường + giá trị” khớp bằng luật, đề xuất của Duyệt Wiki nhận ngay trong hồ sơ, dòng thay đổi có hoàn tác từng mục, thêm nhóm từ mẫu 1 bấm, góc nhìn Độc giả làm mờ tại chỗ |
| 43 | Thẻ hồ sơ kiểu Hiện đại so le, khó lướt; không chọn được thẻ nào cần xem | Lưới đều (thẻ cùng hàng cao bằng nhau, mỗi thẻ 5 / 8 dòng / tất cả, “Hiện thêm”) là mặc định; Cột so le và Danh sách là tùy chọn. Màu thẻ theo mục lớn (viền trên, nền đầu thẻ, chấm màu), một màu hoặc tắt. Sắp xếp bố cục: ‹ › đổi chỗ, độ rộng 1/2/3, đổi màu, ẩn thẻ (danh sách “Đang ẩn” để hiện lại); mẫu Viết truyện · Chỉ số LitRPG · Tối giản · Đầy đủ; lưu cho mọi hồ sơ cùng loại hoặc riêng một hồ sơ |
| 44 | Hồ sơ dài, phải cuộn lên đầu trang để đổi mốc, gõ nhanh hay đổi bố cục | Thanh công cụ của hồ sơ (tên, thanh mốc, gõ nhanh, bố cục, màu, số dòng, Sắp xếp) dính trên cùng khi cuộn, thu còn một dòng khi cuộn xuống; phím / J K E P V Esc. Thêm bố cục Pinterest (cột so le, thẻ rộng 3 cột trải ngang) bên cạnh Lưới đều và Danh sách |
| 45 | Hồ sơ Wiki chỉ có trên bảng A9; trong A0 mở Wiki chỉ báo “ghép sau”, khung phụ hiện danh sách dòng chữ | Ghép A9 vào A0: Thư viện › mở hồ sơ Wiki ra trang Chi tiết Wiki (thẻ có icon và màu theo mục lớn, thanh mốc dính trên cùng, đề xuất và dòng thay đổi). Trong Soạn thảo, hồ sơ ở khung phụ dạng phẳng, không thẻ lồng: Ở cảnh này, hàng chỉ số ghim, mục lớn có icon và dòng kẻ. Hồ sơ dài chia hai khung phụ (Phần 1 Hồ sơ, Phần 2 Ai biết gì · dòng thay đổi) bằng một bấm, bố cục chuyển sang Một lớn, hai chồng; “Trang hồ sơ ↗” mở trang đầy đủ và quay lại được Soạn thảo |
| 46 | Chỉ mở được hồ sơ Wiki qua “Xem tất cả”; A5 Wiki × Timeline là bảng riêng, chưa có chỗ trong A0 | Bấm hồ sơ Wiki ở bất cứ đâu ngoài Soạn thảo (Kệ, trang Truyện, danh sách đầy đủ) mở trang Chi tiết Wiki; trong Soạn thảo mọi hồ sơ ở cột Wiki mở ở khung phụ dạng phẳng. A5 thành loại tab toàn không gian “Wiki × Timeline” như tab Timeline: lớp Trạng thái (góc nhìn Sự thật / Độc giả) và Người biết theo mệnh đề, cột là Chương (↺ hồi tưởng), khung Tại Ch.N bên phải; bấm tên chủ thể mở hồ sơ ở khung phụ của tab viết. Mở từ cột Wiki (“Xem theo mốc”) hoặc trang Chi tiết Wiki |
| 47 | Ray có hai mục cùng vai trò (Chương và Bản thảo phụ/khung phụ); Timeline Quyển, Wiki × Timeline theo Quyển và Mệnh đề chưa có lối mở trong Soạn thảo | Gộp thành một mục ray “Tài liệu” với 3 thẻ: Truyện (Quyển → Chương, Chương ngoài Quyển, Nháp; ⊟ mở ở khung phụ), Wiki (nhóm theo thẻ loại: Nhân vật, Địa điểm, Vật phẩm…; bấm mở hồ sơ ở khung phụ), Timeline (cảnh của Chương đang viết). Khối “Mở thành tab toàn không gian”: Timeline · Quyển / cả Truyện, Wiki × Timeline · Quyển / cả Truyện, Mệnh đề (lớp Người biết, chọn mệnh đề) — mỗi mục mở một tab Soạn thảo che khung và cột công cụ |
| 48 | Nút + ở thanh tab chỉ mở được Tab soạn thảo mới và Timeline cả Truyện | Menu + có nhóm “Toàn không gian · ” với đủ 5 lối tắt như ở Tài liệu: Timeline Quyển / cả Truyện, Wiki × Timeline Quyển / cả Truyện, Mệnh đề; mỗi dòng có icon. Truyện lấy theo tab đang xem (tab toàn không gian giữ Truyện của nó). Tab đã mở ghi “Đã mở · bấm để chuyển tới” và chuyển sang tab đó thay vì mở trùng; tab đang xem ghi “Tab đang xem”; Truyện chưa có dữ liệu thì dòng mờ kèm lý do |
| 49 | Mệnh đề không có điểm kết thúc: chạy mãi, không biết khi nào thôi theo dõi | Thêm điểm kết thúc (A8 mục 2, luật R21–R25). Chỉ tác giả đóng; app gợi ý khi mọi thành viên giữ đáp án cuối (Sáng tỏ) hoặc ít nhất một phần (Sáng tỏ một phần), tính tầng Tin thật. Đóng được cả khi chưa sáng tỏ: Bỏ ngỏ (người tin sai giữ đến hết) hoặc Hết liên quan. Sau mốc ■ lượt không được tính và bị báo; đổi sự thật hay mệnh đề gốc mở lại thì chuyển Cần mở lại. Mệnh đề lồng, phụ thuộc, lượng từ đóng theo gốc; Đánh giá chỉ tác giả đóng; sự thật theo mốc chỉ xét từ mốc cuối. Tùy chọn có tính Độc giả và Đúng · căn cứ sai |
| 50 | Chưa có chỗ xem toàn bộ mệnh đề; tìm mệnh đề của một nhân vật phải mở từng hồ sơ | Danh sách mệnh đề (A8 mục 2): thẻ trạng thái Tất cả / Đang hoạt động / Gợi ý đóng / Cần xem / Đã đóng / Chưa bắt đầu, có số đếm, tính tại cảnh đang xem. Khung lọc theo yếu tố tham gia: Nhân vật kèm vai trò (Bất kỳ, Biết đúng, Tin sai, Người nói; khớp bất kỳ/tất cả), Cảnh có lượt, Đối tượng gắn, Loại, Dấu hiệu (tin sai, Độc giả chưa biết đủ, giả vờ, nói dối, lồng/phụ thuộc). Trong nhóm là “hoặc”, giữa nhóm là “và”; mỗi lựa chọn hiện số mệnh đề sẽ khớp. Khung lọc ẩn được (bộ lọc vẫn chạy, nút hiện số bộ lọc); nhóm không dùng tắt ở Tùy chỉnh. Xếp theo cảnh / tin sai nhiều / tên; nhóm theo trạng thái / loại / đối tượng; mật độ Thẻ / Gọn. Mỗi dòng: thành viên kèm ✓ ½ ✗, làn cảnh có ■, nút Mở và Đóng/Mở lại. Trong app là mục Mệnh đề của trang Wiki và thẻ Mệnh đề ở Tài liệu; nhớ theo Truyện |
| 51 | Ba bộ khởi đầu (Viết tự do, Lập kế hoạch, Kết hợp) không đủ cho thể loại; bật từng mục qua 8 mô-đun mất 12–20 bấm và phải biết tính năng nằm đâu | Trang chọn bộ công cụ (A10): bộ = cách viết (Viết tự do, Kết hợp, Lập kế hoạch, Tự chọn) + gói đặc thù xếp lớp (8 thể loại, 3 cấu trúc/quy mô, 2 phát hành/ngôn ngữ) + tự chỉnh + mức kiểm tra. Gói chỉ thêm công cụ, mỗi tính năng ghi nguồn; mức kiểm tra lấy mức cao nhất gợi ý. Tự chỉnh giữ khi đổi bộ, có dấu và nút Đặt lại. Tóm tắt bên phải: tên bộ, độ phức tạp, cột công cụ sẽ hiện, mức từng mô-đun. Truyện có dữ liệu: xem trước Bật/Tắt/Mức kiểm tra/dữ liệu bị ẩn, áp rồi hoàn tác một lượt. Quyển kế thừa Truyện, mục khác mang dấu Khác Truyện và nút Theo Truyện. Lưu thành Bộ của tôi để dùng lại. Lối vào: bước 2 khi tạo Truyện (tinh chỉnh thu gọn), Công cụ và kiểm tra của Truyện/Quyển, Cài đặt › Mặc định cho Truyện mới, hộp Công cụ nâng cao, gợi ý ngữ cảnh |
| 52 | Wiki × Timeline chỉ xem được từng lớp (Trạng thái, Quan hệ, Người biết) cho nhiều chủ thể; muốn thấy trọn một nhân vật phải đổi lớp nhiều lần | A5 thêm lớp “Một chủ thể”: chọn một chủ thể ở thanh Chủ thể, mọi thông tin của nó trên cùng trục Chương hoặc thời gian thế giới, chia mục thu gọn được: Chỉ số (mục nhỏ tự tạo, ▲▼ so với mốc trước, ↺ ở Chương hồi tưởng), Trạng thái (theo góc nhìn đang chọn), Tài sản (sở hữu, đang giữ, của ai), Quan hệ (hai chiều), Mệnh đề (chủ thể biết gì; mệnh đề liên quan có bao nhiêu người biết, tin sai), Điều nhân vật tin, Người khác tin về chủ thể, Xuất hiện. Mục thu gọn còn ◆ ở mốc có thay đổi, bấm ◆ nhảy tới mốc đó; nút Thu gọn tất cả / Mở tất cả. Khung Tại mốc thêm Chỉ số tại mốc và nút Xem toàn bộ theo mốc từ các lớp khác. Mục Tài sản và Điều … tin chỉ có ở nhân vật |
| 53 | Tab Wiki × Timeline trong A0 chưa có lớp Một chủ thể của A5 | Đưa lớp Một chủ thể vào tab toàn không gian Wiki × Timeline (cả Truyện và Quyển 2): thanh Chủ thể, 8 mục thu gọn được (Chỉ số, Trạng thái, Tài sản, Quan hệ, Mệnh đề, Điều … tin, Người khác tin về …, Xuất hiện), ◆ ở mốc đổi khi thu gọn, Thu gọn tất cả. Khung Tại Ch.N hiện chỉ số và trạng thái; lớp Trạng thái có nút Xem toàn bộ theo mốc. Bấm dòng mệnh đề mở lớp Người biết, bấm tài sản hay niềm tin chuyển chủ thể. Dữ liệu dùng chung với A5 (STAT, REL, BEL, PRES) |
| 54 | Trang tổng cao cố định 900 px: màn thấp hơn thì phải cuộn cả bảng rồi lại cuộn trong trang, thanh trạng thái trôi mất; nội dung cuối sát mép dưới | Vỏ app cao bằng khung nhìn (tối thiểu 620 px): thanh điều hướng và thanh trạng thái luôn đứng yên, không còn lớp cuộn bên ngoài. Mỗi trang một vùng cuộn chính, cuối vùng có khoảng trắng ≈ 1/3 màn hình. Timeline: danh sách và khung chi tiết cuộn chung, khung chi tiết dính trên. Tab Wiki × Timeline: thanh công cụ đứng yên, bảng là vùng cuộn duy nhất, hàng Chương và khung Tại mốc dính trên. Riêng Soạn thảo giữ hai vùng song song: trang viết và cột công cụ, mỗi vùng một cấp |
| 55 | Timeline ít icon: khung chi tiết, chú giải, lưới chỉ có chữ và chấm màu; cây trong tab Soạn thảo thiếu icon cảnh so với Thư viện | Thêm icon có chọn lọc, theo cài đặt Icon mục (tắt thì về chữ cái/chấm): cảnh trong cây (cả tab Soạn thảo) mang icon loại cảnh, bỏ chấm màu trùng khi tô theo Loại cảnh; Chương có sự kiện quan trọng có ★ nhỏ; khung chi tiết: Loại cảnh, Địa điểm có icon, Wiki trong cảnh thành chip người có icon, Cảnh trong Chương dùng icon loại cảnh; chú giải Loại cảnh dùng icon thay chấm; Lưới có icon nhân vật/địa điểm ở đầu hàng. Không thêm icon cho nút kiểu xem, dòng số liệu Chương, thanh công cụ. Tab Timeline bỏ kiểu Danh sách mục (chỉ dùng ở Thư viện) |
| 56 | Chọn người, chủ thể bằng hàng nút liệt kê hết: 100 nhân vật thành 100 nút | Bộ chọn rút gọn: hàng nhanh chỉ hiện 4 mục dùng nhiều (có mặt ở cảnh, gần đây, xuất hiện nhiều; mục đang chọn luôn hiện) + nút “+ n … khác” mở cửa sổ danh sách: ô gõ để lọc (không dấu vẫn khớp), nhóm Gần đây / Có mặt / theo loại, số lần dùng, chọn một hoặc nhiều, Bỏ chọn, Xong. Danh sách ngắn, ổn định (≤ 5 mục, như góc nhìn nhân vật) dùng menu đổ xuống. Đã áp: A8 Người nói, Người nhận, Gắn với, lọc Nhân vật; A5 và tab Wiki × Timeline A0 thanh Chủ thể; A5 Góc nhìn: Sự thật / Độc giả / POV + menu Nhân vật |
| 57 | Mỗi chỗ chọn tự làm một kiểu cửa sổ; cửa sổ 440 px quá nhỏ cho Wiki hàng trăm hồ sơ | Bộ dạng cửa sổ (A11), chọn theo số mục: Menu đổ xuống (≤ 7 mục ổn định), Popover có ô lọc (8–29), Cửa sổ vừa 480 px (30–150, một chiều lọc), Cửa sổ lớn 1080 × 680 (Wiki, nhân vật, vật phẩm, ảnh: tìm, phạm vi Cảnh này / Chương này / Cả Truyện / Dùng chung, lọc Loại · Xuất hiện · Thẻ có số đếm, xếp Dùng nhiều / Gần nhất / Tên, Danh sách hoặc Lưới, chữ cái để nhảy, Hiện thêm 40, khung xem trước, khay đã chọn, nút chính ghi số, không kết quả thì gợi ý bỏ lọc và tạo mới). Thêm Bảng lệnh Ctrl+K (> lệnh, @ hồ sơ, # Chương), Hộp xác nhận, Xem trước tác động, Khung trượt không chặn trang. Quy tắc: không lồng quá một cấp, nhớ bộ lọc theo nơi mở, bàn phím đầy đủ, màn nhỏ thì cửa sổ lớn chiếm cả khung |
| 58 | Khối, hàng thẻ chiếm chỗ cố định; muốn thấy chủ thể chính phải cuộn qua đầu trang, chú giải, gợi ý | Mọi khối có tiêu đề và mọi hàng thẻ đều tắt mở được (mục 9): thu gọn còn một dòng có số mục và dấu hiệu (◆ đổi, ! lỗi); hàng thẻ ẩn để lại nút “Thẻ · n”, bộ lọc vẫn chạy; khung bên gập thành dải icon; đầu trang lớn gập thành thanh tên khi cuộn; Thu gọn tất cả khi từ 4 khối; nhớ theo máy và theo nơi, khối có lỗi mới tự mở lại một lần. Bảng rà 16 chỗ: 1 có, 7 một phần, 8 chưa |
| 59 | Mỗi bảng tự làm hàng nút chọn (Cấu hình, Chủ đề, Lớp xem, Kiểu xem…) bằng nút chữ giống nhau, khó đoán hệ quả | Bộ mẫu bộ chọn, bộ lọc (A12), chọn theo số lựa chọn, một hay nhiều, chỗ đặt, có cần giải thích: nút đoạn có icon (lớp xem), icon + chú giải (kiểu xem Timeline), thẻ lựa chọn có mô tả, nút “Nhãn: giá trị ▾” (góc nhìn, sắp xếp), câu hệ quả dưới lựa chọn (mức kiểm tra), thanh nấc cho mức có thứ tự (mức Wiki, Timeline), ma trận hai chiều có ô gạch chéo (cấu hình mô-đun), ô màu + tên (chủ đề), bậc thang phạm vi có số hồ sơ, công tắc có mô tả; lọc: chip có số đếm, hộp kiểm có thanh tỉ lệ, câu lọc, ô tìm có token, lớp có mắt và Chỉ lớp này, khoảng Chương có biểu đồ, nút Bộ lọc · n, bộ lọc đã lưu. Quy tắc: luôn hiện giá trị đang chọn, báo kết quả trước khi đóng, icon đi kèm chữ, ô không hợp lệ vẫn hiện, cùng mẫu cho cùng việc |
| 60 | Thanh nổi T1 có Liên kết, T3 có Cảnh | Đậm · Nghiêng · Ngoặc \| Ghi chú · Wiki · Cảnh (Cảnh chỉ ở mức Nâng cao); Liên kết ở Thêm › Định dạng |
| 61 | Thêm Quyển đầu có thể kéo theo gom Chương | **Thêm Quyển** tạo Quyển trống. **Gom Chương vào Quyển…** là lệnh riêng, chọn từng Chương ngoài Quyển và Quyển đích hoặc Quyển mới. Bỏ chọn sẵn ngoại truyện. Chỉ liệt kê Chương. Xem trước, đánh số theo chính sách và hoàn tác cả lượt. |
| 62 | Nhãn Chương và mục Nháp trong bộ lọc | Sáu nhãn theo hai trục: Dự kiến / Đang viết và Xong nháp / Đã biên tập / Sẵn sàng đăng / Đã đăng. Truyện bật nhãn, mặc định ba. Nhãn tắt lùi về nhãn bật trước trong cùng trục nếu có. Bộ lọc chỉ hiện nhãn đang dùng. Giữ dữ kiện gốc. Bộ lọc loại mục ghi Bản thảo. Chi tiết mặc định và trường hợp thiếu nhãn trước theo V-24. |
| 63 | Thành phần văn bản có phần xem và phần gợi ý | Tỷ lệ và độ phủ từ nhãn đã gán thuộc Kiểm tra Cơ bản. Gợi ý vai trò tự động thuộc Nâng cao. |
| 64 | Mở gần nhất xuất hiện rộng và thiếu quy tắc mở lại khung | Chỉ ở danh sách bản thảo, lấy lần mở thành công ở khung chính. Mỗi Doc chính nhớ các khung phụ và bố cục theo ngữ cảnh trên máy. Mở lại kiểm đích, phiên bản, quyền và khả dụng. Mẫu danh sách Chương có lệnh mở lại kèm khung phụ, phạm vi cách xếp ở danh sách Chương còn mở. |

Căn cứ [quyết định 24/11](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-24).

### 2.2 · Thư viện: hai cách trình bày giữ song song

Bản tổng quan (Main, Hệ thiết kế) và bản mô-đun (M01, M01n, P01) vẽ Thư viện khác nhau ở các điểm dưới đây. Không chọn một bỏ một: cả hai thành tùy chọn ở Cài đặt › Giao diện › Chế độ xem Thư viện.

| Điểm khác | Cách A · mặc định (Gọn) | Cách B (Tủ sách) | Khóa cài đặt |
|---|---|---|---|
| Khối Viết tiếp | Một dòng dưới tiêu đề “Thư viện”, nút cỡ thường (P01, M01) | Tên chương lớn, đường dẫn và đoạn đang dở; nút lớn (Main) | libResume Gọn / Nổi bật |
| Bìa Truyện | Băng ngang 120 px, chữ giữa, thẻ có viền (P01) | Bìa đứng 3:4 như gáy sách, tên ở trên, số quyển ở dưới (Main) | libCover Băng ngang / Gáy sách |
| Chọn Truyện ở Theo truyện | Danh sách Truyện → bấm để mở chi tiết, có “← Tất cả truyện” (P01) | Hàng chip Truyện ở trên, giữ khi đổi nhóm (M01n) | libPick Thẻ / Dải chip |
| Bảng chi tiết | Không có; bấm là mở ngay (P01, nguyên tắc “chọn là mở”) | Cột phải 330 px: tóm tắt, đoạn đầu, siêu dữ liệu, thao tác phụ; bấm lại để mở (M01) | libDetail Tắt / Bên phải |
| Nhãn nhóm | Biểu tượng + số mục (P01) | Chỉ chữ (Main, M01n) | libTabs |
| Thanh đường dẫn (cấp khung) | Không có; đường dẫn ở đầu khung viết | Thanh 48 px “LILIKAN \| Thư viện › …”, bấm được từng cấp (Main, M01) | pathBar Tắt / Bật |

Ô “Bộ trình bày” trong Cài đặt đặt nhanh cả nhóm: Gọn = cách A, Tủ sách = Viết tiếp nổi bật + gáy sách + bảng chi tiết + chỉ chữ. Chọn Truyện và thanh đường dẫn chỉnh riêng. Nút “Chế độ xem” trên thanh công cụ Thư viện mở đúng khối này. Những điểm giống nhau giữa các bản (6 nhóm × 2 phạm vi, tìm, sắp xếp, kiểu xem, bộ lọc nâng cao thu gọn, phân trang 10/20/50, mở chương kèm Duyệt nhanh) chỉ có một cách.

### 2.3 · Thiết lập bố cục đã chuyển vào Cài đặt

Phần thiết lập trong Bố cục & thiết lập (L1, L3) và Bộ công cụ (T2) giờ nằm trong Cài đặt của trang tổng; đổi là áp ngay lên khung, Thư viện và trang Soạn thảo.

| Thiết lập | Lấy từ | Nằm ở Cài đặt |
|---|---|---|
| Cỡ thanh điều hướng: thêm Rộng | L1, L3 §2 | Giao diện › Thanh điều hướng và thanh trạng thái |
| Cỡ thanh trạng thái Gọn 26 / Vừa 34 px | L3 §2 | như trên |
| Thanh trạng thái “Ẩn, hiện khi có lỗi” | L1, L3 §1 | như trên |
| Mục thanh trạng thái: Số ký tự, Vị trí đoạn, Ngôn ngữ tài liệu | L3 §3 | như trên · mặc định theo L3 |
| Độ rộng cột công cụ 240 / 280 / 360 | L3 §2 | Giao diện › Không gian soạn thảo |
| Bố cục Thư viện: Kệ / Nhóm theo tab | Yêu cầu 22/11 · Main, P01 | Giao diện › Thư viện › Chế độ xem Thư viện |
| Biểu tượng mục: Icon / Chữ cái đầu | Yêu cầu 22/11 · A4 | Giao diện › Thư viện › Chế độ xem Thư viện |
| Mục bên dưới Kệ và trang Truyện: Tab ngang / Xếp dọc | Yêu cầu 22/11 (lần 2) | Giao diện › Thư viện › Chế độ xem Thư viện |
| Mở Timeline từ Soạn thảo vào: Tab toàn không gian / Khung phụ | L3 §4, T3 (chỉ có khung phụ) | Giao diện › Soạn thảo: tab, khung, cột › Tab và khung soạn thảo |
| Cột công cụ khi mở tài liệu: Mở / Thu gọn | Hệ thiết kế (chế độ Đơn giản) | như trên |
| Cột công cụ ở phía đối diện navbar dọc | L3 §1 | Tự động, ghi trong mô tả |
| Thanh định dạng: lệnh ghim và Đặt lại | T2 §6 | như trên · liệt kê lệnh đang ghim |
| Mặt giấy vùng viết: Theo chủ đề / Luôn giấy ấm | L1, L3 §8 | Soạn thảo › Vùng viết |
| Chế độ viết khi mở (4 chế độ) | Hệ thiết kế | Soạn thảo › Vùng viết |
| Kiểu xem Timeline khi mở, tô màu mặc định, nút to cho Chương quan trọng, Arc chồng, cảnh dự kiến | M05b, M05c | Giao diện › Thư viện › Timeline của một Truyện |
| Bố cục cho tab mới (5 bố cục) | L2, L3 §7 | Giao diện › Soạn thảo: tab, khung, cột |
| Mở bản thảo phụ vào: khung nhận mở nhanh / tab mới | L3 §4, T3 | như trên |
| Thao tác đầu khung: luôn hiện / khi rê chuột, focus | L3 §8c | như trên |
| Khôi phục tab khi mở lại; đặt lại tỷ lệ khung; hoàn nguyên bố cục | L3 §6–7 | như trên |
| Mục thanh trạng thái Quyền sửa, Bản chính | L3 §3 | Giao diện › Thanh điều hướng và trạng thái |
| Phím tab và khung (Ctrl+T, Ctrl+W, Ctrl+Tab, Ctrl+1…9, Ctrl+\, Ctrl+Shift+M/E, Shift+F6) | L3 §10 | Phím tắt › nhóm Tab và khung |
| Chủ đề, kiểu trình bày, giấy kẻ, lề sổ, vị trí chương (chọn trên thanh của L2) | L2 | Không còn trên thanh tab; chỉ ở Cài đặt (Chung, Soạn thảo › Vùng viết) |

### 2.4 · Thứ tự ghép vào trang tổng

Mỗi lần ghép một mục: chuyển sang token và lớp chung, đối chiếu với tài liệu, ghi bất đồng vào bảng ở §2.1.

| # | Mục | Ghép từ | Trạng thái |
|---|---|---|---|
| 1 | Khung, navbar, thanh trạng thái, Cài đặt | P10, P10b, L1, Main | **Có trong A0** |
| 2 | Thư viện | P01 (6 mục × 2 phạm vi), Main, M01, M01n, Duyệt nhanh (M03b) | **Có trong A0** · bố cục Kệ mặc định |
| 3 | Trang Truyện (P02), trang Quyển (P03), tạo tức thì | Yêu cầu 22/11 và 23/11, tài liệu 16 §3 | **Có trong A0** · Tạo Truyện, Quyển, Chương, nháp không qua biểu mẫu: tạo ngay mục trống, mở trang của nó (Truyện, Quyển) hoặc trang viết (Chương đánh số theo chính sách của Truyện, nháp); tên, mô tả hiện chữ gợi ý và sửa tại chỗ; ảnh bìa mặc định; thể loại riêng cho Truyện và cho từng Quyển · còn: Tạo Chương từ bản thảo, chuyển Chương giữa Quyển, chọn ảnh bìa |
| 4 | Soạn thảo | M02, T1/T2 (thanh định dạng, Thêm có ghim, thanh nổi, Tìm–thay), T3 (ray, Phiên bản, Kiểm tra, Ghi chú), 4 chế độ viết | **Có trong A0**. Ray Tài liệu thay lối Quyển/Chương theo quyết định 47. Bản thảo phụ, Timeline cột, Wiki và Công cụ nâng cao xem dòng 5, 8 và V-09. |
| 5 | Tab, bố cục, khung Chính / Phụ / Tài liệu, Bản thảo phụ | L2, L3 §4–7, T3 | **Có trong A0** · mẫu cho Bước 8–10; nền V1 dùng một khung |
| 6 | Timeline trong Thư viện (mở một Truyện) | M05 Cây, M05c Chữ T + lớp tô, M05b A–E | **Có trong A0** · Ngang, Làn ở Nâng cao |
| 7 | Tab toàn không gian trong Soạn thảo (Timeline) | Timeline ở trên + L2, L3 (thanh tab) | **Có trong A0** · sau này dùng cho Wiki, Ý tưởng |
| 8 | Cột công cụ: Timeline cột, Wiki theo thẻ, Thêm công cụ và hộp Công cụ nâng cao | T3, T4, T1 | **Có trong A0 theo lộ trình nguồn**. V-09 theo dõi phần cần kiểm độ đầy đủ của bảng và lối mở. Hộp Công cụ và kiểm tra của Quyển theo V-05. |
| 9 | Bộ icon gắn mục | A4 | **Có trong A0** · Wiki (Kệ, cột), Timeline Cây và cột; còn: Chữ T, Lưới, bảng chọn F24 ở trang Wiki |
| 10 | Trang Wiki × Timeline | A5 · 09 WIKI-07–09, TL-08 · 02 nhóm 5–9 | **Có trong A0** · tab toàn không gian dùng nguyên bản A5: 4 lớp (Trạng thái, Quan hệ, Người biết, Một chủ thể), hai trục Được kể / Xảy ra, góc nhìn Sự thật / Độc giả / POV / nhân vật, cột Gọn / Chi tiết, thử dời mốc, ghi trạng thái, khung Tại mốc, chú giải · còn: lọc cột theo Quyển cho tab “Quyển 2”, nối mức Wiki, Timeline trong Cài đặt |
| 11 | Gợi ý Wiki tự động · mô phỏng | A6 | Bảng mô phỏng chạy được · còn: lớp Phiên bản và khung Gợi ý trong A5, ứng viên trong cột Wiki của A0 |
| 12 | Duyệt Wiki sau Chương, hồ sơ tại Chương N | A7 | Bảng thiết kế A7 chạy được · còn: nút Duyệt Wiki ở cột công cụ A0, hồ sơ Wiki A0 dùng bố cục theo mốc |
| 13 | Mệnh đề không cần AI | A8 · ví dụ chậu cây Ch.20–22, phù thủy | Bảng A8 chạy được, có danh sách và bộ lọc, điểm kết thúc (R21–R25) · còn: đưa danh sách vào trang Wiki (mục Mệnh đề) và thẻ Tài liệu của A0, nút “+ Cách hiểu” trong hồ sơ A0, mốc ■ ở lớp Người biết của tab Wiki × Timeline, 09 WIKI-09 và 11 dòng 04 đã đồng bộ theo D-02 |
| 14 | Hồ sơ Wiki chi tiết, khung tài liệu, mục nhỏ tự tạo | A9 · tài liệu 02, 09 WIKI-01–09, 10 DLK-07, 16 | **Có trong A0** · trang Chi tiết Wiki, khung phụ phẳng chia hai khung · còn: sửa tại chỗ, sắp xếp thẻ trong A0 |
| 15 | Các dạng cửa sổ và bộ duyệt hồ sơ | A11 | Bảng A11 chạy được · còn: thay cửa sổ chọn chủ thể A0/A5 và “Gắn với” A8 bằng cửa sổ lớn, “Xem tất cả” ở cột Wiki mở cửa sổ lớn, Bảng lệnh vào A0 |
| 16 | Mẫu bộ chọn, bộ lọc dùng chung | A12 | Bảng A12 chạy được (19 mẫu, bảng áp vào Lilikan) · còn: thay hàng nút Cấu hình, Chủ đề ở A5 bằng ma trận, ô màu; lớp xem A0/A5 dùng nút đoạn có icon; câu lọc cho danh sách mệnh đề A8; lớp có mắt cho Timeline |
| 17 | Phiên bản bản thảo và luồng mở | A13 · 09 §01.3, §07.2 · 16 §2 · Thiết kế lưu trữ §5.1, §5.3 | Bảng A13 chạy được: bản đồ phiên bản, luồng mở 6 lối, 5 thao tác, 6 ca kiểm · còn: nối vào A0 (cột công cụ Phiên bản dạng bản đồ, nhãn đầu trang ghi bản chính, khung phụ mở mốc ghim chỉ đọc, Viết tiếp theo điểm cục bộ) |
| 18 | Bộ định dạng vai trò, thành phần văn bản | A14 · 09 §01.4, §02 Thành phần văn bản | Bảng A14 chạy được: 11 ký hiệu, 4 bộ có sẵn, chấm điểm ngoặc kép (câu thoại / trong câu / chưa chắc), vai trò tự đặt, tỉ lệ và độ phủ · còn: Cài đặt › Soạn thảo › Bộ định dạng vai trò và Kiểm tra › Thành phần văn bản trong A0, gói A10 bật sẵn bộ |
| 19 | Trang chọn bộ công cụ (Công cụ và kiểm tra) | A10 · Hồ sơ sáng tác §2–3, §6–7 | Bảng A10 chạy được · **Một phần trong A0**: chọn thể loại gợi ý thêm gói, chip Bộ công cụ ở trang Truyện và trang Quyển (cách viết + gói; Quyển kế thừa hoặc khác Truyện), ⋯ › Bộ công cụ… · còn: trang tinh chỉnh từng công cụ trong A0, hộp Công cụ nâng cao, thay ba bộ khởi đầu ở Cài đặt, ẩn/hiện mục ray theo bộ |
| 20 | Trang Wiki, Ý tưởng riêng; Cần xử lý | M03, A9, tài liệu 09 | Trang Chi tiết Wiki đã có trên mẫu. Danh sách Wiki, trang Ý tưởng và Cần xử lý theo V-18 |
| 21 | Tìm kiếm | M06 | Chờ |
| 22 | Ý tưởng, Wiki, Timeline | M03–M05c, T3 (Timeline cột, Wiki theo thẻ) | Chờ |
| 23 | Ngôn ngữ, Hành trình viết | M07, M08 | Sau V1 |
| 24 | Trạng thái khó | Trang-thai (lỗi lưu, chỉ đọc, kho trống) | Ghép theo từng mục |
