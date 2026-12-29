# P-B74 · Tìm và thay trong Chương đang viết

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** `StudioPage.svelte`, `app/src/lib/editor/`; [P-B75](P-B75-thanh-dinh-dang-va-chen-ky-hieu.md) (cùng đầu trang).
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 22/12 theo mô phỏng [#564](https://github.com/nguyenvanhoang0/Lilikan/pull/564), chủ dự án đồng ý 16:25.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX, Cơ chế (N3) · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — (trình soạn P-B04, P-B25 đã gộp); **Mở khóa** [P-B83](P-B83-bang-lenh-va-mo-nhanh.md) gọi lệnh này sau khi nối

## Mục lục đọc

**12 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B74`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | dòng 29–29 | 29–29 | 98 |
| 2 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | dòng 77–77 | 77–77 | 91 |
| 3 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 346–346 | 346–346 | 42 |
| 4 | `docs/quy-trinh/mien-ho-tro.md` | dòng 38–38 | 38–38 | 155 |
| 5 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 1916–1921 | 1916–1921 | 164 |
| 6 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 3889–3892 | 3889–3892 | 100 |
| 7 | `app/src/lib/editor/create-editor.ts` | dòng 131–147 | 131–147 | 89 |
| 8 | `app/src/lib/editor/create-editor.ts` | dòng 255–321 | 255–321 | 236 |
| 9 | `app/src/lib/editor/extensions.ts` | dòng 36–178 | 36–178 | 623 |
| 10 | `app/src/lib/editor/activity-marks.ts` | dòng 96–107 | 96–107 | 53 |
| 11 | `app/src/app/StudioPage.svelte` | dòng 396–474 | 396–474 | 318 |
| 12 | `app/src/app/StudioPage.svelte` | dòng 742–831 | 742–831 | 184 |

**Kế hoạch (phiên đầu chỉ nộp kế hoạch).**

## Mục tiêu

Chương có 3 chỗ «Ông Sáu», 1 chỗ «ông Sáu». Ctrl+H, gõ «ông sáu»: hiện «1 / 4 kết quả trong Cầu Bến Gió», Enter đi tới chỗ kế. Gõ «ông Bảy» vào ô thay, bấm «Thay tất cả…»: hộp nêu 4 chỗ, 3 chỗ khác hoa thường; đồng ý thì thay cả 4, Ctrl+Z một lần trả lại hết.

## Bất biến

1. **Khoảng khớp** là [đầu, cuối) trong bản văn, hai biên luôn ở ranh giới ký tự người đọc thấy (grapheme). Ví dụ «ế» dạng tổ hợp gồm 3 đơn vị UTF-16: tìm «e» không khớp, tìm «ế» dựng sẵn khớp trọn 3 đơn vị.
2. **So khớp** sau khi đưa cả hai về NFC và chữ thường, trừ khi bật «Phân biệt hoa thường». Đổi từng grapheme bằng `normalize("NFC")` và `toLowerCase()`, vì chữ thường có thể dài hơn chữ hoa. Khác dấu là khác chữ: «má» không khớp «ma»; không dùng `foldVi`. Tìm không bao giờ sửa bản văn.
3. **Thay** chỉ đổi khoảng khớp; chữ mới giữ đúng chuỗi tác giả gõ và nhận định dạng của ký tự đầu khoảng; ID đoạn không đổi.
4. **Thay tất cả** dùng danh sách khớp chốt lúc đồng ý, là một bước hoàn tác. Thay «a» bằng «aa» ở 3 chỗ: đúng 3 lần thay, không lặp vào chữ vừa thay. Lượt gõ ngay trước đó là bước hoàn tác riêng.
5. Một khớp không vắt qua hai đoạn, dấu phân cảnh hay chỗ xuống dòng trong đoạn; vắt qua chữ đậm và chữ thường thì được.
6. Bộ gõ đang ghép chữ, ở vùng viết hay ở ô tìm, thì chưa tính lại và không thay cho tới khi chốt.
7. Bản văn đổi khi thanh đang mở: danh sách tính lại, chỗ hiện tại bám theo vị trí cũ; chỗ đó mất thì sang chỗ kế.

## Bảng ca

| Ca | Đầu vào | Kết quả |
|---|---|---|
| 1 | Bản văn «tiếng» dạng NFD, tìm «tiếng» NFC | 1 khớp, tô trọn chữ |
| 2 | Bản văn «ế» tổ hợp, tìm «e», rồi «ê» | 0 khớp cả hai lần |
| 3 | Emoji gia đình ghép ZWJ, tìm một emoji thành phần | 0 khớp |
| 4 | «đò» và «do», tìm «do» | Chỉ khớp «do» |
| 5 | «Ông **Sáu**» và «**Ông** Sáu», thay cả hai bằng «ông Bảy» | Mỗi chỗ 1 khớp; chỗ đầu «ông Bảy» thường, chỗ sau «ông Bảy» đậm cả |
| 6 | Hai đoạn liền nhau, tìm «ông Sáu»: «…ông» rồi «Sáu…»; và «…ông » (có dấu cách cuối) rồi «Sáu…» | 0 khớp cả hai |
| 7 | Thay tất cả «a» bằng «aa» ở «aaa», rồi ở «a-a-a» | «aaaaaa» và «aa-aa-aa»; Ctrl+Z một lần về đúng chữ cũ |
| 8 | «aaa», tìm «aa» | 1 khớp, không tính khớp chồng nhau |
| 9 | Telex đang ghép «sau» trong ô tìm, Enter chốt chữ | Không nhảy kết quả; chốt xong mới tìm |
| 10 | Đang ở chỗ 3/4, gõ thêm ở đầu Chương một đoạn không có khớp; rồi một đoạn có một khớp | Vẫn ở đúng chỗ đó: 3/4, rồi 4/5 |
| 11 | Đang ở chỗ 3/4, xóa chính chỗ đó | «3 / 3», ở chỗ kế |
| 12 | Doc chỉ đọc | Tìm được; ô thay và nút thay không có |
| 13 | Ô thay để trống, Thay | Xóa khoảng khớp; đoạn trống vẫn giữ ID |
| 14 | Hộp «Thay tất cả» đang mở, tự lưu chạy | Không mất hộp; đồng ý vẫn thay đủ rồi lưu lượt mới |
| 15 | «ông» và «Sáu» cách nhau bằng xuống dòng trong đoạn, hoặc bằng dấu phân cảnh; có và không có dấu cách sau «ông» | 0 khớp với «ông Sáu» |
| 16 | Thanh đang mở, Telex đang ghép chữ ở vùng viết | Số đếm giữ nguyên tới lúc chốt |
| 17 | Bản văn «ông Sáu» với U+00A0 ở giữa, tìm bằng dấu cách thường | 0 khớp |
| 18 | Gõ một chữ rồi Thay tất cả ngay, Ctrl+Z một lần | Chỉ lượt thay được trả lại, chữ vừa gõ còn |
| 19 | Vừa Backspace ở vùng viết, rồi Thay «Ông Sáu» bằng «ông Bảy»; rồi Thay một chỗ bằng ô trống | Dấu thao tác `paste` (P-E58), rồi `delete` |
| 20 | Chọn «Sáu» trong một đoạn rồi Ctrl+F; chọn vắt hai đoạn rồi Ctrl+F; Esc | Ô tìm có «Sáu»; ô tìm trống; con trỏ ở đầu chỗ khớp đang xem |

## Phạm vi sửa

`app/src/lib/editor/` (tìm, thay, thanh tìm, loại dấu thao tác ở `activity-marks.ts` và bộ thử), `app/src/app/StudioPage.svelte` (gắn thanh, phím), `vi.json` (khối `studio.find.*`), `app/tests/editor.spec.js`, một dòng nợ hình. Chạy thẳng trên Chương thật vì chỉ dùng trình soạn, không cần lệnh lõi (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- Hình theo `docs/thiet-ke/bang/A0-Trang-tong.dc.html`, khối «Tìm trong tài liệu»: ô tìm, ô đếm, ‹ ›, menu «⋯», «Thay…» mở hàng thay.
- **Ô đếm** theo bản sao: «1 / 4 kết quả trong ‹tên Chương›»; ô tìm trống thì «Nhập chữ cần tìm»; không có thì «Không có kết quả trong ‹tên Chương›». Bảng ca chỉ ghi phần số.
- **Phím:** Ctrl+F mở tìm, Ctrl+H mở kèm hàng thay; Enter và Shift+Enter đi tới, lùi, quay vòng ở hai đầu; Esc khi focus ở trong thanh thì đóng và đặt con trỏ ở đầu chỗ khớp đang xem; focus ở vùng viết thì Esc không đóng thanh, không dời con trỏ; menu «⋯» hay hộp hỏi đang mở thì Esc đóng lớp đó trước (chốt 22/12 18:40). Có vùng chọn trên một đoạn thì điền sẵn vào ô tìm.
- **«Phân biệt hoa thường»** (Alt+C) là mục bật tắt trong menu «⋯» «Tùy chọn tìm», tắt sẵn, như bản sao. «Chỉ khớp cả từ» của bản sao không làm ở phiếu này: bỏ mục đó, ghi ở «Chỗ lệch bản sao».
- «Thay tất cả…» luôn hỏi: số chỗ và số chỗ khác hoa thường. Một chỗ là khác hoa thường khi **grapheme đầu** của khoảng khớp khác hoa thường với grapheme đầu của ô tìm: ô «ông sáu» gặp «Ông Sáu» thì tính, gặp «ông Sáu» thì không. Mục đích là báo chỗ mất chữ hoa đầu câu, đầu tên.
- Mỗi lượt thay đi qua đường sửa thường của trình soạn để tự lưu và đếm tiếng nhận đúng. Dấu thao tác không theo phím bấm trước đó: chữ thay khác rỗng là `paste` ([P-E58](P-E58-thay-hang-loat-khong-tinh-chu-go.md), chủ dự án chốt 29/12), rỗng là `delete`; không thêm loại mới. Lệnh thay tự kiểm trình soạn còn sửa được, vì gọi bằng mã vẫn đổi được Doc chỉ đọc. Không thêm thư viện.

## Miền hỗ trợ

- Trong miền: MHT-12 (NFC, NFD, emoji ghép; U+00A0 là ký tự khác khoảng trắng thường); Telex, VNI.
- Ngoài miền: tìm không dấu, tìm gần đúng, biểu thức mẫu; tìm qua nhiều Chương; kết quả vắt qua hai đoạn; ngôn ngữ viết phải sang trái.

## Tiến độ

- [x] Kế hoạch được xác nhận
- [x] Ca đỏ theo Bảng ca
- [x] Tìm, đi tới, tô
- [x] Thay, thay tất cả, hoàn tác
- [x] Bộ kiểm đầy đủ, ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu và 20 ca của Bảng ca, phần so khớp thử bằng Node, phần trình soạn bằng Playwright.
- [x] Sau thay tất cả và tự lưu, mở lại Chương: đúng chữ, ID các đoạn không đổi.
- [x] Đóng thanh thì không còn chữ nào bị tô; nội dung lưu không chứa dấu vết tô.
- [x] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm` ở `docs/quy-trinh/phien-code.md` mục 4 và bộ thử Node, Playwright của `app/` đạt; CI xanh. (PR #572, duyệt Đạt vòng 1, CI 5/5 sau một lần chạy lại Windows, gộp `513510b` 22/12)
- [ ] **Người kiểm:** gõ Telex và VNI trong ô tìm trên Windows, Ctrl+F và Ctrl+H mở đúng thanh của Lilikan, thay một tên trong Chương thật. (chờ người kiểm)

## Không làm

Tìm toàn kho; tìm không dấu trong Chương; «Chỉ khớp cả từ»; lịch sử tìm; thanh định dạng ([P-B75](P-B75-thanh-dinh-dang-va-chen-ky-hieu.md)).

## Bàn giao

- **Đã đọc:** 12/12 mục bước, 12/12 mục phiếu, 1/1 mục `ma-ts`. Đọc thêm: A0 dòng 344–348, 4039–4044 (màu, hành vi nút); `word-count.ts` (đếm tiếng khi thay nhiều chỗ); `ui/overlay` (hộp, menu dùng lại); báo cáo mô phỏng #564.
- **Đã xong:** Ctrl+F, Ctrl+H ở Soạn thảo mở thanh tìm; tìm, đi tới, thay một, thay tất cả có hỏi trước, hoàn tác một bước. Ba điều kiện duyệt kế hoạch đã làm:
  1. Ca 6 (có dấu cách) và cả hai loại ngắt của ca 15 đỏ trên bản thô; «ế» trong «İế» là `[1, 2)`; Mục tiêu 4 chỗ, 3 chỗ khác hoa thường.
  2. Ctrl+Z qua giao diện, chữ gõ sát trước và sát sau lượt thay; lưu rồi mở lại đúng chữ, đúng ID, không vết tô.
  3. Không thay khi đang ghép chữ (ô tìm, ô thay, vùng viết), khi chỉ đọc; tự lưu xong lúc hộp mở vẫn thay một lần rồi lưu.
- **Ca đỏ:** trên bản thô 18/32 ca Playwright và 6/10 ca Node đỏ. Hồi quy, xanh cả trên bản thô: 4, 8, 13, 14, 17, 20 và ca 6, 15 không có dấu cách; ca 11 thử chung với ca 10. Gỡ riêng từng chốt chặn ghép chữ thì ca 9, 16 đỏ.
- **Kiểm:** Playwright 434 ca (32 ca mới), Node 174, ba lệnh `pnpm`, `cargo fmt`, `clippy`, `cargo test`, `kiem_tra.py`, `kiem_hop_dong.py`, `tools/check_*.py` đạt. Do máy thử: 8 ca `scrollbar` cần chỉ đúng bản Chromium có sẵn, 3 ca `rebuild_faults` đỏ khi chạy bằng root; cả 11 xanh khi chạy lại đúng điều kiện. CI xem trên PR. Người kiểm còn chờ: Telex, VNI và Ctrl+F, Ctrl+H trên Windows.
- **Ngoài Phạm vi sửa** (đã được đồng ý ở duyệt kế hoạch): `ui/overlay/menu.ts`, `MenuList.svelte` thêm mục bật tắt; `ui/token/tokens.css` thêm màu tô. Thêm ngoài hai màu đã duyệt: `--color-on-find-current`, vì chữ sáng trên màu tô tối khó đọc.
- **Chỗ lệch bản sao** (A0, canvas `1797928071-7cbb`):
  - Bỏ mục «Chỉ khớp cả từ», theo phiếu.
  - Ô thay rộng 192 px (bản sao 190), ô nhập cao 32 px (bản sao 34), theo token.
  - Thanh dính ở mép trên khi cuộn, vì màn hiện cuộn cả trang.
  - Chỗ tô ở giao diện tối dùng chữ của giao diện, không dùng `#26382C`.
  - Hộp hỏi «Thay tất cả?» không có hình trong bản sao, dùng `Dialog` sẵn có.
- **Còn mở:** P-B63 (#570) cũng sửa `StudioPage.svelte`; PR gộp sau trộn lại chỗ gắn thanh và phím. Một dòng ở nợ hình.
- **Tiêu hao:** % hạn mức không đọc được từ phiên; 1 phiên (kế hoạch và mã); ngữ cảnh cao nhất chưa đo được, ước khoảng 150k.

**Câu hỏi cho chủ dự án:** đã chốt 22/12 18:40.
1. Esc: giữ như đã làm, ghi ở Hợp đồng.
2. Chữ thay có ký tự không hợp lệ: thêm câu «Chữ thay chứa ký tự không hợp lệ.» dưới ô, nối bằng `aria-describedby`; làm ở lượt bổ sung.

**Để lượt bổ sung** (Nên sửa của vòng 1): Ctrl+A rồi Ctrl+F trong Chương một đoạn phải điền sẵn ô tìm; Ctrl+Y, Ctrl+Shift+Z chạy được khi focus ở nút Thay; không có kết quả thì hai nút thay mờ hoặc báo «Không có kết quả để thay»; ca giao diện cho chuỗi hoàn tác hai bước của ca 18; câu báo ở mục 2 trên.
