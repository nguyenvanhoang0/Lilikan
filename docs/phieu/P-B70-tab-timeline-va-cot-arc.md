# P-B70 · Tab Timeline và cột Arc

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) (tab Timeline)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): Arc là danh sách thành viên, xóa Arc là đưa vào Lưu trữ. Sửa 23/12 (TL) theo mô phỏng #628, chủ dự án đồng ý 10:05. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: cách xếp Arc. Sửa 24/12 (TL) theo mô phỏng #735, chủ dự án đồng ý 14:18: «Sửa Arc» theo danh sách thành viên, một Arc được tô, vị trí của cảnh khi xếp Arc, bấm bản đồ, số dòng HTML. Sửa 24/12 (TL) theo mô phỏng #775, chủ dự án đồng ý 24/12 22:13: mở Timeline độc lập bằng `?timeline=`, Arc nào còn khi lọc Quyển, ô nào bắt buộc khi tạo Arc, giữ loại cảnh khi sửa.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #775 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B70`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 9–84 | 9–84 | 431 |
| 3 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | Tình huống chung | 215–246 | 395 |
| 4 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | 9 · Bảng tương tác | 285–298 | 219 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 54–79 | 54–79 | 107 |
| 6 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 25–52 | 25–52 | 126 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 26–50 | 26–50 | 108 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/arc.rs` | dòng 12–35 | 12–35 | 77 |
| 9 | `docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` | dòng 520–526 | 520–526 | 134 |
| 10 | `docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` | dòng 552–568 | 552–568 | 526 |
| 11 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 212–242 | 212–242 | 124 |

## Mục tiêu

Mở tab Timeline của «Mùa gió chướng», tác giả thấy các Chương xếp theo Quyển và tám cảnh dự kiến: sáu cảnh nằm sau các Chương của Quyển 2, hai cảnh ở nhóm Chưa phân bổ cuối trang. Thêm cảnh «Trả lại lá thư», sửa tên một cảnh, rồi mở ⋯ › Arc…, tạo Arc «Chờ con nước lớn» từ Chương 12 tới 14: ba Chương đó được tô theo Arc.

## Phạm vi sửa

`app/src/lib/features/timeline/` (mới), `app/tests/timeline.spec.js` (mới), `docs/phat-trien/no-hinh/P-B70.md` (mới). Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` (mục 1) và `docs/thiet-ke/bang/A0-Trang-tong.dc.html` (tab Timeline). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

- **A25 mục 1 là gốc cây khối** (dòng 396–442 của tệp HTML, hành vi ở 508–591, tìm theo `S_t`; số dòng tính lại 24/12). A0 vẽ một cây khác; chỉ lấy ở A0 viền đứt của cảnh dự kiến và chỗ của Timeline trong dải tab.
- **Cột Arc:** CSS vẽ 320 px (dòng 302), đặc tả của bảng ghi 300 px. Dùng **300 px** như phiếu, viết bằng `calc(var(--space-6) * 9 + var(--space-3))`; ghi vào «Chỗ lệch bản sao».

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `timeline` (`tab`), nhận `?timeline=<id>`: [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md) mở màn này cho mọi Timeline (`onopentimeline`). Thiếu tham số thì Timeline của Truyện. **Timeline độc lập** chỉ có nhóm Chưa phân bổ, dòng vị trí ghi «Độc lập», ẩn Bản đồ Chương, dropdown Quyển và Từ, Đến; cột Arc ghi «Arc dùng chung cho các Timeline độc lập». ID lạ: «Không tìm thấy Timeline này.» Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `timeline.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu. Hình dữ liệu bám `TimelineView` của lõi (`view.rs`).
- **Bộ mẫu còn thiếu**, `sample.ts` thêm: «Quyển 1» và các Chương để có tới Chương 14 ở hai Quyển; 500 Chương cho `many`.
- **Danh sách** theo thứ tự kể của lõi: các Chương giữ thứ tự toàn Truyện, Chương ngoài Quyển đứng đúng chỗ của nó; các Chương liền nhau cùng Quyển chung một tiêu đề Quyển. Cảnh dự kiến của một Quyển nằm sau Chương cuối của Quyển đó. Tiếp theo là Quyển chưa có Chương, cuối cùng là nhóm «Chưa phân bổ». Cảnh dự kiến không nằm trong Chương nào. Số Chương do `sample.ts` tính vì `TimelineView` của lõi chưa trả số; phiếu nối lệnh phải lấy thêm. Tên Chương là chữ, không phải nút. Cảnh dự kiến viền đứt, có chữ «Dự kiến». Bản đồ Chương thu sẵn, bấm mới mở; bấm một ô thì cuộn danh sách tới Chương đó và đưa focus theo; vùng dạng canvas kéo được hai chiều.
- **Cảnh dự kiến:** thêm, «Sửa cảnh…», «Xóa cảnh…» (vào Lưu trữ, có Hoàn tác) từ ⋯, chuột phải và Shift+F10.
  - Nút «Cảnh dự kiến» và «Sửa cảnh…» mở cùng một hộp chỉ có **Tên** (bắt buộc) và **Tóm tắt**. Cảnh mới vào cuối nhóm Chưa phân bổ. Sửa Tên, Tóm tắt thì **giữ nguyên loại cảnh**: hàm lưu nhận cả ba trường, vì lõi ghi đè cả ba. Tương tự, sửa tên Arc giữ nguyên màu dù màn không hiện màu. Bản sao chỉ có hộp chữ giữ chỗ và tự đưa cảnh vào Chương 12: ghi lệch.
- **Cột Arc** 300 px: phạm vi Cả Truyện hoặc một Quyển, tìm, tạo, sửa, xóa. Arc xếp theo vị trí kể của thành viên đầu tiên, rồi theo tên (thứ tự chữ tiếng Việt); Arc chưa có thành viên, hoặc mọi thành viên đang Lưu trữ, ở cuối. Vị trí của cảnh dự kiến là chỗ cảnh đang hiện trong danh sách: sau Chương cuối của Quyển; Chưa phân bổ thì cuối, vẫn trước Arc trống. Luôn xếp theo cả Truyện, kể cả khi đang lọc một Quyển, để đổi phạm vi không làm danh sách nhảy chỗ. Giao diện tự xếp, vì lõi trả theo ID. **Lọc theo một Quyển** thì còn Arc có ít nhất một thành viên đang dùng thuộc Quyển đó (cảnh dự kiến tính theo Quyển của nó), như [P-M49](P-M49-luu-tru-arc.md); tạo Arc không thuộc Quyển đang lọc thì phạm vi về Cả Truyện để thấy Arc mới. Tạo Arc: tên, Từ Chương, Đến Chương; chỉ **Tên** bắt buộc, hai ô kia để trống được, điền một ô thì ô kia lấy theo; Đến trước Từ (so theo vị trí kể, không theo số Chương, vì có Chương không số) thì báo tại ô «Chương cuối phải ở sau hoặc trùng Chương đầu.», giữ nguyên hai lựa chọn; bản sao tự đổi mà không báo, ghi lệch.
- **Sửa Arc…** là hộp có tên và **danh sách thành viên**, mỗi dòng có nút gỡ, thêm mục «Thêm dãy Chương» với Từ, Đến để trống. Lưu mà không chạm dãy thì thành viên giữ nguyên. Không điền sẵn Từ, Đến: Arc có thể rời rạc hay chỉ gồm cảnh (mẫu «Lá thư cha để lại»), lưu lại cả dãy sẽ kéo Chương chèn giữa vào Arc. Bản sao dùng chung một hộp cho Tạo và Sửa, ghi lệch.
- **Hàm lưu Arc** nhận tên cùng danh sách thêm và gỡ trong một lần gọi. Lõi có lệnh riêng cho từng thành viên; ghi vào Bàn giao việc báo khi dở giữa chừng.
- **Tô theo Arc:** mỗi lần tô **một** Arc đang chọn, bằng màu nhấn của chủ đề kèm chữ, không ghi màu của Arc. Tô Chương là thành viên và cảnh đã là thành viên; màn này chưa có lối thêm cảnh vào Arc. Cảnh dự kiến không tự được tô theo Chương.
- **Arc là danh sách thành viên** (Chương hoặc cảnh), như lõi. «Từ, Đến» chỉ là cách thêm nhanh một dãy: lúc lưu, mọi Chương trong dãy thành thành viên. Chương chèn vào giữa sau đó **không** tự vào Arc. Ví dụ: Arc gồm Chương 12–14, thêm Chương mới sau Chương 12 thì Arc vẫn ba Chương.
- **Xóa Arc… là đưa vào Lưu trữ**, có Hoàn tác. «Xóa cảnh…», «Xóa Arc…» vẫn hỏi trước như bản sao, hộp chỉ nêu điều màn này biết: «Arc vào Lưu trữ. Chương và cảnh giữ nguyên.» và số Chương thuộc Arc; hai số của mô-đun khác ghi lệch. Phiếu này dùng dữ liệu mẫu; lõi làm ở [P-M49](P-M49-luu-tru-arc.md).
- **Chưa hiện:** Lịch…, Gắn thời gian…, kiểu xem Ngang và Làn, dấu Thiếu giờ: cần mô-đun Lịch của đợt 4. Ẩn thêm dropdown «Xem» (mới có một kiểu xem) và «Bộ công cụ của Truyện…» (chưa có màn để mở); ghi vào «Chỗ lệch bản sao».
- **Tình huống** (`?state=`): `first`, `loading`, `read_only`, `off` (nút «Công cụ và kiểm tra» chỉ vẽ khi có hàm truyền vào), `many` (500 Chương). `read_only` dùng câu của `ViewStateNotice`, câu khác của bản sao thì ghi lệch. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề (có `sang`, P-B90); chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; thời gian thế giới.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu.
- [x] Chương của hai Quyển xen kẽ: thứ tự Chương đúng thứ tự kể, cảnh dự kiến mỗi Quyển chỉ hiện một lần.
- [x] Arc đi qua hai Quyển hiện đủ khi xem Cả Truyện, và phần thuộc Quyển khi lọc theo Quyển.
- [x] Xóa Arc: Chương và cảnh giữ nguyên; Hoàn tác trả Arc với đủ thành viên cũ, đúng chỗ theo cách xếp trên.
- [x] Chèn Chương vào giữa dãy của Arc: Arc không thêm thành viên.
- [x] Sửa tên Arc chỉ có ba cảnh, và Arc có Chương 12, 14: thành viên không đổi. Gỡ một thành viên rồi lưu: chỉ thành viên đó rời Arc.
- [x] Arc bắt đầu ở Chương 12, 3, 13, Arc gồm một cảnh dự kiến của Quyển 2, Arc chỉ có cảnh Chưa phân bổ, và Arc trống: xếp thành 3, 12, 13, cảnh Quyển 2, cảnh Chưa phân bổ, trống; lọc theo Quyển 2 còn đúng 12, 13, cảnh Quyển 2, theo thứ tự đó.
- [x] Đang lọc Quyển 2, tạo Arc trống: phạm vi về Cả Truyện, Arc mới trong tầm nhìn.
- [x] Sửa tên cảnh có loại: loại còn nguyên.
- [x] Từ danh sách Timeline mở «Lịch sử vùng sông nước»: đúng Timeline đó, không có Bản đồ Chương; ID lạ: câu không tìm thấy.
- [x] Truyện chưa có Chương vẫn thêm được cảnh dự kiến.
- [x] Đến Chương 11, Từ Chương 12: báo tại ô, không lưu, hai ô giữ nguyên.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: cột Arc 300 px; màn lúc mở không quá 20 điều khiển (đếm trong `[data-feature-frame="tab"]`, không tính thanh công cụ thử của khung), bản đồ Chương thu; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #796, duyệt vòng 2 Đạt, CI xanh ở `4c8c33a`, gộp `71941c4` 25/12) (PR #796, duyệt vòng 2 Đạt, CI xanh ở `4c8c33a`, gộp `71941c4` 25/12)
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Tạo cảnh từ vùng chọn, cột Timeline ([P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md)); lịch và giờ; Wiki × Timeline; Arc chồng nhiều tầng trên bản đồ; hộp Chi tiết Cảnh đầy đủ (A3 F15); dời cảnh giữa các nhóm. Nối lệnh thật (phiếu nối sau [P-B48](P-B48-noi-timeline-canh.md), dự kiến).

## Bàn giao

- **Trạng thái:** đã sửa góp ý vòng 1, chờ duyệt vòng 2, PR #796. Đã đọc 11/11. Đọc thêm: báo cáo mô phỏng #775; A25 dòng 270–442 (cây khối, kích thước); `scene-forms/` (khuôn, ID các Timeline của P-B71); kiểu `Tl*` đã sinh ở #765; `MenuList.svelte`, `modal.ts` (ca đỏ về focus trỏ vào). Bản sao thiết kế: canvas `1798042426-8033`.
- **Đã làm:** `#/p/timeline`. Tham số `?timeline=<id>`, `?state=`, `?case=interleaved` (hai Quyển xen kẽ). Quy tắc ở hàm thuần `timeline.ts`; `book.ts`, `sample.ts` là sổ mẫu.
- **Kiểm:** `timeline.test.js` 12 ca, `timeline.spec.js` 23 ca. Màn mới nên trên mã cũ mọi ca đều đỏ vì chưa có màn. Ca thử bắt được hai lỗi thật khi làm: đóng hộp bằng Esc làm mất focus; kéo bản đồ xong thì Enter không tới Chương. Chèn Chương vào giữa dãy chỉ kiểm ở hàm thuần, vì màn không có lối chèn. Kết quả bộ đầy đủ ở thân PR. Chờ Người kiểm xem hình trên Windows.
- **Sửa vòng 1:** Arc vừa lưu luôn còn trong cột: chữ đang tìm bị xóa khi tên mới không khớp, giống cách phạm vi Quyển đã làm; focus về ⋯ của Arc đó. Một quy tắc ở `saveArc` cho cả tạo và sửa, nên bấm «Arc» rồi Hủy không còn làm mất chữ đang tìm. Sáu chỗ lệch hình: năm chỗ sửa theo bản sao (hộp hỏi lại đỏ và focus «Hủy»; đường kẻ trên «Xóa …»; nút ⋯ và nút đóng cột không viền; cột nhãn và hai ô rộng bằng nhau ở hộp Arc; tiêu đề 28 px, chữ «đang viết»), icon trong menu ghi lệch ở bảng dưới. Sáu ca mới ở `timeline.spec.js` đều đỏ trên mã vòng 1 (`playwright test timeline.spec.js -g "saved arc stays|renaming away|canvas details"`: 6 failed), nay đạt; tệp có 29 ca.
- **Ngoài Phạm vi sửa:** đăng ký màn này làm đổi hai màn đã gộp, đúng như mã của chúng ghi chờ P-B70. `StudioSample.svelte`: tab giữ chỗ chỉ hiện khi chưa có màn này, nếu không «Tab mới» có hai mục Timeline. Chưa xóa hẳn tab giữ chỗ (cùng `SampleTimeline.svelte`) vì làm lệch dòng 22–49 mà Mục lục đọc của P-B86 trỏ tới; TL xóa cùng lúc cập nhật mục lục đó. `scene-forms.spec.js`: hai ca đổi từ «tô dòng» sang «mở đúng Timeline». `feature-views.spec.js`: tải trước máy chủ dò, vì lần tải đầu quá 5 giây trên CI Windows.
- **Cho phiếu nối lệnh:** bỏ `book.ts`, `sample.ts`. `TlViewGetRes` chưa trả số Chương. `onsavearc` gửi tên, màu, phần thêm và phần gỡ trong một lần, còn lõi có lệnh riêng cho từng thành viên: Arc mới ba Chương là bốn lệnh, nên phải báo khi dở giữa chừng. Arc của Timeline độc lập có thể có thành viên ở Timeline khác; màn chỉ gửi phần thêm, gỡ nên không đụng tới chúng.
- **Hạn chế của mẫu:** Timeline vừa tạo ở danh sách P-B71 mở ra «Không tìm thấy Timeline này.», vì hai màn giữ hai bộ mẫu riêng.
- **Còn lại:** trong tab của Soạn thảo, cột Arc cao hơn khung khoảng 90 px, vì cột tính chiều cao theo cửa sổ; cuộn trang thì tới được cuối cột.
- **Phiên bản thiết kế:** `main` đã lên bản `1798123671-83e7` sau khi dựng; người duyệt vòng 1 đã đối chiếu, A25 mục 1 không đổi.
- **Câu mới cần TL xem:** «Ngoài Quyển», «Thuộc Arc …», «Chưa có thành viên ở Timeline này», «Chọn một Arc để xem các cảnh thuộc chặng.», các thông báo `timeline.toast.*`.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức và ngữ cảnh.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Cột Arc | CSS 320 px | 300 px | Phiếu, đặc tả của bảng |
| «Xem», Lịch…, Gắn thời gian…, Thiếu giờ, Bộ công cụ của Truyện…, dải Mức Cơ bản | Có | Không có | Hợp đồng: chưa có Lịch, chưa có màn để mở |
| Dòng cảnh | Viền liền, dòng phụ là giờ | Viền đứt, chữ «Dự kiến», dòng phụ là tóm tắt | A0 và Hợp đồng; chưa có giờ |
| Cảnh trong danh sách | Nằm dưới từng Chương | Sau Chương cuối của Quyển; có tiêu đề Quyển | Hợp đồng |
| Thêm cảnh | Tự thêm vào Chương 12 | Hộp Tên, Tóm tắt; vào Chưa phân bổ | Hợp đồng |
| Phạm vi của cột Arc | Hai nút đoạn | Dropdown | Hợp đồng; số Quyển không cố định |
| Hộp Arc | Chung cho Tạo và Sửa, điền sẵn dãy, tự đổi Đến | Sửa có danh sách thành viên; dãy để trống; báo tại ô | Hợp đồng |
| Hộp xóa | Nêu số của mô-đun khác | Chỉ số Chương thuộc Arc | Hợp đồng |
| Hộp thoại | 520 px, đường dẫn trên tiêu đề | 480 px, 420 px (hộp hỏi lại), không có đường dẫn | `Dialog` dùng chung |
| Câu chỉ đọc | «…Bạn vẫn có thể xem cảnh và mốc.» | Câu của `ViewStateNotice` | Hợp đồng |
| Ô tìm Arc | Có kính lúp | Không có | Chưa có thành phần chung |
| Menu của Timeline, cảnh, Arc | Có icon ở một số mục | Chỉ có chữ | Menu dùng chung chưa có chỗ cho icon |
| Ô chọn Chương ở hộp Arc | Trong ô chỉ có giá trị | Trong ô lặp lại nhãn | `Dropdown` dùng chung, như hộp dời Chương |
| Bản đồ Chương | Tự xuống dòng | Tối đa 40 ô một hàng, cuộn và kéo hai chiều | Hợp đồng |
| Trạng thái rỗng | Khung viền đứt | Không khung | `EmptyState` dùng chung |
| «Arc này đang ở Lưu trữ.» | Có | Không có | Màn chỉ liệt kê Arc đang dùng |

**Câu hỏi cho TL**

1. Đóng cột Arc thì danh sách có còn tô theo Arc đang chọn không? Đang làm: thôi tô, mở lại cột thì tô tiếp, vì chỉ trong cột mới bỏ chọn được.
   **Chủ dự án chốt 25/12 08:47:** giữ như vậy, đóng cột thì thôi tô, mở lại thì tô tiếp.
2. (Đã trả lời ở vòng 1) Đang lọc một Quyển thì chỉ tô phần thuộc Quyển đó, theo Nghiệm thu.
