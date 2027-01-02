# Đối chiếu giao diện · Wiki: đổi tên, gộp, nơi dùng (mẫu) · 30/12/2026 10:10 (UTC+07:00)

- **Main** bd4a5b4815120bd0042bfbe4fbc4d5d5c698be43
- **Chuẩn dùng** theo bản sao: A20 mục 2, 7, 10, 11 (đổi tên, lưu trữ, khung trang) và F7 mục 3, 5 (hộp Gộp; A20 dòng 141 chỉ sang F7). Canvas gốc nay ở `1798600087-a83d`, mới hơn bản sao `1798520565-0dc5`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium: `#/p/wiki-usage`, mở từ «Ông Sáu» và từ «Ông lái đò».
  - Ảnh ở 1440 × 900 chủ đề Sáng và 1100 × 900 chủ đề Tối; thêm cửa sổ cao 480 và 600 px.
  - Tình huống: thường, lần đầu, đang tải, chỉ đọc, kho bận, kho khóa, Wiki tắt, `case=stale`, `case=undo_conflict`, tên 319 ký tự.
  - Menu ⋯; hộp Đổi tên, Gộp (cả bốn lựa chọn), Lưu trữ; các thông báo và Hoàn tác bị từ chối. Tab, mũi tên, End, Enter, Esc, chỗ con trỏ về.
- **Chưa xem** Windows/WebView2; gõ Telex thật; kho thật (màn mẫu, P-E30 mới nối); chủ đề Ngà, Đồng cỏ, Giấy ấm và Tương phản cao.
- **Tóm tắt** Lệch đáng sửa nhất: hộp Gộp không cho chọn khi hai hồ sơ có trường khác nhau, và chưa phiếu nào nhận phần đó. 🔴 0 · 🟠 4 · 🟡 2.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/wiki-usage/`. «F7», «A20» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`. Mỗi mục đều thấy ở ít nhất hai lần mở màn.

Năm mục đầu đều ở hộp Gộp. TL đã chốt 23/12 rằng bản mẫu giữ nguyên, phiếu nối làm theo A1.2 #73 và F7 (P-B67, bảng Chỗ lệch, hàng cuối). Phiếu nối lúc đó là P-B47 đã đóng và ghi gộp ở «Không làm»; P-E30 (còn «cho») không nhắc #73 hay F7. Vì vậy ghi ở đây để không rơi mất.

### HD-164 · 🟠 · Hộp Gộp không cho chọn khi hai hồ sơ có trường khác nhau

- **Thiết kế** F7 mục 3, khối «Trường», và F7 dòng 200: giống nhau thì giữ một, một bên có thì bổ sung, mâu thuẫn thì tác giả chọn A, B hoặc cả hai. Đặc tả 09 WIKI-15 xếp việc này vào mức Cơ bản.
- **App** Hộp chỉ có câu «Hồ sơ giữ lại nhận tên, bí danh, trường và mọi chỗ đang trỏ tới hồ sơ kia» và dòng «Sẽ chuyển 3 bí danh, 7 liên kết, 2 quan hệ». Không kể trường nào, không có gì để chọn (`MergeDialog.svelte:105–118`).
- **Khi nối kho thật** Đọc mã lõi, chưa chạy thử: `merge_profiles_with_hooks` (`m02_wiki/lifecycle.rs`) chỉ chuyển các giá trị trỏ tới hồ sơ; trường của chính hồ sơ bị gộp ở lại hồ sơ đó, `field_choices` luôn ghi `{}`. Trang hồ sơ đọc trường theo đúng một `profile_id` (`read_model.rs:393–402`). Nếu đúng vậy, sau khi gộp, tuổi hay nghề ghi ở hồ sơ kia không hiện ở hồ sơ giữ lại, trái với câu trong hộp.
- **Chưa phiếu nào nhận** P-M57 ghi «chọn trường mâu thuẫn của Wiki» ở Không làm; P-K09 chỉ lo bài viết; P-E30 không nhắc trường.
- **Đề xuất** TL kiểm lại phần lõi, rồi giao một phiếu làm trường (lõi và bảng chọn) trước hoặc cùng P-E30. Nếu P-E30 ra trước thì bỏ chữ «trường» khỏi câu và báo số trường sẽ không chuyển.
- **Phiếu đã dựng** P-B67.

### HD-165 · 🟠 · Hộp Gộp không nói hồ sơ nào được giữ lại

- **Thiết kế** F7 mục 3, «Đích gộp»: hai hồ sơ nằm cạnh nhau, một bên ghi «Đích · giữ ID», bên kia «Bị gộp · thành bí danh».
- **App** Tiêu đề «Gộp với hồ sơ khác», ô chọn ghi «Gộp vào đây: Ông lái đò», nút «Gộp hai hồ sơ». Tên hồ sơ giữ lại chỉ có ở đường dẫn chữ 12 px. «Gộp vào đây: Ông lái đò» dễ đọc thành Ông lái đò là nơi nhận, trong khi app làm ngược lại: thông báo sau đó là «Đã gộp «Ông lái đò» vào «Ông Sáu»». Câu nói rõ chiều chỉ hiện khi hai hồ sơ ít giống nhau. Nhãn này không có trong bản sao thiết kế (`vi.json:39`).
- **Hại** Tác giả biết mình gộp nhầm chiều khi đã gộp xong.
- **Đề xuất** Nhãn ô: «Hồ sơ sẽ gộp vào «Ông Sáu»». Thêm một dòng dưới ô: «Giữ «Ông Sáu». «Ông lái đò» thành bí danh.»
- **Phiếu đã dựng** P-B67; nên ghi vào P-E30.

### HD-166 · 🟠 · Không đổi được bên giữ lại

- **Thiết kế** A1.2 #73 và F7 dòng 199: mặc định giữ hồ sơ có nhiều trường và liên kết hơn, có nút «⇄ Đổi đích».
- **App** Hồ sơ đang mở luôn là bên giữ. Mở từ «Ông lái đò» (9 chỗ dùng) rồi chọn «Ông Sáu» (30 chỗ dùng): app dồn 12 liên kết, 8 mệnh đề, 6 quan hệ, 4 bản ghi vào hồ sơ nhỏ. Không có nút đổi, cũng không nhắc bên kia nhiều hơn. Muốn đổi chiều phải hủy, mở hồ sơ kia, làm lại.
- **Đề xuất** Thêm «Đổi bên giữ lại» và mặc định theo #73 vào Hợp đồng của P-E30. Lõi đã nhận nguồn và đích riêng.
- **Phiếu đã dựng** P-B67.

### HD-167 · 🟠 · Không có độ khớp và căn cứ; chưa phiếu nào tính

- **Thiết kế** F7 mục 3, «Độ khớp», và F7 dòng 197, 198: năm phần cộng thành 100 điểm, mỗi phần một căn cứ, ví dụ «cùng có mặt ở 3 cảnh: Ch.4, Ch.7, Ch.15». Dưới 40 điểm thì cảnh báo nêu lý do và hỏi lần hai.
- **App** Một câu nhận xét viết sẵn trong dữ liệu mẫu; điểm 82 và 24 gõ tay ở `sample.ts`, không hiện ra. Hỏi lần hai chỉ nói «Hai hồ sơ ít giống nhau», không nói vì sao.
- **Khi nối kho thật** Lõi chưa tính điểm; P-M57 ghi «điểm độ khớp» ở Không làm, P-E30 không nhắc. Không có điểm thì dấu «có thể trùng» và bước hỏi lần hai đều không có gì để dựa vào.
- **Đề xuất** TL chọn: một phiếu lõi tính điểm; hoặc bản đầu chỉ nêu hai dấu hiệu chắc chắn (có quan hệ với nhau, cùng có mặt ở một cảnh) và dùng chúng để hỏi lần hai.
- **Phiếu đã dựng** P-B67.

### HD-168 · 🟡 · Không xem được hồ sơ bị gộp đang dùng ở đâu

- **Thiết kế** F7 mục 3, «Hồ sơ bị gộp đang được dùng ở», và dòng 201: liệt kê theo loại, có số Chương và kết quả sau khi gộp.
- **App** Chỉ có số đếm trên một dòng. Hộp Lưu trữ ngay bên cạnh mở được từng nhóm để xem vị trí.
- **Đề xuất** P-E30 đã nhận số theo mô-đun và danh sách cần đối chiếu. Thêm cho hộp Gộp danh sách nhóm mở được, dùng lại `PlaceGroups.svelte`.
- **Phiếu đã dựng** P-B67.

### HD-169 · 🟡 · Hồ sơ đang ở Lưu trữ vẫn đổi tên, gộp được, và không có Khôi phục · nên sửa thiết kế

- **Thiết kế** A20 mục 2 chỉ làm mờ «Lưu trữ…» khi hồ sơ đã lưu trữ; Đổi tên và Gộp vẫn bấm được. A20 dòng 383: mục mờ phải kèm lý do.
- **App** Làm đúng bảng: lưu trữ «Ông Sáu» xong vẫn đổi tên và gộp «Ông lái đò» vào được. «Lưu trữ…» mờ mà không nói vì sao. Muốn lấy lại hồ sơ phải sang trang Lưu trữ.
- **Vì sao sửa thiết kế** Lõi từ chối sửa hồ sơ đang ở Lưu trữ, và trang hồ sơ thật của P-E05 chỉ để «Khôi phục» (P-E05 dòng 48, 115). Cách của P-E05 hợp lý hơn.
- **Đề xuất** Sửa A20 mục 2 theo P-E05: đang ở Lưu trữ thì ⋯ chỉ còn «Khôi phục». P-E30 ẩn Gộp ở trạng thái này.
- **Phiếu đã dựng** P-B67, P-E05.

## Lưu ý cho P-E30

P-E30 ghi «Chuyển màn mẫu sang `register.ts`». Màn mẫu là một trang hồ sơ riêng, có Đổi tên và Lưu trữ của nó; trang hồ sơ thật ở `wiki-browse` nay đã có hai lệnh này (P-E05), và P-F21 cũng sửa hộp đổi tên ở `wiki-browse`. Chuyển cả màn thì cùng một hồ sơ có hai trang. Nên chỉ đưa hộp Gộp và thẻ «Đang được dùng» sang trang hồ sơ thật.

## Đã khớp

- **Trang:** thứ tự đường dẫn, dải Lưu trữ, tên 30 px, «Đổi tên…», ⋯, ba thẻ tỉ lệ 1,2 : 1 : 1 cách nhau 12 px; ô hình 52 px; lề 32 px.
- **Menu ⋯:** đúng bốn lệnh, đúng thứ tự, vạch ngăn trước Lưu trữ.
- **Đổi tên:** hai ô chọn đúng mặc định; bật thay chữ thì hiện 12 vị trí theo Quyển, mở được từng nhóm; tên trống hoặc không đổi thì nút mờ; Enter lưu.
- **Lưu trữ:** bốn nhóm 12, 8, 6, 4 và câu «30 chỗ vẫn trỏ tới»; hồ sơ chưa dùng ở đâu thì lưu trữ ngay, có Hoàn tác.
- **Gộp bị chặn:** khác Truyện và khác loại đều nêu lý do, nút mờ.
- **Dữ liệu đổi giữa chừng:** nút chính khóa, «Xem trước lại» cập nhật số (30 thành 31), con trỏ về Hủy.
- **Hoàn tác** ở cả ba lệnh trả đúng tên, bí danh, số chỗ dùng.
- **Hoàn tác gộp bị từ chối:** đúng câu; «Xem chỗ đã sửa» mở nhóm và đưa con trỏ tới.
- **Phím:** Tab đi vòng trong hộp; mũi tên, End, Esc trong menu; đóng hộp thì con trỏ về đúng nút đã mở; gộp xong về tên hồ sơ.
- **Hộp** rộng 560 px. Không cuộn ngang ở 1.100 px kể cả tên 319 ký tự. Cửa sổ cao 480 px vẫn thấy nút.
- **Tình huống:** lần đầu, đang tải, chỉ đọc, kho bận và Thử lại, kho khóa, Wiki tắt đều có câu và nút đúng.
- **Nợ hình** P-B67 (#653): đã xem trang, ba hộp, dải Hoàn tác bị từ chối, dải đã lưu trữ, nhóm mở ra ở Sáng và Tối trên Chromium; ngoài các mục trên thì khớp. Ba chủ đề kia, Tương phản cao và WebView2 chưa xem.
- **Đã chốt khác thiết kế, không ghi** (P-B67, Chỗ lệch): 12 vị trí thay vì 30; không «Đổi tên từ mốc»; tiêu đề hộp đứng trên đường dẫn; menu không biểu tượng; câu của dải chỉ đọc.
- **Đã có phiếu, không ghi:**
  - Đang đếm chỗ dùng mà nút Gộp vẫn sáng: P-E30, ca 9. Lượt này thấy lại.
  - Dải «đã đổi», «đang bận» nằm cuối phần cuộn: P-E30.
  - Hộp Đổi tên mở vào nút Hủy: hộp thật của P-E05 đã mở vào ô tên.
- **Số đo của thành phần chung, không ghi mục** (theo cách TL trả lời HD-121): tiêu đề hộp 15 px so với 18 px; ô nhập cao 32 px so với 36 px; mũi tên của ô chọn đứng sát chữ thay vì ở mép phải.

## Mục cũ của màn này

Không có, đây là lần soát đầu.
