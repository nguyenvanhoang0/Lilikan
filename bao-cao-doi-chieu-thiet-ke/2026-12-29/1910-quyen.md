# Đối chiếu giao diện · Trang Quyển · 29/12/2026 19:10 (UTC+07:00)

- **Main** 70fc766c147ec8b7784c1c17a392c200b005fe70
- **Chuẩn dùng** theo bản sao: A21 §1 (bản mới nhất vẽ trang này), rồi A0 (trang Quyển), B3, A1.1 §6. Canvas gốc ở phiên bản `1798520565-0dc5`; phiên này chỉ xem được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu do phiên tự đặt (Quyển 1 có 6 Chương, Quyển 2 có 25 Chương và 2 bản thảo, 3 Chương ngoài Quyển):
  - Cỡ và chủ đề: 1440 × 900 và 1100 × 900, ở Sáng và Tối. Ngà, Đồng cỏ, Giấy ấm chỉ chụp ở 1440 px, không soi.
  - Tình huống: đủ dữ liệu, Quyển trống, Quyển chưa đặt tên, 520 Chương, đang tải, lỗi đọc Truyện, không tìm thấy Quyển, lỗi đọc bản thảo, lỗi đọc nhãn, lỗi tạo Chương, chỉ đọc.
  - Đã mở: ⋯ và chuột phải của dòng, menu nhãn, hộp Dời (hai bước, đã dời và hoàn tác), Lên, kéo thả, hộp Ảnh bìa, bước 1 của hộp Tạo Chương từ bản thảo, sửa tên Quyển.
  - Bàn phím: 15 lần Tab đầu; Enter, mũi tên, Esc ở menu nhãn; Shift+F10; F2; Esc ở ba hộp Dời, Ảnh bìa, Tạo Chương.
- **Chưa xem** Windows/WebView2; Tương phản cao; bìa có ảnh thật; bước 2 của hộp Tạo Chương; hộp Dời khi vị trí đã đổi và khi ghi lỗi; 24 Quyển (ô lọc); dòng phụ ghi giờ lưu. Bộ mẫu không có số tiếng của Chương.
- **Tóm tắt** Lệch đáng sửa nhất: trang Quyển không có «Viết tiếp», và không chỗ nào ghi đây là Quyển số mấy. 🔴 0 · 🟠 5 · 🟡 5.

## Sai lệch

Số dòng của app theo `app/src/lib/features/library/VolumePage.svelte` nếu không ghi tệp khác. P-E82, P-E83 nhận các lệch cùng loại ở trang Truyện, nhưng P-E82 chỉ chạm bìa của trang Quyển và P-E83 ghi trang Quyển ở «Ngoài miền».

### HD-24 · 🟠 · Không có «Viết tiếp», nút chính là «Chương mới»

- **Thiết kế** A21 §1 (HTML dòng 362) và B3 (HTML dòng 162): nút chính «Viết tiếp · Chương 12»; «+ Chương» và nút tạo bản thảo là nút phụ. A0 (HTML dòng 5482): Quyển trống thì nút ghi «Viết Chương đầu của Quyển». B3 (HTML dòng 174) còn tô nền dòng Chương đang viết.
- **App** Dòng 225–239: chỉ có «Chương mới» (nút chính) và «+ Bản thảo». Mở Chương 12 rồi quay lại: vẫn không có nút, dòng 12 không được đánh dấu. Tác giả phải tự tìm trong 25 dòng.
- **Cách thấy lại** Mở trang Quyển mẫu, đọc hàng nút; mở một Chương rồi bấm Lùi.
- **Đề xuất** Thêm trang Quyển vào P-E82, dùng chung nút. Điểm viết tiếp thuộc Quyển này thì mở đúng chỗ đó, không thì mở Chương sửa gần nhất của Quyển.
- **Phiếu đã dựng** P-B03, P-E02.

### HD-25 · 🟠 · Không chỗ nào trên trang ghi đây là Quyển số mấy

- **Thiết kế** A21 §1 (HTML dòng 360): dòng «Quyển 2 · Mùa gió chướng» trên tên Quyển. B3 (HTML dòng 157) và A0 (HTML dòng 5479) cũng có.
- **App** Dòng 215–224: chỉ có tên và số Chương. Số Quyển đã tính ở dòng 83–87 nhưng chỉ dùng trong hộp Ảnh bìa. Quyển chưa đặt tên thì tiêu đề là «Chưa đặt tên», cả trang không có chữ «Quyển 2»; hai Quyển chưa đặt tên nhìn như nhau. Màn mẫu đã có dòng này (`features/structure/VolumeStructure.svelte:74–79`) nhưng app thật không dùng màn đó.
- **Cách thấy lại** Đặt `title` của Quyển 2 là chuỗi rỗng, mở trang Quyển.
- **Đề xuất** Đưa dòng «Quyển 2 · Mùa gió chướng» lên trên tên, dùng lại khóa `structure.page.volume_of`.
- **Phiếu đã dựng** P-B03; P-B79 ghi đầu trang là «Phiếu khác».

### HD-26 · 🟠 · Không có hàng tab: bản thảo nằm dưới mọi Chương, không có Tiến độ

- **Thiết kế** A21 §1 (HTML dòng 363): ba tab «Chương 25», «Bản thảo 1», «Tiến độ 6/25». A0 (HTML dòng 5464–5476) thêm tab «Công cụ».
- **App** 0 tab. Khối Bản thảo đứng sau danh sách Chương: ở y 1.874 px khi có 25 Chương, y 28.109 px khi có 520 Chương. Đầu trang không cho biết Quyển có bản thảo. Không có lối tới Tiến độ, trong khi menu nhãn ghi «Đăng và tiến độ ở tab Tiến độ» (`features/structure/vi.json`, khóa `structure.stage.need_target`).
- **Cách thấy lại** Trang Quyển mẫu, cuộn tới cuối; bấm nhãn một Chương để thấy câu trên.
- **Đề xuất** Làm sau P-E83, dùng lại dải tab của phiếu đó: Chương, Bản thảo, Tiến độ. Tab Tiến độ mở trang Tiến độ với Quyển chọn sẵn (trang đó đã có bộ lọc Quyển). P-E32 đang thêm một lối vào Wiki ở trang Quyển, nên chốt chung một chỗ đặt.
- **Phiếu đã dựng** P-B59, P-E02; P-B79 ghi «Phiếu khác», chưa thấy phiếu đó.

### HD-27 · 🟠 · Kho chỉ đọc: không có dải báo, và câu duy nhất sắp mất

- **Thiết kế** A21 §1 (HTML dòng 364) và A1.1 §6: dải «Kho đang mở chỉ đọc…». P-B79 đã chốt dùng câu của `ViewStateNotice`.
- **App** «Chương mới», nút nhãn, Dời, Lên, Xuống đều mờ đúng, nhưng không nói vì sao. Chỉ có câu nhỏ cạnh «+ Bản thảo»: «Kho đang mở chỉ để đọc nên chưa tạo được bản thảo.» Câu đó nằm trong `NewDraftButton`, dùng chung với Thư viện; P-E74 thay câu này bằng dải ở Thư viện. Nếu bỏ câu trong nút dùng chung mà không thêm dải ở đây thì trang Quyển không còn lời giải thích nào.
- **Cách thấy lại** `?vault=read-only` trước `#/story/…/volume/…`.
- **Đề xuất** Đặt `ViewStateNotice` ở đầu trang Quyển, làm cùng lúc với việc bỏ câu cạnh nút (P-E74 hoặc P-E82, phiếu nào gộp trước).
- **Phiếu đã dựng** P-B59, P-E02.

### HD-28 · 🟠 · Quyển trống: hai câu «chưa có», không chỉ bước tiếp

- **Thiết kế** A0 (HTML dòng 5466): «Quyển chưa có Chương. Chương mới lấy số tiếp theo trong Truyện và mở trang viết ngay.» kèm nút «+ Chương». A1.1 §6: một câu, một lời giải thích, một nút.
- **App** «0 Chương», rồi «Quyển chưa có Chương nào.», rồi «Bản thảo · 0» và «Chưa có bản thảo nào.» Không nói Chương mới lấy số mấy. Câu đầu 12,5 px, câu sau 16 px. Đây là màn tác giả thấy khi mở một Quyển vừa tạo.
- **Cách thấy lại** Tạo Quyển mới, mở trang Quyển.
- **Đề xuất** Dùng câu của A0 trong khối Chương. Quyển không có bản thảo thì bỏ khối Bản thảo hoặc để ở tab (HD-26).
- **Phiếu đã dựng** P-B03, P-E02. P-E82 chỉ sửa Truyện trống.

### HD-29 · 🟡 · Đầu trang chỉ có số Chương, không có mô tả

- **Thiết kế** A21 §1 (HTML dòng 361): «25 Chương · 6 đã viết», số tiếng, số bản thảo, lần sửa cuối, xếp thành cột. B3 (HTML dòng 161) và A0 (HTML dòng 5481) có mô tả sửa tại chỗ.
- **App** Dòng 224: một dòng «25 Chương», 16 px. Phần chữ cao 122 px cạnh bìa 324 px, nên bên phải bìa trống 202 px. Trang đã đọc nhãn và giờ lưu của từng Chương (`ChapterStages.latest_saved_utc_ms`) nên tính được «đã viết» và «sửa lần cuối». Số tiếng và mô tả Quyển thì lõi chưa có (bảng `volumes` không có cột mô tả).
- **Cách thấy lại** Đo `header .facts` và `header .cover`.
- **Đề xuất** Hiện ba số có nguồn: đã viết, bản thảo, sửa lần cuối. Mô tả Quyển: TL chọn thêm cột ở lõi, hay sửa thiết kế; A21 mới hơn không vẽ mô tả. Bìa 184 px đã có P-E82 nhận.
- **Phiếu đã dựng** P-B03, P-B58.

### HD-30 · 🟡 · Menu ⋯ của Quyển: hai phiếu mới nhận Lưu trữ và Xóa

- **Thiết kế** A0 (HTML dòng 5485–5488): Sửa tên, Đổi ảnh bìa, Quyển trước, Quyển sau, Bộ công cụ, Nhãn trạng thái. A21 §5 (bản chữ dòng 181): «⋯ Quyển › Xuất Markdown…».
- **App** Đầu trang có 0 menu. P-E33 và P-E66 sẽ thêm ⋯ với Lưu trữ và Xóa Quyển. Các mục còn lại chưa phiếu nào nhận. Thiếu rõ nhất: từ Quyển 2 sang Quyển 3 phải về trang Truyện, và không có lối xuất từ trang Quyển.
- **Cách thấy lại** Đếm nút `aria-haspopup="menu"` trong `article header`.
- **Đề xuất** Ghi thêm vào P-E33, hoặc phiếu của HD-26: Đổi tên, Đổi ảnh bìa…, Quyển trước, Quyển sau, Xuất Markdown… với Quyển chọn sẵn (lõi đã nhận phạm vi Quyển: `VaultExportScope`). Bộ công cụ chờ P-E04.
- **Phiếu đã dựng** P-B79 ghi «Phiếu khác».

### HD-31 · 🟡 · Tên Chương 16 px, gạch chân; dòng cao 53 px

- **Thiết kế** A21 (HTML, `.app .chr2`): dòng cao 46 px, chữ 13,5 px, tên đậm vừa (500), màu chữ thường, không gạch chân.
- **App** `[data-chapter]` cao 53 px; tên 16 px, đậm 400, màu nhấn, gạch chân (`ChapterName.svelte`). Cả trang không đặt cỡ chữ thân, cùng nguyên nhân với HD-11. Ở 1440 × 900 thấy trọn 7 dòng.
- **Cách thấy lại** Đo `[data-chapter]` và `[data-chapter] a`.
- **Đề xuất** Đặt `--font-size-body` cho trang Quyển như P-E15 làm cho trang Truyện; tên bỏ gạch chân, chỉ gạch khi rê hoặc focus.
- **Phiếu đã dựng** P-B03, P-B57. P-E15 ghi trang Quyển ở «Không làm».

### HD-32 · 🟡 · Chỉ chữ tên mở được Chương, bấm chỗ khác trên dòng không có gì

- **Thiết kế** B3 (HTML dòng 166): «bấm một dòng để mở trong Soạn thảo»; dòng là một nút. A21 §6 (bản chữ dòng 217): nhãn «tách khỏi vùng mở Chương».
- **App** Dòng rộng 1.116 px, sáng lên khi rê, nhưng liên kết chỉ rộng bằng chữ tên («Phố huyện» 80 px). Bấm giữa dòng, bấm đúp, bấm ô số đều không mở. `ChapterRows.svelte` chỉ dùng thân dòng để kéo.
- **Cách thấy lại** Bấm giữa một dòng Chương.
- **Đề xuất** Bấm thân dòng thì mở Chương; kéo quá 4 px vẫn là kéo (ngưỡng `DRAG_START_PX` đã có).
- **Phiếu đã dựng** P-B79, P-E02.

### HD-33 · 🟡 · Bấm «Thử lại» khi lỗi đọc trang thì mất focus

- **Thiết kế** Không có dòng riêng cho lỗi này trong bảng. Đối chiếu theo `docs/quy-trinh/thiet-ke-man.md` (dòng 72: ghi focus trả về đâu) và cách app đã làm ở nơi khác: lỗi đọc nhãn đưa focus về tiêu đề khối.
- **App** Đọc lại xong, nút «Thử lại» biến mất và focus rơi về `body`. Trang Truyện cũng vậy. `LoadError.svelte` chỉ xử lý lúc đóng hộp thoại.
- **Cách thấy lại** Đặt `lilikanSample.faults = [{ command: "libStoryGet", code: "db.busy" }]` trước khi trang chạy, focus «Thử lại», bấm Enter.
- **Đề xuất** Đọc xong thì đưa focus về tên trang. P-E74 đang sửa `LoadError.svelte` nên hợp để làm cùng.
- **Phiếu đã dựng** P-B03.

## Đã khớp

- Nhãn trên dòng: Enter mở, mũi tên chọn, Enter áp; focus về nhãn; thông báo có Hoàn tác và hoàn tác đúng.
- ⋯, chuột phải và Shift+F10 cùng mục; Lên mờ ở dòng đầu, Xuống mờ ở dòng cuối; Esc về ⋯. Chỉ đọc: menu vẫn mở, lệnh ghi mờ.
- Hộp Dời: rộng 560 px, hai bước, focus ở ô Quyển; dời Chương 12 vào sau Chương 3 ra «Chương 12 → 4» và «8 Chương khác đổi số»; dời xong focus về tiêu đề khối; Hoàn tác đưa Chương về số 12 và focus về dòng đó.
- Lên và kéo thả: hộp thứ tự kể, đường chèn có tên Chương kề; áp xong focus theo Chương ở chỗ mới.
- Câu gợi ý trên danh sách đúng A21, thêm phần kéo dòng. Ô số 32 × 28 px, nút ⋯ 30 × 30 px.
- Hộp Ảnh bìa: tiêu đề «Ảnh bìa · Quyển 2», có câu bìa chỉ đổi sau khi Lưu; Esc về ô bìa.
- Đổi tên Quyển tại chỗ, Esc trả focus về tên; F2 mở ô tên của Chương. «← Mùa gió chướng» đúng B3.
- Lỗi đọc nhãn, lỗi đọc bản thảo, lỗi tạo Chương: báo tại chỗ, không che phần còn lại.
- 1100 px không cuộn ngang; Sáng và Tối nhìn trên ảnh đều rõ chữ.

**Nợ hình nay đã xem** (Chromium; chưa thay cho lượt duyệt trên Windows):

- P-E02: danh sách Chương ở trang Quyển khớp bố cục, lệch cỡ chữ (HD-31); nút «Chương mới» lệch vai trò (HD-24). Chưa xem hộp Dời khi lỗi.
- P-E11: nút nhãn và dòng «Chưa đọc được nhãn Chương.» có Thử lại ở trang Quyển khớp. Chưa xem dòng phụ ghi giờ lưu.
- P-B58: ô bìa trang Quyển có mặt, cỡ lệch (P-E82 nhận); hộp đổi bìa rộng 640 px như phiếu ghi. Chưa xem khung xem ảnh.
- P-E08: số Chương ở bước xem trước khớp. Chưa xem thông báo Mở Quyển sau lỗi.

**Không ghi là lệch vì đã chốt, đã có phiếu, hoặc phiếu đã ghi:** sáu nhãn, dấu ✓ thay chấm màu, dòng lý do mờ, menu không biểu tượng, hộp thứ tự kể 560 px (P-B79); số tiếng và ngày sửa trên dòng Chương (P-E11 «Không làm»); «Mở ở khung Phụ» (P-E02 «Không làm»); dòng «Giữ», «Cần xem» ẩn (P-E11); bìa 216 px (P-E82); Lưu trữ, Xóa (P-E33, P-E66); Wiki theo Quyển (P-E32); chip Bộ công cụ (P-E04, chưa nêu rõ trang Quyển); «Đang tải…» (P-E79, P-E80); tiêu đề 40 px (P-T22); dải khung luôn ghi «Thư viện» (P-B23); bề rộng 1.180 px (HD-12).

## Mục cũ của màn này

Không có: đây là lượt soát đầu của trang Quyển.
