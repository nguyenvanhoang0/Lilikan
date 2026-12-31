# P-F75 · Đang bôi chữ mà gõ dấu ngoặc thì bọc chữ đó; không bôi thì có luôn dấu đóng

- **Tạo lúc** 2026-12-30 21:25 (UTC+07:00)
- **Ảnh hưởng đến** vùng viết, Cài đặt › Soạn thảo.
- **Bản sửa của** Không có. Chủ dự án yêu cầu 30/12 21:05; 21:11 chốt bỏ Ctrl: đang bôi chữ thì gõ thẳng dấu ngoặc. Thanh nổi khi bôi chữ đã có năm loại ngoặc ([P-F03](P-F03-don-soan-thao-sau-doi-chieu.md), Phần 2); chưa gõ thẳng được và chưa tự đóng. TL sửa 30/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2130.md). TL sửa 31/12 theo mô phỏng [#1531](https://github.com/nguyenvanhoang0/Lilikan/pull/1531). TL chốt 31/12 theo mô phỏng vòng 2 [#1554](https://github.com/nguyenvanhoang0/Lilikan/pull/1554).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Danh mục, UI/UX · **Mô phỏng** #1554 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-F03](P-F03-don-soan-thao-sau-doi-chieu.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F75`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/editor/format.ts` | dòng 1–183 | 1–183 | 790 |
| 2 | `app/src/lib/editor/format-items.ts` | dòng 55–95 | 55–95 | 138 |
| 3 | `app/src/lib/editor/create-editor.ts` | dòng 150–349 | 150–349 | 760 |
| 4 | `docs/phieu/P-F03-don-soan-thao-sau-doi-chieu.md` | dòng 65–100 | 65–100 | 593 |
| 5 | `docs/thiet-ke/van-ban/P10b-Danh-muc-cai-dat.md` | dòng 36–46 | 36–46 | 307 |
| 6 | `app/src/lib/editor/extensions.ts` | dòng 338–371 | 338–371 | 144 |
| 7 | `app/src/lib/editor/create-editor.ts` | dòng 32–72 | 32–72 | 276 |
| 8 | `app/src/lib/editor/SelectionBar.svelte` | dòng 74–89 | 74–89 | 23 |
| 9 | `app/src/lib/ui/overlay/Floating.svelte` | dòng 82–85 | 82–85 | 35 |
| 10 | `app/src/lib/ui/overlay/Floating.svelte` | dòng 193–210 | 193–210 | 54 |

## Mục tiêu

Bôi «gió chướng», gõ «(»: thành «(gió chướng)», chữ vẫn đang bôi. Không bôi gì mà gõ «(»: hiện «()», con trỏ ở giữa; viết xong bên trong, gõ «)» thì con trỏ bước qua dấu có sẵn, không ra hai dấu.

## Bất biến

1. **Không tự thêm dấu khi bộ gõ tiếng Việt đang ghép chữ,** và không coi phím của bộ gõ là dấu ngoặc: Telex dùng `[`, `]`, `{`, `}` để gõ ơ, ư.
2. Chữ dán vào, chữ kéo thả, thay hàng loạt: giữ đúng từng ký tự, không thêm dấu.
3. Một lần bấm là một bước Hoàn tác. Hoàn tác không bao giờ để lại nửa cặp dấu do app thêm.
4. App chỉ bước qua hay xóa kèm dấu đóng **do chính nó vừa thêm**; dấu tác giả tự gõ thì không đụng, trừ ca 2, khi tác giả bôi cả hai dấu.

## Các cặp dấu

| Phím | Cặp | Đang bôi chữ thì bọc | Không bôi thì tự đóng |
|---|---|---|---|
| ( | ( ) | có | có |
| [ | [ ] | có | có |
| { | { } | có | có |
| " | “ ” | có | như dòng dưới |
| ' | ‘ ’ | có | có, khi nó là dấu **mở** theo luật ở Hợp đồng; sau chữ, số, dấu câu hay dấu đóng thì ra ’ |
| < | « » | có | không: người viết còn dùng < > làm ký hiệu |
| « “ ‘ 「 『 《 〈 【 | dấu đóng của nó | có | có |

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai ca ở Mục tiêu, đủ mọi dòng của bảng cặp dấu | như Mục tiêu |
| 2 | Gõ lại đúng phím đó khi chữ vừa bọc còn đang bôi | bỏ cặp dấu, chữ vẫn bôi. Bôi cả hai dấu rồi gõ cũng vậy |
| 3 | Đang bôi mà gõ dấu **đóng**, hay phím khác không có trong bảng | thay chữ đang bôi như nay |
| 4 | Bôi có khoảng trắng hai đầu; bôi qua nhiều đoạn; bôi chữ đậm | như nút Ngoặc ở thanh nổi (P-F03, Phần 2, ca 2, 10) |
| 5 | Gõ dấu mở ngay **trước** một chữ hay một dấu mở khác: «▏gió», «▏(» (▏ là con trỏ) | chỉ ra dấu mở, không thêm dấu đóng. Tự đóng khi bên phải là khoảng trắng, hết đoạn, dấu câu hay dấu đóng khác |
| 6 | Gõ `"` ngay sau chữ, hay sau dấu câu: «đi rồi▏», «“Đi đi.▏», «“Thật sao?▏», kể cả khi app không còn nhớ cặp hay đã tắt «Tự đóng ngoặc» | là dấu **đóng** ”, không thêm dấu nào |
| 6b | Menu «Chèn» › «Ngoặc kép mở», «Ngoặc kép đóng»…, có và không có vùng bôi | đúng một ký tự như nay, không ra cặp, không bọc |
| 7 | «don't», «l'homme» | một dấu ’, không ra cặp; bộ đếm tiếng không đổi |
| 8 | «(» rồi Backspace ngay | mất cả hai dấu. Đã gõ chữ bên trong thì Backspace xóa như thường |
| 9 | «(» rồi viết, đi chỗ khác, quay lại gõ «)» trước dấu có sẵn | thêm dấu như thường: app chỉ bước qua khi con trỏ chưa rời cặp |
| 10 | Lồng nhau: `"` rồi `(`, viết, gõ `)` rồi `"` | bước qua từng dấu, ra «“(chữ)”» |
| 11 | Muốn thay hẳn chữ đang bôi bằng một dấu ngoặc | xóa rồi gõ. Gõ nhầm thì Ctrl+Z một lần là về chữ cũ, còn đang bôi |
| 12 | Unikey và bộ gõ tiếng Việt của Windows, Telex: gõ «tơ», «tư» bằng phím `[`, `]`, cả khi **đang bôi chữ**; VNI; gõ chữ có dấu bên trong ngoặc | ra đúng chữ (đang bôi thì «ơ» thay chữ đó như nay), không có dấu ngoặc lạ, dấu đóng còn nguyên |
| 13 | Dán «("abc»; kéo thả chữ; Thay tất cả | giữ nguyên từng ký tự |
| 14 | Enter khi con trỏ ở giữa cặp trống | xuống đoạn như thường, hai dấu tách về hai đoạn, app quên cặp đó; Hoàn tác một lần về «(▏)», lần nữa về trống |
| 15 | Khung chỉ đọc; ô tìm, ô tên | không làm gì; ô nhập ngoài vùng viết giữ như nay |
| 16 | Tắt «Tự đóng ngoặc» | gõ ra đúng một dấu; đang bôi thì vẫn bọc |
| 17 | Kiểu ngoặc kép đặt «Thẳng» | `"` và `'` giữ dấu thẳng, vẫn tự đóng thành cặp; đang bôi thì bọc bằng dấu thẳng. Gõ `"` hay `'` khi đang bôi chữ đã có cặp cùng loại, cong hay thẳng, thì bỏ cặp đó |
| 18 | Chương 20.000 tiếng | gõ dấu mở không chậm hơn gõ một chữ thường |
| 18b | Đang chọn dấu phân cảnh mà gõ `(` | dấu phân cảnh còn nguyên; `(` vào đoạn kế bên như nay, tự đóng theo ca 5 |
| 19 | Thanh nổi chỉ có B, I, Ngoặc (Timeline tắt, bản thảo rời) | rộng vừa đủ các nút, không thừa khoảng trống bên phải; nay bị kéo tới bề rộng tối thiểu của lớp nổi chung |
| 20 | Màn mẫu «Cảnh ở nơi đang viết» ở Danh mục màn | dùng đúng thanh nổi chung (B, I, Ngoặc, «Tạo cảnh từ vùng chọn…»), không còn thanh cũ «Đoạn đang chọn» |

## Phạm vi sửa

`app/src/lib/editor/`, `app/src/lib/features/settings-writing/` (hai dòng), `app/src/lib/i18n/vi.json`, `app/src/app/DocPane.svelte` (truyền thiết lập), `app/src/lib/features/scene-forms/SceneFromTextSample.svelte` (ca 20), `app/src/lib/ui/overlay/Floating.svelte` (ca 19: cho nơi dùng bỏ bề rộng tối thiểu, mặc định như nay), `app/tests/`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (`ed.auto_pair`, `ed.quote_style` ở `[setting.local]`, phiếu cho phép); tệp sinh; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không migration, không lệnh mới.

## Hợp đồng

- Bọc gọi **đúng lệnh `wrap`** của thanh nổi, thêm phần bỏ cặp (ca 2) để nút ở thanh nổi cũng dùng được. Chú giải của nút Ngoặc ghi «Gõ ( [ " khi đang bôi chữ».
- Bọc và tự đóng cùng đặt ở `handleTextInput` của trình soạn, nhận theo **chữ được gõ ra** nên đúng trên mọi bàn phím; không có phím tắt mới, không đụng danh sách phím tắt. Phần này **không** bật `enableInputRules`: những thứ khác tác giả gõ (`*…*`, `---`) vẫn giữ nguyên theo A14.
- **Chiều của `"` và `'`** xét theo ký tự bên trái, dùng cho cả khi tắt tự đóng: đầu đoạn, khoảng trắng, dấu mở, gạch ngang (- – —) thì là dấu mở; còn lại, kể cả . , ! ? …, là dấu đóng.
- Menu «Chèn» đang chèn bằng cách chạy qua `handleTextInput`, hàm này không nhận tham số riêng: bật một cờ của chính trình soạn đó quanh lời gọi `typeText`, tắt trong `finally` (ca 6b). `sceneBreakTyping` nay tự chèn rồi trả `true` nên phần sau không chạy: đổi thành chỉ dời con trỏ sang đoạn kế bên, rồi chữ đi qua phần ngoặc như mọi chỗ (ca 18b).
- «Chữ, số» xét bằng `\p{L}`, `\p{N}`, `\p{M}`: chữ có dấu ở dạng tổ hợp không thành dấu câu.
- Dấu do app thêm được nhớ bằng decoration hay trạng thái của plugin, đi theo giao dịch; quên khi con trỏ rời cặp, khi đổi tài liệu. Không ghi dấu vết nào vào bản văn hay kho.
- `ed.auto_pair`: bật sẵn. `ed.quote_style`: `curly` («Cong», sẵn), `straight` («Thẳng»), theo P10b hàng «Kiểu ngoặc kép». `DocEditor` nhận hai giá trị này qua prop và áp ngay khi prop đổi; ca 16, 17 kiểm qua prop.
- **Nối Cài đặt thật là việc của [P-E57](P-E57-cai-dat-soan-thao-that.md)** (nhóm Soạn thảo nay chỉ chạy trong bộ nhớ). Phiếu này đặt hai dòng ở màn mẫu và khai khóa. P-E57 đã gộp trước thì nối luôn ở đây.
- Ca 19: `Floating` thêm `autoWidth`, mặc định tắt. #1425 (`SceneFromTextSample.svelte`), #1435, #1410 (`DocPane.svelte`), #1487, #1497 (`danh_muc_ma.toml`): bên gộp sau lấy `main`.
- Khoảng trắng không ngắt dòng của ngoặc kiểu Pháp: không thêm.
- Ca 19, 20: chủ dự án báo 30/12 21:16 thấy hai thanh khác nhau. Màn mẫu là nơi duy nhất còn thanh cũ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Telex, VNI bằng Unikey và bộ gõ của Windows; bàn phím Mỹ, Pháp, Đức; sáu chủ đề.
- **Ngoài miền:** đổi hàng loạt dấu thẳng đã có trong bài; tự đổi «...» thành «…»; đặt cặp dấu riêng; chữ viết từ phải sang trái.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Bọc và bỏ bọc: ca 1 đến 4, 11
- [x] Tự đóng: ca 5 đến 14, 18
- [x] Hai thiết lập: ca 16, 17
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca. Ca 12 trong bộ thử bằng chuỗi sự kiện ghép chữ như các ca Telex sẵn có.
- [x] Bộ thử của trình soạn và thanh nổi đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1565 đã duyệt Đạt.
- [ ] **Người kiểm:** gõ thật ca 1, 2, 5 đến 8, 12 trên Windows bằng Unikey, Telex.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi bộ định dạng vai trò (A14).

## Bàn giao

Đã đọc 10/10. Đọc thêm: `prosemirror-view` (lúc nào gọi `handleTextInput`), `SelectionLayer`, `SceneLayer`, `activity-marks.ts`, vì đường gõ và màn mẫu chạm tới. PR #1565.

- **Phần ngoặc** ở tệp mới `app/src/lib/editor/auto-pair.ts`. Cặp app vừa thêm nhớ trong trạng thái plugin, đi theo giao dịch, quên khi con trỏ rời cặp. Bọc gọi lệnh `wrap`; lệnh này nay bỏ được cặp nên nút ở thanh nổi cũng vậy.
- **Bộ gõ:** đang ghép thì không làm gì. Chữ do lượt ghép chốt ra cũng không ra cặp, kể cả khi bộ gõ chốt đúng ký tự `[`.
- **Dấu phân cảnh:** `sceneBreakTyping` chỉ dời con trỏ; đoạn mới và chữ vẫn là một bước Hoàn tác, một lượt báo lưu.
- **P-E57 nối:** truyền `autoPair`, `quoteStyle` vào `DocEditor`. `DocPane.svelte` chưa đổi, vì chưa có giá trị thật để truyền.
- **Kỳ vọng đổi ở `scene-forms.spec.js`** do ca 20: bản thảo rời và Timeline tắt nay có thanh định dạng, chỉ đọc có nút Chép, Tab vào nút Đậm trước. Bộ thử trình soạn và thanh nổi giữ nguyên.
- Mục lục đọc hàng 1 đổi thành 1–183, vì `format.ts` ngắn đi.
- **Sửa vòng 1:** chỉ bộ thử, mã sản phẩm giữ nguyên. Ca 9 chờ qua 200 ms sau khi có focus rồi mới nhấn Home; `mount` chờ vùng viết có focus; thêm ca 12 đọc chữ sau `compositionend`, đỏ khi bỏ chốt `fromIme`.

**Chỗ lệch bản sao:** A0 có kiểu « … » và dòng «Tự đổi ngoặc thẳng»; phiếu chỉ có Cong, Thẳng và «Tự đóng ngoặc».

**Câu hỏi cho TL**

1. Con trỏ ngay trước dấu ” app vừa thêm mà gõ `"`: đã chọn bước qua, kể cả khi bên trái là khoảng trắng hay dấu mở. Theo đúng chữ của Hợp đồng thì đó là dấu mở, sẽ ra “chữ “””.
2. Bên phải là ký hiệu không thuộc bốn loại ở ca 5 (`+`, `✦`, emoji): đã chọn không tự đóng.

**Còn mở:** Người kiểm gõ thật trên Windows; nợ hình ở `no-hinh/P-F75.md`.

**Tiêu hao:** 2 phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1565 đã gộp vào `main` qua PR ghép #1601. Hai câu ở Bàn giao: giữ như đã làm (bước qua dấu đóng app vừa thêm; bên phải là ký hiệu lạ thì không tự đóng).
