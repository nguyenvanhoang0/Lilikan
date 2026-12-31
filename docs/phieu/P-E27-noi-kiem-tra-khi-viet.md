# P-E27 · Kiểm tra trong lúc viết chạy trên bản văn thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** cột Kiểm tra của Soạn thảo.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0930.md), mục 4. [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 2 (TL 29/12). TL sửa 29/12 23:55 theo [đối chiếu mục đích 23:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2315-ten-trong-ban-van.md), MD-39, và [đối chiếu giao diện 23:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2311-viet-tiep.md), HD-72. TL sửa 30/12 theo [đối chiếu mục đích 15:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1512-kiem-tra.md). TL sửa 30/12 theo mô phỏng [#1460](https://github.com/nguyenvanhoang0/Lilikan/pull/1460). TL sửa 30/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1630.md). TL chốt 30/12 theo mô phỏng vòng 2 [#1470](https://github.com/nguyenvanhoang0/Lilikan/pull/1470).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1470 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B98](P-B98-kiem-tra-trong-luc-viet.md), [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md) đã gộp) ([P-A78](P-A78-luu-dieu-da-bo-qua-khi-kiem-tra.md) đã gộp #1123) ([P-B48](P-B48-noi-timeline-canh.md) đã gộp #1137); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E27`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/writing-checks/WritingChecks.svelte` | dòng 1–90 | 1–90 | 324 |
| 2 | `app/src/lib/features/writing-checks/live-text.ts` | dòng 40–120 | 40–120 | 237 |
| 3 | `app/src/lib/features/writing-checks/check-book.ts` | dòng 1–60 | 1–60 | 225 |
| 4 | `app/src/lib/features/writing-checks/wiki.ts` | dòng 1–40 | 1–40 | 165 |
| 5 | `app/src/lib/features/writing-checks/names.ts` | dòng 1–90 | 1–90 | 431 |
| 6 | `app/src/lib/features/writing-checks/sentences.ts` | dòng 1–34 | 1–34 | 163 |
| 7 | `app/src/lib/features/writing-checks/repeats.ts` | dòng 40–100 | 40–100 | 308 |
| 8 | `app/src/lib/features/writing-checks/check-book.ts` | dòng 60–120 | 60–120 | 210 |
| 9 | `app/src/lib/features/tool-rail/context.ts` | dòng 1–29 | 1–29 | 236 |
| 10 | `app/src/app/StudioStatus.svelte` | dòng 240–257 | 240–257 | 56 |
| 11 | `app/src/lib/features/writing-checks/checks.test.js` | dòng 227–243 | 227–243 | 91 |

## Mục tiêu

Tác giả gõ Chương 12, cột Kiểm tra báo từ «bỗng» lặp năm lần trong 100 tiếng. Bấm dòng đó, chữ được tô, con trỏ ở lại cột. Bấm Bỏ qua, mở lại app vẫn không báo lại chỗ đó.

## Phạm vi sửa

`app/src/lib/features/writing-checks/`, chỗ gắn cột ở `features/tool-rail/`, `app/src/lib/bridge/`, `app/tests/writing-checks.spec.js`, `app/src/app/StudioStatus.svelte` (nối mục Số tiếng), `app/src/app/StudioPage.svelte` (đưa bản văn của khung đang sửa vào cột, nối «Số tiếng»), `docs/phat-trien/sqlite/danh_muc_ma.toml` (một khóa máy). Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Nguồn chữ là bản văn của khung đang sửa, tính sau khi ngừng gõ; không chặn gõ. Ngưỡng theo ngôn ngữ của Doc từ `PARAMS.kiem_tra`, như [P-B98](P-B98-kiem-tra-trong-luc-viet.md): chưa có cấu hình ngưỡng theo Truyện.
- Tên Wiki đọc qua `wiki_profile_list` **tới hết trang** (mặc định 50, tối đa 500 mỗi trang), giữ lại, đọc lại khi hồ sơ đổi; Wiki tắt thì ẩn nhóm đó. **Tên có chữ hoa chỉ khớp chữ viết hoa**, trừ tiếng đầu của tên từ hai tiếng («ông Sáu» vẫn khớp), như [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md); chỗ viết thường là từ thường khi tìm từ lặp. Nay `names.ts` đếm «ngày mai» là Mai. Số ghi «8 chỗ khớp tên», không ghi «Hạnh × 8». Nút «Mở» hồ sơ mở trang của [P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md).
- Kho chỉ đọc: «Bỏ qua» và «Gắn» mờ, cùng câu giải thích (chốt 28/12 08:12).
- «Gắn» tên vào hồ sơ cần lệnh liên kết tên ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md)); chưa có thì không hiện nút.
- Điều đã bỏ qua đọc, ghi qua lệnh của [P-A78](P-A78-luu-dieu-da-bo-qua-khi-kiem-tra.md), thay phần giữ trong bộ nhớ của `CheckBook`. «Bỏ qua», «Báo lại» chỉ báo xong **sau khi lệnh trả về**, lỗi thì chỗ đó hiện lại kèm Thử lại; thứ tự và mục ẩn vẫn là thiết lập máy.
- **Hết câu:** sau dấu lửng hay dấu chấm mà chữ kế tiếp viết thường thì chưa hết câu, cả với `!` và `?` («“Không!” cô nói.» là một câu; «“Đi đâu?” Cô hỏi.» vẫn là hai); thêm TP., PGS., GS. và một chữ hoa đứng một mình («H.»). Đổi số ở ca «Khoan… đã?!» của `checks.test.js`.
- **Từ lặp:** dòng phụ ghi tiếng đó kèm chữ bên cạnh ở từng chỗ («thành phố · trở thành · thành thật»), để biết là lặp thật hay không mà khỏi bấm.
- **Tên chưa có hồ sơ:** tiếng có viết hoa ở giữa câu trong Chương thì coi là tên, chỗ viết hoa không tính là lặp. Ở phiếu này chỉ cần thế: chữ đứng đầu câu hay sau dấu mở ngoặc kép không tính là «giữa câu», câu viết hoa toàn bộ thì bỏ qua. Danh sách từ xưng hô và gợi ý hồ sơ là việc của P-E48.
- **Tô các chỗ lặp:** sửa một chữ thì chỉ chữ đó hết tô, các chữ khác giữ tô và dời theo bản văn. Hết tô khi bấm dòng khác, bấm lại dòng đó hoặc Esc.
- **Tắt từng loại báo:** bốn công tắc như A0 vẽ ở Cài đặt › Soạn thảo, đặt ngay trong menu của cột Kiểm tra. Bốn loại: «Từ lặp gần nhau», «Cụm từ lặp lại», «Câu và đoạn dài», «Câu liền nhau mở đầu giống nhau». Mã của bốn loại: `word_repeat`, `phrase_repeat`, `long`, `same_start`, khác hẳn mã của bốn mục (`totals`, `repeat`, `length`, `wiki`). Tắt một loại thì số trung bình ở cùng mục vẫn hiện. Một khóa máy `ed.check_items`, kiểu chuỗi, giữ thứ tự của các **mục** rồi tới các **loại**, thứ bị tắt ghi dấu trừ: `totals,repeat,length,wiki,-long`. Mã vắng thì coi là **bật** và đứng cuối, để loại thêm sau này không tự bị ẩn; mã lạ bỏ qua (phiếu cho phép thêm vào `danh_muc_ma.toml`, kèm tệp sinh). Cột Kiểm tra bật sẵn và **không** đọc mức của hai quy tắc `ed.repeat_words`, `ed.long_sentence` (A1.2 #115).
- Số chỗ báo **không** hiện trên nút của cột công cụ, chỉ hiện trong mục Kiểm tra (chốt 24/12 23:42).
- Đoạn dài chỉ ghi «đoạn 9 · dài hơn 200 tiếng», bỏ lời khuyên tách đôi.
- Bản văn đang sửa đưa vào cột qua một ngữ cảnh ở `tool-rail/context.ts`, theo khuôn của cột Ghi chú; `writing-checks/` không import Soạn thảo.
- Hồ sơ mở bằng màn `wiki-profile`. #1410, #1413, #1424, #1425, #1434, #1435 đang sửa Soạn thảo hay cột công cụ: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Chương 20.000 tiếng.
- **Ngoài miền:** kiểm tra cả Truyện; gợi ý bằng AI.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Truyện 600 hồ sơ: tên của hồ sơ thứ 600 vào Từ khóa Wiki, không bị báo là từ lặp. Bỏ qua khi `db.busy`: có báo lỗi, mở lại app vẫn đúng.
- [x] Hồ sơ «Mai», «Ông Sáu» (tên khác «Sáu»): «Sáng mai… Mai kia… Ngày mai, mai mốt…» cho 1 chỗ và «mai» vẫn bị báo lặp; «Sáu giờ sáng, sáu chiếc ghe» chỉ còn chỗ viết hoa. Ca đỏ trước ở `checks.test.js`.
- [x] «“Tôi… tôi… tôi không biết,” cô nói.» không báo ba câu mở đầu giống nhau; một câu 54 tiếng có dấu lửng ở giữa vẫn bị báo dài; «Cô H. bước vào. Bà T. ngẩng lên.» là hai câu.
- [x] Đoạn 120 tiếng nhắc «Hạnh» bốn lần, chưa có hồ sơ: không báo lặp «Hạnh». Bấm «gió × 5», sửa chữ đầu: bốn chữ kia còn tô.
- [x] Tắt loại «Câu và đoạn dài», đóng app mở lại: vẫn tắt, số trung bình vẫn hiện.
- [x] «Số tiếng» trên thanh trạng thái mở cột Kiểm tra.
- [x] Đi hết Mục tiêu, đang ghép Telex không nháy kết quả.
- [x] Chuyển khung, chuyển Chương: kết quả theo đúng Doc.
- [x] 20.000 tiếng: gõ không trễ thấy rõ; ghi số đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1497 đã duyệt Đạt.
- [ ] **Người kiểm:** thử trên Windows với kho thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Luật kiểm tra ngoài các dòng ở Hợp đồng; chỉnh ngưỡng (đợt 6); sửa chữ thay tác giả.

## Bàn giao

- **Đã đọc:** 11/11. Đọc thêm: phần còn lại của `writing-checks/` (đang sửa chính nó), `studio-context.ts`, `scope-features.ts`, `StudioPage.svelte` phần khung và ray (chỗ nối), Bàn giao P-A78.
- **Đã xong:** cột Kiểm tra ở ray của Soạn thảo, đọc khung đang sửa qua `ChecksHost`; bỏ qua và báo lại ghi vào kho, lỗi thì chỗ báo hiện lại kèm Thử lại cùng `op_id`; tên Wiki đọc tới hết trang; `ed.check_items` giữ thứ tự, mục ẩn và bốn loại báo; «Số tiếng» mở cột.
- **Kiểm:** 7 ca đỏ ở `checks.test.js` trên mã cũ, nay xanh; 10 ca Soạn thảo thật và 1 ca tô chỗ ở `writing-checks.spec.js`. 20.000 tiếng: tính lại trung vị khoảng 42 ms (mã cũ 33 ms, hạn 100 ms), một phím trung vị 4,4 ms, lâu nhất 14,1 ms (Chromium, Linux). Ba ca `p_c13_round_*` (chỉ mục chỉ đọc) đỏ khi chạy bằng root, xanh bằng tài khoản thường. Người kiểm còn chờ.
- **Ngoài phạm vi:** `tests/live-scenes.spec.js` đếm nút trên ray, 3 thành 4.
- **Chỗ lệch bản sao:** bốn công tắc nằm trong «Sắp xếp và ẩn» của cột; dòng từ lặp có thêm một dòng chữ bên cạnh; không hiện «Dự kiến … tiếng» và số việc ở Cần xử lý vì phiếu không nêu nguồn.
- **Còn mở:** «Gắn» tên chờ P-E45. Nợ hình: `docs/phat-trien/no-hinh/P-E27.md`.
- **Tiêu hao:** một phiên; không đo được % hạn mức.

**Câu hỏi cho TL:**

1. Lệnh mở bài chưa trả ngôn ngữ của Doc, nên cột dùng ngôn ngữ mà vùng viết đang đặt (`pageLanguage()`). Đổi sang ngôn ngữ của Doc khi P-G24 gộp?
2. Tiếng viết hoa trong tên **đã** có hồ sơ không làm chỗ viết hoa khác thành tên: có hồ sơ «Bến Gió» thì «Gió lên» vẫn tính là lặp. Đúng ý không?
3. Hồ sơ được đọc lại khi mở cột, đổi Truyện và trở lại cửa sổ, vì chưa có tín hiệu «hồ sơ đổi». Đủ chưa?

**Đóng phiếu (TL, 30/12):** PR #1497 đã gộp vào `main` qua PR ghép #1572. Ba câu ở Bàn giao đã trả lời ở PR; hai mục Nên sửa ở P-F79 hàng 10, 11.
