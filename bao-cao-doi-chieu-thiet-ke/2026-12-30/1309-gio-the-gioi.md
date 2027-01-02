# Đối chiếu giao diện · Gắn thời gian, trục thế giới (mẫu) · 30/12/2026 13:09 (UTC+07:00)

- **Main** 427ff871046808d902473446624d5dd5f9ad12c7
- **Chuẩn dùng** theo bản sao: A16 mục 3, 4 cho bảng cảnh và trục; A25 mục 1, 2, 6 cho hộp và tình huống; A17 mục 3 trùng A16 mục 4. Canvas gốc không mở được ở phiên này: công cụ đòi chủ dự án đồng ý từng lần.
- **Đã xem** màn mẫu `#/p/world-time` chạy bằng `pnpm run dev` trên Chromium.
  - Ảnh: 1.440 × 900 và 1.100 × 900; Sáng và Tối. Tương phản đo ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
  - Tình huống: thường, lần đầu, đang tải, chỉ đọc, kho bận, kho bị khóa, tắt giờ của cảnh, 3.000 cảnh, chỉ thời gian thế giới (`?case=world_only`), Timeline tắt (`?case=no_timeline`).
  - Hộp: cảnh chưa có giờ, cảnh đủ đầu cuối, cảnh dự kiến, cảnh sau quá xa, cảnh sau sớm hơn, trước mốc 0, ô sai, cuối trước đầu, chỉ đọc, hai kiểu tắt.
  - Trục: Đều, Theo tỉ lệ, tách chấm gộp, phóng hết cỡ, hiện theo lịch, Ctrl và Shift + con lăn, kéo nền. Phím: Tab hết trục và hộp, ← →, Home, End, Enter, Esc, Hoàn tác.
- **Chưa xem** Windows/WebView2; lệnh thật của lõi (chờ P-E40); lỗi đọc (màn mẫu chưa có tình huống này); gõ Telex thật; Tương phản cao; Truyện có từ ba lịch.
- **Tóm tắt** Lệch đáng sửa nhất: hiện theo lịch thì có chấm sang ngày mới mà không ghi ngày. 🔴 0 · 🟠 3 · 🟡 5.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/world-time/`. «A16», «A25», «A1.1» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là tệp ở `docs/thiet-ke/bang/`. Mỗi mục đều thấy ở ít nhất hai lần mở màn. Phiếu đã dựng của mọi mục là P-E23; phiếu nối màn là P-E40, chưa ai nhận.

### HD-188 · 🟠 · Hiện theo lịch: có chấm sang ngày mới mà không ghi ngày

- **Thiết kế** A16 dòng 236: «Chấm lớn là mốc đầu tiên của một ngày […], ghi ngày bên dưới.»
- **App** Chọn «Hiện theo: Lịch bến» ở cỡ mặc định, cả 1.440 và 1.100 px: năm chấm lớn thì chấm 1 (ngày 11 tháng 10) và chấm 6 (ngày 14 tháng 10) chỉ có giờ. Nhãn ngày rộng hơn bước 120 px giữa hai chấm, và nhãn chạm nhãn trước thì bị bỏ (`WorldAxis.svelte:154–170`). Hiện theo thời gian thế giới thì đủ cả năm.
- **Hại** Chấm 1 ghi «22:00», đứng ngay sau «20:10 · ngày 3 tháng 8 năm 1», nên dễ đọc là cùng ngày 3 tháng 8. Thật ra cách 67 ngày. Ngày đúng vẫn có khi rê chuột và ở danh sách dưới, nên không xếp 🔴.
- **Vì sao nên sửa sớm** P-E40 cho trục mở sẵn theo lịch của Truyện, nên đây sẽ là cảnh đầu tiên tác giả thấy.
- **Cách thấy lại** Mở màn, bấm «Lịch bến» ở góc phải trên trục.
- **Đề xuất** Dùng nhãn ngắn của lịch (P-G10 có dạng ngắn), chỉ ghi tháng, năm khi đổi tháng, năm; vẫn không đủ chỗ thì giãn bước. Không để chấm lớn nào thiếu ngày ở khoảng cách đều. Vào P-E40.

### HD-189 · 🟠 · Tắt giờ hoặc tắt Timeline: có câu nhưng không có chỗ bật lại

- **Thiết kế** A1.1 dòng 172: «một dòng chỉ chỗ bật lại ở Công cụ và kiểm tra»; A25 dòng 18–20 vẽ kèm nút «Công cụ và kiểm tra».
- **App** `?state=off` và `?case=no_timeline`: dải chỉ ghi «… đang tắt ở Truyện này. Giờ đã gắn vẫn xem được, nhưng chưa gắn thêm được.» Không nói bật ở đâu, cả màn không có nút hay liên kết nào tới đó (`WorldTimeTab.svelte:106`).
- **Không ai nhận** P-F62 hàng 7 làm cho Timeline; P-E40 chỉ nhận nút này cho Bộ lịch (HD-180).
- **Đề xuất** Làm như HD-180: nút mở Bộ công cụ, đúng dòng Lịch hoặc dòng Timeline tùy công cụ đang tắt. Vào P-E40.

### HD-190 · 🟠 · «Chưa đặt được lên trục» hiện hết mọi cảnh, không có số thứ tự kể

- **Thiết kế** A1.1 dòng 168: nhiều dữ liệu thì 24 mục mỗi trang. A16 HTML dòng 1445, dựng ở 2300: mỗi nút ghi số thứ tự kể, tên và lý do.
- **App** Mỗi cảnh chưa có giờ là một nút chỉ có tên, vẽ hết một lượt (`WorldTimeTab.svelte:155`). Ở `?state=many` có 100 nút trong khung cao 100 px, nội dung cao 396 px. Từ «Phóng to» phải bấm Tab 101 lần mới tới danh sách cảnh.
- **Hại** Truyện dài mới bắt đầu gắn giờ thì gần hết cảnh nằm ở đây, nên số nút theo số cảnh. Bản mẫu 3.000 cảnh chỉ để trống 100 nên không lộ ra. Hai cảnh trùng tên thì không phân biệt được.
- **Đề xuất** Hiện chừng một hàng nút kèm số thứ tự kể, phần còn lại là «Còn n cảnh» đưa tới danh sách dưới, vốn đã chỉ vẽ hàng đang thấy. Cả nhóm nên là một chặng Tab. Vào P-E40.

### HD-191 · 🟡 · Giờ cuối lấy từ cảnh sau trông gần như giờ tác giả đặt

- **Thiết kế** A16 dòng 193: «chữ nghiêng “→ …”»; HTML `.lh-tc[data-k=auto]>span` nghiêng, màu nhạt hơn.
- **App** Chữ đứng, cùng màu với giờ đã đặt; chỉ khác dòng nhỏ «Lấy từ cảnh sau» và dấu →. Trên trục, thanh lấy từ cảnh sau chỉ khác độ mờ 45 % (`WorldAxis.svelte:439`), so với nền còn Sáng 2,06; Ngà 1,96; Đồng cỏ 1,92; Giấy ấm 1,99; Tối 3,09.
- **Đề xuất** Chữ nghiêng như bảng. Thanh dùng nét đứt hoặc viền thay cho độ mờ; bảng không vẽ thanh này nên TL chọn.

### HD-192 · 🟡 · Ô Đầu không nói cảnh ghi theo lịch nào

- **Thiết kế** A16 HTML dòng 1755: lịch đang hiện khác lịch đã ghi thì dòng nhỏ có «ghi theo …».
- **App** «Gặp ông lái đò» ghi theo Lịch bến, đang hiện theo thời gian thế giới: ô Đầu chỉ có «ngày 277, 17 giờ 15 phút». Phải mở hộp mới biết. P-E23 bỏ «Độ chính xác» ở dòng nhỏ này, không nhắc phần «ghi theo».
- **Đề xuất** Thêm dòng nhỏ «Ghi theo Lịch bến» khi hai bên khác nhau. Có ích nhất khi Truyện có hai lịch sau khi nhập gói (P-E40).

### HD-193 · 🟡 · Cuối trước đầu: lưu xong thì hết cảnh báo

- **Thiết kế** Không bảng nào vẽ trường hợp này trong bảng cảnh. A16 tô ấm ô thiếu cuối và ô mốc hỏng (HTML `.lh-tc[data-k=miss]`, `[data-k=err]`).
- **App** Trong hộp có câu cảnh báo màu ấm. Lưu xong, ô Cuối nền thường, ghi «Đã đặt»; cột Thời lượng ghi «Cuối trước đầu» bằng chữ phụ màu xám như một thời lượng (`SceneTable.svelte:67`). Ô chỉ thiếu cuối lại được tô ấm, nên lỗi nặng hơn trông nhẹ hơn.
- **Cách thấy lại** Gắn «Đèn tắt bên sông» đầu ngày 278, cuối ngày 277, Lưu.
- **Đề xuất** Nên bổ sung thiết kế: tô ô Cuối như ô thiếu cuối, dòng nhỏ ghi «Cuối trước đầu».

### HD-194 · 🟡 · Viền nút «Trước mốc 0» nhạt hơn mức chung

- **Thiết kế** A1.1 dòng 8: viền điều khiển từ 3 : 1 ở cả năm chủ đề. Nút này do P-E23 thêm, bảng không vẽ.
- **App** Dùng `--color-line` (`MarkField.svelte:148`): Sáng 1,35; Ngà 1,28; Đồng cỏ 1,32; Giấy ấm 1,34; Tối 1,61.
- **Đề xuất** Đổi sang `--color-control-line`, như HD-184. Viền ô nhập cùng hộp là của `TextField`, P-F42 đã nhận.

### HD-195 · 🟡 · Hoàn tác xong focus về đầu trang

- **Thiết kế** Bảng không nói riêng về Hoàn tác; A25 mục 6 đòi giữ chỗ khi quay lại.
- **App** Lưu giờ hoặc Xóa giờ rồi bấm «Hoàn tác», bằng chuột hay Enter: giờ trở lại đúng, focus ở `body` (`WorldTimeSample.svelte:25`). Lưu, Xóa giờ, Hủy, Esc thì focus đúng chỗ.
- **Đề xuất** Về chấm của cảnh, hoặc nút của nó ở «Chưa đặt được lên trục»; đã có sẵn `focusScene`. Cùng lỗi với HD-174, HD-187.

## Đã khớp

- **Bố cục:** Khoảng cách và Hiện theo trên trục, «Chưa đặt được lên trục» dưới trục; bốn cột bảng cảnh đúng tên, thứ tự và tỉ lệ 1,1 : 1 : 1.
- **Trục:** thứ tự theo giờ, số trong chấm là thứ tự kể, chấm lớn ở mốc đầu của ngày (32 px; bảng 34 px), chấm nhỏ 26 px (bảng 24 px), cảnh dự kiến viền đứt.
- **Kéo và cuộn (A1.2 #71):** kéo nền dời trục và không mở hộp; Shift + con lăn cuộn ngang; con lăn thường cuộn trang; Ctrl + con lăn phóng quanh con trỏ.
- **Hộp:** tiêu đề «Gắn thời gian · tên cảnh», dòng Truyện › Chương, Hủy và Lưu; câu nói trước giờ cuối đúng ở mọi ca đã thử; mở từ ô Cuối và ô Đầu.
- **Ô chưa gắn, ô thiếu cuối:** viền đứt chữ màu nhấn; nền ấm kèm lý do.
- **Phím:** ← → Home End theo thứ tự thời gian, Enter mở hộp, Esc đóng và về đúng nút đã mở; Tab trong hộp đi vòng đủ.
- **Tình huống:** lần đầu, chỉ đọc, chỉ thời gian thế giới (không còn dấu vết của lịch). Không cuộn ngang trang ở tình huống nào đã xem; không nút nào dưới 24 px.
- **Nợ hình P-E23** (#1060): đã xem trục, chấm gộp, thanh, nhãn, danh sách, hộp ở hai cách ghi, dải báo, cảnh dự kiến ở Sáng và Tối trên Chromium. Nhãn lệch ở HD-188, thanh lệch ở HD-191, còn lại khớp. Ngà, Đồng cỏ, Giấy ấm chỉ đo tương phản.

## Đã có phiếu hoặc đã chốt, không ghi

- Đầu và Cuối hiện cùng lúc, bỏ Thời lượng, Độ chính xác, Bậc, Phần và các cách nhập khác; bấm chấm là mở hộp; bỏ dải nền theo ngày, mạch cảnh, nhãn khoảng cách xa, Việc cần làm, ngưỡng: P-E23, «Chỗ lệch bản sao».
- Trục mở theo lịch của Truyện, Cuối theo cách ghi của Đầu, chỉ đòi bậc lớn nhất, lỗi đọc: P-E40, P-G07.
- Không có «Cỡ thật», «Vừa khung»; mức phóng không nhớ khi tải lại: A1.2 #112 đang chờ chủ dự án chốt phạm vi, có kể tên trục này. Nay sau khi tách một chấm gộp phải bấm «Thu nhỏ» 5 lần để về toàn trục.
- Đang tải chỉ có chữ «Đang tải…», mất thanh công cụ, không `aria-busy`: P-E40 nhận tình huống này; nên làm như HD-172.
- Dải báo chỉ đọc nền hồng: P-F42.

## Mục cũ của màn này

Không có, đây là lần soát đầu.
