# P-B98 · Kiểm tra trong lúc viết: lượng chữ, từ lặp, câu và đoạn dài, từ khóa Wiki

- **Tạo lúc** 2026-12-24 23:50 (UTC+07:00)
- **Ảnh hưởng đến** cột công cụ của Soạn thảo ([P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md)); [P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md), [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md) (đổi nhãn); phiếu nối vào Soạn thảo thật (dự kiến).
- **Bản sửa của** Không có. A1.2 #115, #118 (thiết kế 24/12, PR #804). Chủ dự án chốt 24/12 23:42: dùng ngưỡng của thiết kế, bật sẵn, chỉ hiện trong mục Kiểm tra. Sửa 25/12 (TL) theo mô phỏng #813, chủ dự án đồng ý 08:26: «Chỗ này» nhớ mọi lần lặp của cụm, vị trí tính trên chuỗi gốc, focus ở lại cột khi bấm dòng, đủ tệp trong Phạm vi. Sửa 25/12 (TL) theo mô phỏng #887, chủ dự án đồng ý 21:22: bốn chuỗi mẫu đổi nhãn thay vì hai, số câu liền mở đầu đọc từ tham số.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #887 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md), [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md), [P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md) đã gộp); **Mở khóa** phiếu nối Kiểm tra vào Soạn thảo thật (dự kiến)

## Mục lục đọc

**11 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B98`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 125–125 | 125–125 | 265 |
| 2 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 398–430 | 398–430 | 67 |
| 3 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4015–4037 | 4015–4037 | 622 |
| 4 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4220–4266 | 4220–4266 | 1.794 |
| 5 | `app/src/lib/editor/word-count.ts` | dòng 1–60 | 1–60 | 360 |
| 6 | `app/src/lib/features/scene-forms/passage-editor.ts` | dòng 1–96 | 1–96 | 353 |
| 7 | `app/src/lib/features/scene-forms/register.sample.ts` | dòng 1–30 | 1–30 | 92 |
| 8 | `app/src/lib/features/tool-rail/ArrangeTools.svelte` | dòng 1–90 | 1–90 | 369 |
| 9 | `app/src/lib/features/review-queue/sample.ts` | dòng 46–60 | 46–60 | 83 |
| 10 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 88–98 | 88–98 | 308 |
| 11 | `app/src/lib/features/review-queue/sample.ts` | dòng 122–137 | 122–137 | 112 |


## Mục tiêu

Đang viết Chương 12, tác giả mở Kiểm tra: thấy số tiếng, câu, đoạn; thấy «gió × 5 trong 90 tiếng» và «Câu 47 tiếng · đoạn 9». Bấm vào dòng thì trang tới đúng chỗ và tô các chữ lặp. «Tre» lặp là chủ ý: Bỏ qua, chọn «Chương này», dòng đó mất; cuối mục có «Đã bỏ qua · 1» để Báo lại. Trang viết không bị gạch chữ nào.

## Phạm vi sửa

`app/src/lib/features/writing-checks/` (mới), `app/tests/writing-checks.spec.js` (mới), `docs/phat-trien/no-hinh/P-B98.md` (mới); `app/src/lib/editor/word-count.ts`: chỉ tách hàm trả vị trí, ca cũ đạt nguyên. **Đổi nhãn theo #118:** `settings-general/vi.json` khóa `…status_items.chapter_goal` thành «Độ dài chương dự kiến»; `review-queue/sample.ts` **bốn** chuỗi «Kiểm tra · Có thể trùng», «Kiểm tra › Có thể trùng» (ở `FINDINGS[0]` và `STALE_FINDING`) thành «Wiki · …», «Wiki › …», và lệnh Bỏ qua của việc mâu thuẫn dữ liệu, hồ sơ trùng ghi «Bỏ qua, đây là chủ ý» (đúng hai nguồn `kt`, `wt`); nhãn nguồn `kt` trong bộ lọc «Kiểm tra» thành «Wiki»; sửa ở `sample.ts`, `queue.ts`, `ReviewRow.svelte`, `vi.json` của `review-queue`, và hai tệp thử `review-queue.spec.js`, `settings-general.spec.js`. Màn `review-source` không sửa; dòng nguồn đầu của nó dùng chung `FINDINGS[0]` nên đổi nhãn theo, tiêu đề «Kiểm tra» giữ. P-B76 (#777) gộp trước thì đổi luôn hai khóa «Mục tiêu chương» của nó. Không chạm vỏ, `StudioPage.svelte`, `crates/`. Khung tạm: phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A0-Trang-tong.dc.html`: tìm `.ck{`, `ckSecs`, `ckBody`, `ckRows`; số dòng hay đổi, tìm theo chữ. A0 là bản chuẩn của mục này, T3 và T4 đã cũ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts`: `writing-checks` (`tool`, `order` 40, nhãn ngắn «Kiểm tra») trên Chương 12 mẫu; `writing-checks-page` (`page`) là vùng viết mẫu cạnh cột, theo khuôn `scene-from-text`. Khóa chữ `writing_checks.`.
- **Bộ tính** là tệp TS thuần (`checks.ts`), nhận các đoạn `{ id, text }`, ngôn ngữ, ngưỡng và danh sách bỏ qua; không đụng DOM, có bộ thử Node riêng. Thành phần nhận dữ liệu và hàm qua props.
- **Bốn mục**, theo thứ tự: Lượng chữ, câu, đoạn · Từ lặp gần nhau · Độ dài câu và đoạn · Từ khóa Wiki. «Thành phần văn bản» chỉ có khi chọn bộ định dạng vai trò, app chưa có nên **không vẽ**. Ghi chú, Mệnh đề không nằm ở đây.
- **Ngưỡng** đọc từ `PARAMS.kiem_tra` (tệp sinh từ `tham_so_mac_dinh.toml`), không chép số vào `checks.ts`:

  | Ngôn ngữ | Lặp | Trong khoảng | Câu quá | Đoạn quá |
  |---|---|---|---|---|
  | Tiếng Việt | 3 lần | 100 tiếng | 40 tiếng | 200 tiếng |
  | English | 3 lần | 80 từ | 30 từ | 150 từ |

  Đúng bằng ngưỡng câu, đoạn thì **chưa** báo.
- **Cách tính:**
  - Vị trí trả về tính trên **chuỗi gốc**; chỉ khóa so khớp mới qua NFC. Bản văn lưu dạng NFD vẫn tô đúng chữ. Khoảng cách là hiệu số thứ tự tiếng, đếm xuyên đoạn.
  - Tiếng và từ theo `word-count.ts` (tách hàm trả vị trí, không viết bộ tách thứ hai). So khớp trên NFC, chữ thường, **giữ dấu**: «ma» khác «má».
  - Từ lặp: tìm cụm nhiều lần nhất mà lần đầu và lần cuối cách nhau không quá khoảng; mỗi từ một dòng, là cụm nhiều lần nhất **chưa bị bỏ qua** (bằng nhau thì cụm đứng trước), xếp số lần giảm dần. Không tính hư từ (danh sách ngắn trong `checks.ts` cho hai ngôn ngữ, liệt kê ở Bàn giao), tên và bí danh Wiki, chuỗi chỉ có số. Hai tiếng giống hệt đứng liền («xa xa») là một lần.
  - Cụm từ: ba tiếng trở lên liền nhau trong một câu, gặp lại từ 2 lần trong cùng khoảng; lấy cụm dài nhất; bỏ cụm toàn hư từ. Dòng ghi «cụm từ».
  - Câu kết bằng `.`, `!`, `?`, `…` và dấu đóng ngoặc theo sau, rồi khoảng trắng hoặc hết đoạn. «TS.», «ThS.», «Dr.», «Mr.», «Mrs.», «v.v.» và dấu chấm giữa số không kết câu. Số câu ghi «≈». Theo luật này «“Đi đâu?” Cô hỏi.» là hai câu, «vải, mực, v.v. Cô đi tiếp.» là một câu; giữ vậy, đưa vào bộ thử. Tiêu đề trong Chương tính vào số tiếng, không tính câu, đoạn.
  - Ba câu liền trong một đoạn cùng tiếng mở đầu: một dòng «3 câu liền mở đầu “Cô”». Số 3 đọc từ `PARAMS.kiem_tra.cau_lien_mo_dau`. Tiếng mở đầu lấy theo `wordSpans`, bỏ dấu ngoặc và gạch thoại.
  - Các số chưa có trong tham số (cụm từ 3 tiếng, 2 lần; 400 ms; 5 và 6 dòng) đặt thành hằng có chú thích trong `writing-checks/`.
- **Bỏ qua:** từ lặp hỏi phạm vi «Chỗ này», «Chương này», «Cả Truyện»; bản thảo độc lập ghi «Bản thảo này» và không có «Cả Truyện». Câu, đoạn bỏ qua tại chỗ. «Chỗ này» nhớ từ và ID đoạn của **mọi** lần lặp trong cụm; một cụm coi là đã bỏ khi mọi lần của nó nằm trong các đoạn đã nhớ. Thêm một lần lặp ở đoạn khác thì báo lại, bớt đi thì vẫn bỏ. Hai cụm của cùng từ nằm trọn trong cùng các đoạn thì bỏ một là bỏ cả hai (chấp nhận). Danh sách đã bỏ qua ở cuối, có «Báo lại».
- **Từ khóa Wiki:** hồ sơ được nhắc kèm số lần, «Mở» gọi hàm truyền vào; tên chưa xác nhận có «Gắn» và «Bỏ qua». Wiki tắt thì ẩn mục; tên nhân vật khi đó **vẫn** không tính là từ lặp nếu dữ liệu đưa vào có danh sách tên.
- **Cuối mục:** dòng ngưỡng đang dùng, và «N việc của Chương này ở Cần xử lý» khi N > 0, gọi hàm truyền vào. **Không** vẽ «Đổi ngưỡng…» và «Mở thành khung phụ» khi chưa có chỗ nhận (ghi Chỗ lệch).
- **Số trên ray** là số dòng từ lặp, câu và đoạn đang báo, trừ mục đã ẩn; không tính Từ khóa Wiki. `RailButton` chưa nhận số thì ghi vào Bàn giao, không sửa `tool-rail`.
- **Tính lại** 400 ms sau lần gõ cuối, không chạy khi đang ghép Telex; giữ vị trí cuộn, focus và mục đang mở rộng. Mỗi mục hiện 5 dòng (Wiki 6), «Xem thêm N».
- **Tới chỗ:** cuộn, tô mọi lần lặp trong cụm; tô bằng lớp hiển thị, không đổi nội dung, không vào lịch sử hoàn tác; gõ tiếp thì bỏ tô. Bấm bằng chuột hay phím thì **focus ở lại dòng** trong cột và con trỏ của bài không đổi, để bấm lần lượt nhiều dòng (chủ dự án chốt 25/12).
- **Sắp xếp và ẩn** từng mục, giữ trong bộ nhớ.
- **Tình huống** (`?state=`): `first` (chưa có chữ: «Chưa có chữ để kiểm tra.»), `read_only` (vẫn tính và tới chỗ; Gắn mờ), `off` (tắt Wiki), `many` (20.000 tiếng).

## Miền hỗ trợ

- Trong miền: tiếng Việt, tiếng Anh; MHT-12; cột 240–420 px và khung từ 320 px (từ 460 px chia hai cột); sáu chủ đề; Telex, VNI; Chương tới 20.000 tiếng.
- Ngoài miền: tám ngôn ngữ còn lại của thiết kế (chỉ hiện Lượng chữ); kiểm chính tả; lưu bỏ qua vào kho; chỉnh ngưỡng ở Cài đặt.

## Tiến độ

- [x] Bộ tính và bộ thử Node
- [x] Bốn mục, bỏ qua, tới chỗ
- [x] Đổi nhãn, tình huống, bàn phím
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu.
- [x] Bộ tính: 3 lần cách đúng 100 tiếng thì báo, cách 101 thì không; câu 40 tiếng không báo, 41 thì báo; đoạn 200 không, 201 có.
- [x] «ma», «má», «mà» là ba từ; chữ NFD và NFC cho cùng kết quả; «xa xa xa» không bị báo là lặp 3.
- [x] Hư từ, «Ông Sáu» và bí danh không vào từ lặp; «TS. Hạnh đến.» là một câu; «3.5 km» không cắt câu.
- [x] Bỏ qua «Chỗ này» một cụm trải ba đoạn: không hiện lại từ lần lặp thứ hai; thêm một lần lặp ở đoạn mới thì báo lại.
- [x] Bản văn NFD: tô đúng chữ lặp.
- [x] Bỏ qua «Chỗ này»: cụm khác của cùng từ vẫn báo; «Chương này»: hết; Báo lại: trở lại đúng dòng.
- [x] Gõ thêm một lần lặp: dòng cập nhật, cột không nhảy về đầu, con trỏ ở vùng viết. Đang ghép Telex thì chưa tính.
- [x] Tới chỗ rồi Ctrl+Z: hoàn tác chữ vừa gõ trước đó, không có bước nào của việc tô.
- [x] 20.000 tiếng: một lượt tính không quá 100 ms (ghi số đo), gõ không bị khựng.
- [x] Bàn phím: Tab qua dòng và nút; hộp hỏi phạm vi đóng bằng Esc, focus về «Bỏ qua».
- [x] Ở 240 px và 420 px không cuộn ngang; đích bấm từ 24 px.
- [x] Không còn chữ «Mục tiêu chương», «Kiểm tra · Có thể trùng» trong `settings-general`, `review-queue`.
- [x] Ảnh chụp chủ đề Sáng và Tối; Bàn giao có «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (Trên máy đã đạt; CI xem ở PR.)
  - Duyệt vòng 2 Đạt mã và hình trên `1755b59a`, CI xanh; gộp #949 ngày 28/12 theo lệnh chủ dự án 07:18. TL ghép thử bốn PR: Node 410/410, 204 ca Playwright đạt.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Chạy trên Doc thật; lõi và lệnh Tauri; phần chỉnh ngưỡng ở Cài đặt; mở thành khung phụ (cần [P-B99](P-B99-hai-khung-phu-khi-du-cho.md)).

## Bàn giao

- **Đã đọc:** 11/11, cộng HTML của A0 (dòng 2162, `chkFoot`), báo cáo mô phỏng #887, `ToolRail`, `ReviewRow`, `DocEditor`, `create-editor.ts` (khi nào `onChange` báo lúc ghép chữ).
- **Đã xong:** `#/p/writing-checks-page` (`?doc=draft`, `?doc=english`, `?width=240…640`), `#/p/writing-checks` và cùng bảng đó trên ray. Đổi nhãn #118 ở Cần xử lý và Cài đặt. #777 chưa gộp nên không có khóa «Mục tiêu chương» nào của nó để đổi. Ảnh ở `app/screenshots/P-B98/`.
- **Kiểm:** `checks.test.js` 18 ca, `writing-checks.spec.js` 25 ca; 5 ca đổi nhãn đỏ trên mã cũ. 20.000 tiếng: trung vị 27 ms, lâu nhất 43 ms (máy đám mây). Kết quả bộ đầy đủ ở thân PR.
- **Điểm nối cho phiếu sau:** thay `sample.ts` và `SampleChecks.svelte`; giữ `checks.ts`, `live-text.ts` (`watchText`, `showRanges`), props của `WritingChecks`. Số trên ray lấy từ `openCount`; `RailButton` chưa nhận số, màn mẫu tạm vẽ số cạnh tiêu đề.
- **Cách hiểu chỗ phiếu chưa nói:** tiêu đề không báo lặp; số đoạn đếm cả đoạn trống (như bảng Ghi chú), còn ô «Đoạn» chỉ đếm đoạn có chữ; ký tự đếm theo NFC, kể cả khoảng trắng; câu đã bỏ qua nhớ theo đoạn và năm tiếng đầu; «xa. Xa» có dấu câu ở giữa là hai lần; cụm từ ngắn nằm trong cụm dài đã báo thì không báo riêng, còn lần đứng riêng của cụm dài (ngoài khoảng) không che cụm ngắn; chữ nằm trọn trong một tên Wiki đã xác nhận thì không báo là tên chờ xác nhận; tên Wiki so khớp không phân biệt hoa thường.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức và ngữ cảnh.

**Hư từ:** nằm ở `function-words.ts` (tách khỏi `checks.ts` cho dễ sửa).

- Tiếng Việt: và là của có không một những các cho đã đang sẽ được bị với thì mà ở trong ngoài trên dưới ra vào lên xuống đi lại này kia đó ấy nọ như khi để từ đến tới về cũng vẫn còn chỉ rất quá lắm rồi nữa nếu vì nên hay hoặc nhưng cái con chiếc bà ông cô anh chị em cha mẹ cháu nó họ tôi mình cậu chú bác hắn ta chúng gì ai đâu sao nào bao nhiêu mấy thế vậy à ạ ơi nhé nhỉ chứ đừng hãy phải theo bằng qua sau trước giữa bên cùng tại do bởi tuy dù mỗi mọi từng lúc hơn nhất chưa chẳng đều vừa mới thôi nhau việc sự.
- Tiếng Anh: mạo từ, giới từ, liên từ, đại từ, trợ động từ và dạng rút gọn của chúng.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| «Thành phần văn bản», «Đổi ngưỡng…», «Mở thành khung phụ» | Có | Không vẽ | Hợp đồng |
| Lượng chữ | «đọc khoảng N phút», «đang chọn N tiếng» | Không vẽ | Hợp đồng không nêu; tốc độ đọc 250 chưa có trong tham số |
| Ô chọn khi sắp xếp | «Hiện» | «Hiện <tên mục>» | `Checkbox` chung lấy nhãn làm tên đọc |
| Mục đã ẩn khi sắp xếp | Mờ 62 % | Giữ màu, bỏ dấu chọn và phần thân | Mờ đi thì chữ không đủ tương phản |
| Chấm của hồ sơ | Màu theo thẻ | Màu nhấn | Dữ liệu mẫu chưa có màu thẻ |
| Bấm dòng | Mở thanh tìm | Tô các chỗ lặp, focus ở lại dòng | Hợp đồng |
| Dòng phụ của hồ sơ (Từ khóa Wiki) | «Nhân vật · có mặt · đoạn 1–4» | «Nhân vật» | Hợp đồng chỉ nêu số lần; dữ liệu mẫu chưa có cách xuất hiện |
| Các lệnh «Bỏ qua», «Gắn», «Mở», «Báo lại», «Xem thêm» (`.fa.lnk`) | Gạch chân, màu chữ phụ | Màu nhấn, không gạch chân | Để lại nợ hình |
| Chú giải khi rê chuột lên dòng (`ckbr.tip`) | «Tới chỗ lặp và tô các chỗ trùng» | Không có | Để lại nợ hình |
| Gắn | Ctrl+Z để hoàn tác | «Hoàn tác» ở thông báo | Gắn không phải thay đổi của bài |

**Câu hỏi cho TL**

1. Kho chỉ đọc: phiếu chỉ nói «Gắn mờ», nên «Bỏ qua» vẫn bấm được (đang giữ trong bộ nhớ). Khi lưu điều bỏ qua vào kho thì có làm mờ không? **Trả lời (chủ dự án, 28/12 08:12):** có, làm mờ như «Gắn», kèm cùng câu giải thích. Phiếu nối Kiểm tra vào Soạn thảo thật làm việc này; màn mẫu giữ như nay.

Câu 2 cũ (có thể phải bỏ qua hai lần khi từ lặp kéo dài quá 100 tiếng): người duyệt trả lời hợp đồng đã nêu, giữ như mã.

**Sửa theo góp ý vòng 1** (27/12): cụm dài chỉ che cụm ngắn ở những lần lặp trong khoảng; tên đã xác nhận và tên chờ xác nhận tìm ở hai lượt; khoảng đoạn «11–13» không bị ngắt dòng; thêm ảnh `review-queue-light.png`, `settings-look-light.png`, chụp lại `dismiss-240-light.png`; ghi ba chỗ lệch hình. Hai ca «a longer phrase hides a shorter one…» và «a pending name and a confirmed one…» đỏ trên `0a2be64c` (`node --test src/lib/features/writing-checks/checks.test.js`), nay xanh.
