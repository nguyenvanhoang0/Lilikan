# P-F74 · Ngoài vùng gõ, Ctrl+Z hoàn tác lượt dời, lưu trữ, đổi tên vừa làm; Chương mới vào đúng Quyển

- **Tạo lúc** 2026-12-30 21:10 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, Lưu trữ, Thư viện.
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 (A1.2 #101): trong phiên dùng Ctrl+Z theo phạm vi đang đứng. Chưa phiếu nào nhận: [đối chiếu giao diện 30/12 20:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2013-luu-tru.md), HD-249. TL sửa 30/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2130.md). Phần 2 theo [đối chiếu mục đích 30/12 21:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/2121-cau-truc.md), MD-192, MD-193. TL sửa 31/12 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2230.md). TL sửa 31/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0130.md). TL sửa 31/12 theo [đối chiếu mục đích 2:19](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0219-timeline.md). TL sửa 31/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0930.md). TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2230.md). TL sửa 1/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1430.md). TL sửa 1/1 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1630.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-E33](P-E33-luu-tru-tu-trang-truyen.md) đã gộp #1247) ([P-E20](P-E20-noi-trang-luu-tru.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F74`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 178–226 | 178–226 | 496 |
| 2 | `app/src/lib/shell/toast.ts` | dòng 1–53 | 1–53 | 278 |
| 3 | `app/src/lib/features/archive/vault-restore.ts` | dòng 95–130 | 95–130 | 132 |
| 4 | `app/src/lib/features/library/StoryPage.svelte` | dòng 480–570 | 480–570 | 201 |

## Mục tiêu

Ở trang Quyển, lỡ dời Chương 9 lên đầu. Thông báo có «Hoàn tác» đã tắt sau 8 giây. Bấm Ctrl+Z: Chương 9 về đúng chỗ, thông báo nói vừa hoàn tác việc gì. Nay Ctrl+Z không làm gì, hết thông báo là phải tự dời về.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; lưu trữ, khôi phục, đổi tên, gom Quyển | như Mục tiêu, đúng lượt gần nhất của trang đang đứng |
| 2 | Con trỏ ở vùng viết, ô nhập, ô tìm | Ctrl+Z là hoàn tác chữ, như nay; ngay sau lượt Chia Chương thì theo ca 9b của [P-F84](P-F84-chia-chuong-tai-con-tro.md) |
| 3 | Bấm Ctrl+Z hai lần | lần hai hoàn tác lượt trước đó của cùng trang, nếu còn |
| 3b | Dời Chương 9, đánh dấu Chương 21 là ngoại truyện, Ctrl+Z | bỏ dấu ở Chương 21, không đụng Chương 9: mọi lượt có nút «Hoàn tác» đều vào danh sách |
| 3c | Dời Chương 9, tạo Chương 31, Ctrl+Z | «Tạo Chương 31 không hoàn tác được bằng Ctrl+Z.», không đổi gì; bấm lần nữa mới tới lượt dời Chương 9. Luật chung: lượt nào không có nút «Hoàn tác» thì ghi một dấu chặn như vậy; mở lại Chương trống sẵn có thì không ghi gì |
| 4 | Dời ở trang Quyển, sang trang Truyện của cùng Truyện, bấm Ctrl+Z | hoàn tác được: phạm vi là Truyện. Sang Truyện khác thì không |
| 4b | Đổi sang kho khác rồi về | danh sách nhớ trống ở mỗi lần mở kho: hai kho có thể dùng chung ID Truyện ([P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md)) |
| 4c | Gom ba Chương, dời một Chương trong đó, Ctrl+Z hai lần | cả hai lượt về đúng chỗ, lần hai không bị báo «đã sửa tiếp» |
| 4d | Dời ở trang Quyển, đã sang trang Truyện | trang đang đứng tự đọc lại; focus ở lại trang này |
| 4e | Khôi phục Chương 9 ở Thư viện › Lưu trữ, bấm Ctrl+Z ngay tại đó | Chương 9 về lại Lưu trữ, thông báo nêu tên Truyện. Sang trang của Truyện đó bấm thì cũng được |
| 4f | Cất một bản thảo độc lập ở Thư viện, bấm Ctrl+Z | bản thảo về chỗ cũ |
| 5 | Lượt không còn hoàn tác được vì đã sửa tiếp | nói rõ lý do như nút «Hoàn tác» nay nói, không đổi gì |
| 6 | Không còn lượt nào | câu ngắn «Không còn gì để hoàn tác ở đây.» |
| 7 | Hộp thoại, menu đang mở; đang ghép chữ Telex; giữ phím lặp | không chạy; lặp phím chỉ tính một lần |
| 8 | Đóng app rồi mở lại | không còn, như chủ dự án chốt; qua phiên là việc của Lịch sử cấu trúc |

## Phạm vi sửa

`app/src/lib/shell/` (một chỗ nhớ các lượt hoàn tác được của phiên, theo Truyện), các chỗ đang hiện nút «Hoàn tác» của lượt cấu trúc ở `app/src/lib/features/library/`, `structure/`, `archive/`; `app/src/app/App.svelte` (phím), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust, không lệnh mới.

## Hợp đồng

- Dùng lại **đúng hàm** mà nút «Hoàn tác» ở thông báo đang gọi, không viết đường hoàn tác thứ hai; tách phần ghi kho khỏi phần cập nhật màn, vì hàm nay gắn với trang đã tạo ra nó.
- **Đổi tên** nay không có Hoàn tác: nhớ tên cũ, hoàn tác bằng chính lệnh đổi tên, chỉ khi tên chưa bị đổi tiếp.
- **Dời một Chương** nay hoàn tác bằng một lượt dời mới nên không trả đúng khóa thứ tự cũ (ca 4c): cho đi qua `lib_chapters_move` và `lib_chapters_move_undo`.
- Hoàn tác «Tạo Chương từ bản thảo» do [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md) nối. **Một cửa:** thông báo có nút «Hoàn tác» của mọi lượt cấu trúc đi qua một hàm chung, hàm đó tự ghi vào danh sách nhớ; một ca quét mã chặn chỗ gọi thẳng, để P-F13, P-A95, P-E91, P-G31 và phiếu sau tự có. Nhớ tối đa 20 lượt mỗi Truyện trong bộ nhớ, không ghi kho.
- Mỗi lượt nhớ kèm Truyện (hoặc «Thư viện») và trang đã làm. Ở trang Truyện, Quyển: lượt gần nhất của Truyện đó. Ở Thư viện: lượt gần nhất **làm tại Thư viện**, của bất kỳ Truyện nào.
- Bấm «Hoàn tác» ở thông báo thì lượt đó cũng ra khỏi danh sách nhớ.
- Hiện Ctrl+Z ở danh sách phím tắt và ở gợi ý của nút «Hoàn tác».
- **Lịch sử cấu trúc** (hoàn tác qua phiên, bảng ở ⋯ của Truyện) để bản thử thứ hai, như A20 §5; không thuộc phiếu này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** Ctrl+Y làm lại; hoàn tác ở Wiki, Timeline, Ý tưởng (mỗi màn có luật riêng).

## Phần 2 · «Chương mới» ở trang Truyện vào đúng Quyển; hộp Dời không chỉ tới lệnh chưa có (MD-192, MD-193)

### Mục tiêu

Truyện có Quyển 1, Quyển 2, bấm «Chương mới» ở đầu trang Truyện: Chương nằm cuối Quyển 2. Nay Chương ra ngoài mọi Quyển, không báo gì; hai tuần sau xuất Quyển 2 thì thiếu mười Chương.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Truyện có Quyển đang dùng | nút ghi «Chương mới · Quyển 2», Chương ở cuối Quyển đang chứa **Chương cuối theo thứ tự kể**, thông báo «Đã tạo Chương 6 cuối Quyển 2» |
| 1b | Lập sẵn Quyển 1, 2, 3, mới viết ở Quyển 1 | vào Quyển 1, không vào Quyển 3 còn trống |
| 1c | Truyện đã có Quyển mà chưa có Chương nào | vào Quyển **đầu** |
| 1f | Quyển cuối toàn ngoại truyện (P-F13 ca 6b) | nút ghi «Ngoại truyện mới · Quyển 3», thông báo cùng nhãn |
| 1e | 10 Chương ở Quyển 1, 20 Chương viết tiếp nằm ngoài Quyển | nút ghi «Chương mới · ngoài Quyển», ra Chương 31 ở cuối mạch, không Chương nào đổi số. Muốn vào một Quyển thì tạo ở Quyển đó |
| 1d | App mở lại một Chương trống sẵn có (`reused`) | «Đã mở Chương 6 còn trống», không nói «Đã tạo» |
| 2 | Truyện chưa có Quyển | như nay |
| 3 | Quyển đó đang ở Lưu trữ | xét theo các Quyển đang dùng; không còn Quyển nào thì như ca 2 |
| 4 | Muốn tạo Chương ngoài Quyển | nút «+ Chương ngoài Quyển» ở chính khối «Chương ngoài Quyển»; khối chưa có thì mục này nằm trong menu tạo của trang |
| 5 | Kho chỉ đọc; tạo lỗi | như nút nay |
| 6 | Hộp «Dời Chương» | «Chương chỉ dời trong Truyện này.», bỏ vế chỉ sang «Sao chép ở bản thảo» |
| 7 | Hộp xem trước đổi chỗ Chương luôn nói «Cảnh có neo không tự dời đoạn văn.» (MD-223) | bỏ câu đó; Chương có cảnh thì «Cảnh đi theo Chương.» |

### Hợp đồng

- Chỉ sửa giao diện: `StoryPage.svelte` đang luôn gửi «không Quyển». A0 đặt vào Quyển cuối danh sách, dễ rơi vào Quyển còn trống: ghi Chỗ lệch. Câu ở ca 7 có trong A21 mục 1: ghi Chỗ lệch. Thông báo theo phiếu này, thêm vế «Chương 7 đến 12 đổi số» của [P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md) khi có. Quyển chưa có tên vẫn ghi số.
[P-E82](P-E82-sap-lai-trang-truyen.md) đổi hình nút này sau, giữ nơi đến.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Phần 2
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bảng Lịch sử cấu trúc.

## Bàn giao

- **Đã đọc** 4/4 mục. Đọc thêm: `LiveChapters`, `live-moves`, `LiveArchive`, `VaultArchive`, `story-reader` (các chỗ hiện nút «Hoàn tác»), `n2_library/chapter_moves.rs` (luật khóa của ca 4c).
- **Đã xong:** `shell/structure-undo.ts` là một cửa: vừa hiện thông báo có «Hoàn tác» vừa nhớ lượt; Ctrl+Z gọi đúng hàm của nút. Nhớ 20 lượt mỗi Truyện, xóa khi mở kho. Dời một Chương đi qua `lib_chapters_move`. Phần 2 đủ, trừ ca 1f.
- **Khác trước khi hoàn tác lượt dời:** lõi chỉ so chỗ của chính Chương đã dời, nên Chương khác đổi chỗ sau đó không còn chặn Hoàn tác.
- **Dấu chặn:** tạo Chương, Truyện, bản thảo; đưa bản thảo vào Truyện; tạo Chương từ bản thảo ([P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md), [P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md) thay bằng lượt hoàn tác thật); khôi phục Quyển.
- **Chờ phiếu khác:** ca 1f chờ [P-F13](P-F13-ngoai-truyen-so-rieng.md), vì lõi chưa tạo Ngoại truyện. Ca 4f: Thư viện chưa có lệnh cất bản thảo ([P-F65](P-F65-trang-luu-tru-xem-duoc-chu.md)); đã thử bằng khôi phục rồi Ctrl+Z, P-F65 gọi `offerUndo` với `{ story: null, inLibrary: true }`. Vế «đổi số» ở ca 1 không xảy ra: nút này luôn thêm vào cuối mạch.
- **Ngoài Phạm vi sửa:** `bridge/sample-commands.ts`, `sample-structure.ts` (cầu mẫu chặn nhầm ca 4c, lõi thì không); `app/page-undo.ts` (tách khỏi `App.svelte`); `settings-general` (dòng giải thích ở danh sách phím); tham số `cua_so.luot_hoan_tac_nho`; `n2_library/tests/undo_steps.rs` (chỉ bộ thử, so cầu mẫu với lõi); số dòng của `live-gather.ts` ở Mục lục đọc của P-E91, vì tệp đó ngắn đi.
- **Chỗ lệch bản sao** (A0, A20, A21 `1798614438-7b78`): A0 đặt Chương mới vào Quyển cuối danh sách; A21 mục 1 còn câu «Cảnh có neo không tự dời đoạn văn.» và «Sao chép ở bản thảo»; nút «+ Chương ngoài Quyển» không có trong A0. Hình ở [nợ hình](../phat-trien/no-hinh/P-F74.md).
- **Kiểm:** kết quả ở thân PR #2030. Ba ca `p_c13_…` của lõi đỏ khi chạy bằng root, xanh bằng người dùng thường. Ca cũ tìm nút «Chương mới» ở Truyện có Quyển đã đổi theo nhãn mới. Thông báo mới nằm giữa đáy Soạn thảo 8 giây, che chỗ bấm ở đó.
- **Tiêu hao:** 1 phiên.

**Câu hỏi cho TL** (đã chọn cách hẹp nhất):

1. Đổi tên chỉ nhớ cho Ctrl+Z, không hiện thông báo mới: «Quyển mới» mở ô tên ngay, thông báo đổi tên sẽ đè mất nút bỏ Quyển. Có cần thông báo không?
2. Ở tab Tiến độ, Cần xử lý của trang Truyện, Ctrl+Z không làm gì. Đặt nhãn ở Tiến độ và đổi tên trong Soạn thảo cũng chưa vào danh sách. Có cần không?
3. Đổi bìa không hoàn tác được và không ghi dấu chặn, vì không phải lượt cấu trúc. Đúng không?
