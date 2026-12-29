# Đối chiếu giao diện · Thư viện: kệ Truyện · 29/12/2026 17:10 (UTC+07:00)

- **Main** 98c421a134ca0fb4bbcd2d702ce7580dc5fd1097
- **Chuẩn dùng** theo bản sao: B1, A0, A20, A26, A1.1 §6, A1.2, Trang-thai §1. Canvas gốc không đọc được từ phiên này.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với dữ liệu mẫu:
  - Cỡ và chủ đề: 1440 × 900 và 1100 × 900, sáng và tối; đo thêm ở 1440 × 600 và 1920 × 900.
  - Tình huống: 25 Truyện, kho rỗng, lỗi đọc (`db.busy`, `vault.locked`), chỉ đọc, đang tải lần đầu, đang tải và lỗi khi sang trang 2, chỉ danh sách bản thảo lỗi.
  - Đã mở: ô «Mỗi trang», bước 1 của hộp «Đưa vào Truyện», cả năm tab dưới Kệ (chỉ xem dải tab, nội dung từng tab là màn khác).
  - Bàn phím: Tab hết trang, mũi tên ở dải tab, Enter ở phân trang, Esc ở ô chọn và hộp, Ctrl+N.
- **Chưa xem** Windows/WebView2, Tương phản cao, bốn chủ đề còn lại, bìa có ảnh thật (mẫu không có ảnh), bước 2 của hộp «Đưa vào Truyện».
- **Tóm tắt** Lệch đáng sửa nhất: thẻ Kệ chỉ có tên, và Kệ không có chỗ tìm hay sắp xếp Truyện; cả hai chưa có phiếu nhận. 🔴 0 · 🟠 8 · 🟡 4.

## Sai lệch

Số dòng của app theo `app/src/lib/features/library/LibraryPage.svelte` nếu không ghi tệp khác.

### HD-01 · 🟠 · Thẻ Kệ chỉ có tên Truyện

- **Thiết kế** B1 (HTML dòng 167–169), A0 (HTML dòng 1682, 5285–5287): tên nằm trên bìa; dưới bìa có số Quyển và Chương, thanh tiến độ, lần sửa cuối («Sửa hôm nay · Chương 12»).
- **App** Dòng 317: dưới bìa chỉ có tên, 16 px. Truyện chưa có ảnh thì mọi bìa là cùng một ô phẳng `rgb(227, 234, 228)`, 145 × 218 px. Tên không giới hạn số dòng: một tên dài kéo cả hàng cao 368 px, hàng không có tên dài cao khoảng 287 px.
- **Cách thấy lại** `#/library`, 1440 × 900, nhìn hai hàng đầu.
- **Đề xuất** Mở phiếu riêng như TL đã ghi ở P-E15 («phiếu riêng, B10-Q3»); tìm trong `docs/phieu/` chưa thấy phiếu đó. Lần sửa cuối làm được ngay vì `Story` đã có `updated_utc_ms`; số Quyển, Chương cần lõi trả thêm. Bìa phẳng mặc định đã chốt ở P-B20, P-B58 nên không tính là lệch.
- **Phiếu đã dựng** P-B20, P-B03. P-E15 (chưa làm) chỉ sửa viền và bóng khi rê.

### HD-02 · 🟠 · Không tìm, sắp xếp hay lọc được Truyện

- **Thiết kế** B1 (HTML dòng 165) và A0 (HTML dòng 1681): nút «Danh sách có lọc ›» ở đầu khu Truyện. A1.2 #31: mở danh sách đầy đủ có tìm, sắp xếp, lọc. A0 (HTML dòng 4867): Sửa gần nhất, Tên A–Z, Tạo mới nhất.
- **App** Đầu khu chỉ có «Truyện · 25». Tìm một Truyện thì phải lật từng trang. `library-adapter.ts:253` luôn gửi `title_filter: null`, trong khi lõi đã nhận `title_filter` và `sort` theo tên, ngày tạo (`n2_library/story.rs`, `LibShelfListReq`).
- **Cách thấy lại** `#/library`; Truyện thứ 25 chỉ thấy ở trang 2.
- **Đề xuất** Mở phiếu cho «Danh sách có lọc». Bước nhỏ nhất: ô tìm theo tên và ô Sắp xếp ở đầu khu, dùng tham số lõi đã có. «Sửa gần nhất» lõi chưa có.
- **Phiếu đã dựng** P-B03, P-B10. Chưa thấy phiếu nào nhận phần này.

### HD-03 · 🟠 · Kho chỉ đọc: «Truyện mới» vẫn sáng, không có dải báo

- **Thiết kế** A1.1 §6 (bản chữ dòng 168): có dải «Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.»; nút ghi mờ đi; vẫn mở menu và đọc.
- **App** Dòng 240 và 370: «Truyện mới» không nhận trạng thái chỉ đọc, vẫn là nút chính màu đậm. Không có dải, chỉ có câu nhỏ cạnh «Tạo nháp». Bấm «Truyện mới» khi lõi từ chối thì lỗi mới hiện, nên màn có hai câu cho một chuyện: «chỉ để đọc» và «chỉ đọc». Ngược lại, ô «Mỗi trang» chỉ để xem thì bị khóa (dòng 333).
- **Cách thấy lại** `?vault=read-only#/library`. Cầu mẫu không tự từ chối: muốn thấy câu lỗi thì đặt `lilikanSample.faults` với `libStoryCreate`, `vault.read_only`.
- **Đề xuất** Khóa «Truyện mới» cùng điều kiện với «Tạo nháp»; thay câu cạnh nút bằng dải chung `loi.vault.read_only`. Cân nhắc mở khóa «Mỗi trang» nếu lựa chọn giữ được ngoài kho.
- **Phiếu đã dựng** P-B59 (khóa «Tạo nháp»), P-B03.

### HD-04 · 🟠 · Đầu trang: nút xuống hàng riêng, «Truyện mới» thành nút chính

- **Thiết kế** B1 (HTML dòng 155, 165): các nút nằm bên phải, cùng hàng với tiêu đề; nút chính là «Viết tiếp». «+ Tạo Truyện» là nút không viền ở đầu khu Truyện.
- **App** Dòng 232–240: hàng nút nằm dưới tiêu đề, sát trái (y 138, tiêu đề y 68). Nút chính là «Truyện mới». Ở 1440 × 900, Kệ bắt đầu ở y 310, thiết kế ở y 151 (app có thêm dòng nhắc sao lưu cao 58 px và dải khung 36 px). Tên nút khác thiết kế, và khác cả câu của chính app «Tạo Truyện trước rồi đưa bản thảo vào» (`vi.json:182`).
- **Cách thấy lại** `#/library`, đặt cạnh B1.
- **Đề xuất** Làm cùng P-E26 khi gắn «Viết tiếp» vào Thư viện: đưa nút lên hàng tiêu đề, «Viết tiếp» là nút chính, «+ Tạo Truyện» về đầu khu Truyện. P-B59 chỉ chốt «+ Tạo nháp» đứng trước «Truyện mới», không chốt nút chính và chỗ đặt.
- **Phiếu đã dựng** P-B03, P-B59. Thiếu «Viết tiếp» không tính là lệch vì P-E26 đã nhận.

### HD-05 · 🟠 · Thiếu menu ⋯ của Thư viện và nút «Bố cục Thư viện»

- **Thiết kế** B1 (HTML dòng 160, 165). A0 (HTML dòng 4974–4975): menu có Xây dựng thế giới, Nhập dự án, Phục hồi từ gói, Sao lưu toàn Thư viện, Chế độ xem. A1.2 #15: Nhập, Phục hồi, Sao lưu toàn Thư viện vào menu ⋯ cạnh «Tạo nháp».
- **App** Không có cả hai nút. Từ Thư viện, chỉ dòng nhắc sao lưu dẫn sang Cài đặt › Dữ liệu, và dòng đó ẩn được.
- **Cách thấy lại** `#/library`, đọc danh sách nút của trang.
- **Đề xuất** Thêm menu ⋯ với mục đã có đường tới (Sao lưu, Phục hồi ở Cài đặt › Dữ liệu); mục Nhập nối ở P-E28. P-E28 có ghi ảnh hưởng tới Thư viện nhưng không nêu menu này. «Xây dựng thế giới» và «Chế độ xem» chưa thấy phiếu nào nhận: TL quyết làm hay bỏ khỏi thiết kế.
- **Phiếu đã dựng** P-B03, P-B59.

### HD-06 · 🟠 · Tab Lưu trữ đứng trước Timeline

- **Thiết kế** A20, bảng «Ghép vào A0» (bản chữ dòng 326): «Nhóm Lưu trữ cuối, sau vạch ngăn». A0 (HTML dòng 5506) cũng nối Lưu trữ vào cuối hàng tab.
- **App** Thứ tự là Bản thảo, Wiki, Ý tưởng, Lưu trữ, Timeline; không có vạch ngăn. Nguồn: `order: 60` ở `features/archive/register.ts:10`, `order: 70` ở `features/scene-forms/register.ts:9`.
- **Cách thấy lại** `#/library`, cuộn xuống dải tab.
- **Đề xuất** Cho Lưu trữ số thứ tự lớn hơn Timeline, sửa ca thứ tự ở `feature-views.spec.js`, thêm vạch ngăn.
- **Phiếu đã dựng** P-E20, P-E01.

### HD-07 · 🟠 · Dải tab không dính đầu khi cuộn

- **Thiết kế** A0 (HTML dòng 728): `position: sticky`. A1.2 #31: «hàng tab dính đầu khi cuộn».
- **App** `app/src/lib/shell/LibraryGroups.svelte` và `ui/basic/Tabs.svelte` để `position: static`. Ở 1440 × 600, tab Wiki, cuộn hết trang thì dải ở y −86, ra khỏi màn; muốn đổi tab phải cuộn ngược.
- **Cách thấy lại** `#/library`, cửa sổ cao 600, chọn Wiki, lăn chuột tới cuối.
- **Đề xuất** Cho dải của Thư viện dính dưới dải khung. Làm sau hoặc cùng P-E18, vì phiếu đó đổi vùng cuộn và chưa kể dải này trong nghiệm thu.
- **Phiếu đã dựng** P-B62.

### HD-08 · 🟠 · Đang tải trang 2 mà vẫn hiện thẻ trang 1

- **Thiết kế** A1.1 §6 (bản chữ dòng 165): 3–5 hàng chờ, giữ tiêu đề và thanh công cụ, có `aria-busy`.
- **App** Khi giữ lệnh đọc trang 2, nhãn đã ghi «Trang 2 / 2» nhưng vẫn là 24 thẻ của trang 1; không có dấu đang tải, không có `aria-busy`. Lần tải đầu chỉ có tiêu đề và một dòng «Đang tải…», không có thanh công cụ. Nguồn: nhãn theo `page` (dòng 342–343), thẻ theo `shelf` cũ (chỉ thay ở dòng 264 khi chưa có gì).
- **Cách thấy lại** `lilikanSample.faults = [{ command: "libShelfList", callNumber: 2, hold: true }]`, bấm «Trang sau».
- **Đề xuất** Đặt `aria-busy` và làm mờ Kệ khi đang đọc trang mới, chỉ đổi nhãn khi thẻ đã đổi. Lần đầu thì vẽ thẻ chờ.
- **Phiếu đã dựng** P-B03.

### HD-09 · 🟡 · Tới trang đầu hoặc cuối thì mất focus

- **Thiết kế** Bảng không vẽ. Đối chiếu với cách app đã làm ở «Hiện thêm» (`DraftList.svelte`: nút biến mất thì đưa focus sang dòng mới).
- **App** Bấm «Trang sau» bằng Enter tới trang cuối, nút bị khóa và focus về `BODY`; «Trang trước» về trang 1 cũng vậy. Đọc trang 2 lỗi thì cũng mất focus. Ở trang giữa thì giữ đúng.
- **Cách thấy lại** `#/library`, Tab tới «Trang sau», Enter, xem `document.activeElement`.
- **Đề xuất** Khi nút vừa bấm bị khóa thì chuyển focus sang nút còn lại.
- **Phiếu đã dựng** P-B03.

### HD-10 · 🟡 · Kho bị khóa: có «Thử lại», không có «Mở lại kho»

- **Thiết kế** A1.1 §6 (bản chữ dòng 170): thay nội dung bằng «Kho đang bị một chương trình khác giữ.» và nút «Mở lại kho».
- **App** Hiện hộp «Không mở được trang này» chỉ có «Đóng»; đóng xong còn câu lỗi và «Thử lại» trên trang.
- **Cách thấy lại** `?sample=error&code=vault.locked#/library`, rồi Esc.
- **Đề xuất** Giữ hộp (P-B03 đã chốt lỗi mức hộp thoại), đổi nút của mã này thành «Mở lại kho». Chưa kiểm được kho thật có tới trạng thái này lúc đang mở Thư viện hay không.
- **Phiếu đã dựng** P-B03 (`LoadError.svelte`).

### HD-11 · 🟡 · Trang Kệ không đặt cỡ chữ thân

- **Thiết kế** Thân 14 px. B1: tên bản thảo 13,5 px đậm 500, dòng cao 45 px, có đường kẻ trên dòng đầu.
- **App** `.library` (dòng 406) không đặt cỡ nên lấy 16 px của trình duyệt, trong khi `--font-size-body` là 14 px. Bị ảnh hưởng: tên thẻ 16 px đậm 500, tên bản thảo 16 px đậm 600 (dòng cao 53 px), câu «Chưa có bản sao lưu.» và «Trang 1 / 2» 16 px. Dòng bản thảo đầu không có đường kẻ trên.
- **Cách thấy lại** `#/library`, đo `.card-title`, `[role=tabpanel] .name`, `.backup-notice p`.
- **Đề xuất** Đặt `--font-size-body` cho `.library`. Cùng nguyên nhân với dòng 12 của sổ nợ hình; P-E15 (chưa làm) nhận sửa ở trang Truyện, thêm Kệ vào cùng phiếu là gọn nhất.
- **Phiếu đã dựng** P-B03, P-B59.

### HD-12 · 🟡 · Nội dung dừng ở 1180 px, trống bên phải

- **Thiết kế** A0 (HTML dòng 213): `.lib` giãn hết vùng giữa, đệm ngang 36 px. B1 ở 1440 px: lưới rộng 1300 px, 7 cột.
- **App** `app/src/app/App.svelte:1540` giới hạn 1180 px và canh trái. Ở 1440 px: lưới 1116 px, 6 cột, trống 139 px bên phải (bên trái 32 px). Ở 1920 px: trống 619 px bên phải.
- **Cách thấy lại** `#/library` ở 1440 và 1920 px.
- **Đề xuất** Cho riêng Kệ dùng hết bề ngang, vì lưới thẻ hưởng lợi từ chỗ rộng. Nếu TL muốn giữ 1180 px cho mọi trang thì **nên sửa thiết kế**. Không tìm thấy chỗ chốt con số này cho Thư viện.
- **Phiếu đã dựng** P-B03.

## Đã khớp

- Lưới thẻ: cột tối thiểu 156 px, khoảng cách 18 px, bìa 2:3; 1100 px không cuộn ngang; chủ đề sáng và tối nhìn trên ảnh đều rõ chữ.
- Dải tab: nằm dưới Kệ, cao 44 px, đệm 14 px, cách 2 px, gạch chân màu nhấn; mũi tên đổi tab đúng.
- Bản thảo: câu dẫn, «Chưa thuộc Truyện», ngày sửa, lệnh «Đưa vào Truyện» đúng B1; Esc ở hộp trả focus về nút.
- Kho rỗng: hai dòng tiêu đề, câu giải thích và nút chính «Tạo nháp» đúng Trang-thai §1.
- Lỗi đọc `db.busy`: đúng câu, có «Thử lại»; danh sách bản thảo lỗi không che Kệ.
- Ctrl+N mở thẳng vùng viết; ô «Mỗi trang» có 12, 24, 48 và trả focus khi Esc.

**Nợ hình nay đã xem** (Chromium, sáng và tối; chưa thay cho lượt duyệt trên Windows):

- P-B59: màn kho trống và tab «Bản thảo» khớp ngoài chỗ lệch đã ghi; hàng nút lệch (HD-04); nút khóa khi chỉ đọc lệch (HD-03); cỡ chữ dòng lệch (HD-11).
- P-B62: hình dải tab khớp; thứ tự và dính đầu lệch (HD-06, HD-07).
- P-B61: dòng nhắc sao lưu có mặt, bản sao không có hình để so.
- P-B20 dòng 15 (viền, bóng khi rê thẻ): vẫn lệch như sổ, chờ P-E15.

**Không ghi là lệch vì đã chốt hoặc đã có phiếu:** tiêu đề trang 40 px (P-T22), bo góc và màu nút chung, biểu tượng và số đếm ở tab (P-B62), ✎ và nhãn «Nháp», «Ctrl+N» đứng cạnh nút (P-B59), «Viết tiếp» (P-E26), nút «Nhập dự án» ở kho trống (P-B59 ghi ở Chỗ lệch).

## Mục cũ của màn này

Không có: đây là lượt soát đầu.
