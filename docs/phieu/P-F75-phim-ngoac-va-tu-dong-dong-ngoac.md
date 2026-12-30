# P-F75 · Ctrl cùng dấu ngoặc để bọc chữ đang bôi; gõ dấu mở thì có luôn dấu đóng

- **Tạo lúc** 2026-12-30 21:25 (UTC+07:00)
- **Ảnh hưởng đến** vùng viết, danh sách phím tắt, Cài đặt › Soạn thảo.
- **Bản sửa của** Không có. Chủ dự án yêu cầu 30/12 21:05. Thanh nổi khi bôi chữ đã có năm loại ngoặc ([P-F03](P-F03-don-soan-thao-sau-doi-chieu.md), Phần 2); chưa có phím và chưa tự đóng.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Danh mục, UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-F03](P-F03-don-soan-thao-sau-doi-chieu.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F75`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/editor/format.ts` | dòng 1–200 | 1–200 | 854 |
| 2 | `app/src/lib/editor/format-items.ts` | dòng 55–95 | 55–95 | 138 |
| 3 | `app/src/lib/editor/create-editor.ts` | dòng 150–349 | 150–349 | 695 |
| 4 | `app/src/lib/features/settings-general/shortcuts.ts` | dòng 1–150 | 1–150 | 701 |
| 5 | `docs/phieu/P-F03-don-soan-thao-sau-doi-chieu.md` | dòng 65–100 | 65–100 | 593 |
| 6 | `docs/thiet-ke/van-ban/P10b-Danh-muc-cai-dat.md` | dòng 36–46 | 36–46 | 307 |

## Mục tiêu

Bôi «gió chướng», bấm Ctrl cùng phím «(»: thành «(gió chướng)», chữ vẫn đang bôi. Không bôi gì mà gõ «(»: hiện «()», con trỏ ở giữa; viết xong bên trong, gõ «)» thì con trỏ bước qua dấu có sẵn, không ra hai dấu.

## Bất biến

1. **Không tự thêm dấu khi bộ gõ tiếng Việt đang ghép chữ,** và không coi phím của bộ gõ là dấu ngoặc: Telex dùng `[`, `]`, `{`, `}` để gõ ơ, ư.
2. Chữ dán vào, chữ kéo thả, thay hàng loạt: giữ đúng từng ký tự, không thêm dấu.
3. Một lần bấm là một bước Hoàn tác. Hoàn tác không bao giờ để lại nửa cặp dấu do app thêm.
4. App chỉ bước qua hay xóa kèm dấu đóng **do chính nó vừa thêm**; dấu tác giả tự gõ thì không đụng.

## Các cặp dấu

| Phím | Cặp | Bọc bằng Ctrl | Tự đóng khi gõ |
|---|---|---|---|
| ( | ( ) | có | có |
| [ | [ ] | có | có |
| { | { } | có | có |
| " | “ ” | có | có |
| ' | ‘ ’ | có | có, trừ khi đứng ngay sau chữ cái hay chữ số |
| < | « » | có | không: người viết còn dùng < > làm ký hiệu |
| « “ ‘ 「 『 《 〈 【 | dấu đóng của nó | không có phím riêng | có |

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai ca ở Mục tiêu, đủ mọi dòng của bảng cặp dấu | như Mục tiêu |
| 2 | Bấm lại đúng phím đó khi chữ vừa bọc còn đang bôi | bỏ cặp dấu, chữ vẫn bôi. Bôi cả hai dấu rồi bấm cũng vậy |
| 3 | Ctrl cùng dấu ngoặc khi không bôi gì | chèn cả cặp, con trỏ ở giữa |
| 4 | Bôi có khoảng trắng hai đầu; bôi qua nhiều đoạn; bôi chữ đậm | như nút Ngoặc ở thanh nổi (P-F03, Phần 2, ca 2, 10) |
| 5 | Gõ dấu mở ngay **trước** một chữ: «▏gió» (▏ là con trỏ) | chỉ ra dấu mở, không thêm dấu đóng. Tự đóng khi bên phải là khoảng trắng, hết đoạn, dấu câu hay dấu đóng khác |
| 6 | Gõ `"` ngay sau chữ: «đi rồi▏» | là dấu **đóng** ”, không thêm dấu nào |
| 7 | «don't», «l'homme» | một dấu ’, không ra cặp; bộ đếm tiếng không đổi |
| 8 | «(» rồi Backspace ngay | mất cả hai dấu. Đã gõ chữ bên trong thì Backspace xóa như thường |
| 9 | «(» rồi viết, đi chỗ khác, quay lại gõ «)» trước dấu có sẵn | thêm dấu như thường: app chỉ bước qua khi con trỏ chưa rời cặp |
| 10 | Lồng nhau: `"` rồi `(`, viết, gõ `)` rồi `"` | bước qua từng dấu, ra «“(chữ)”» |
| 11 | Đang bôi chữ mà gõ «(» không kèm Ctrl | thay chữ đang bôi như nay, rồi tự đóng; muốn bọc thì dùng Ctrl |
| 12 | Unikey và bộ gõ tiếng Việt của Windows, Telex: gõ «tơ», «tư» bằng phím `[`, `]`; VNI; gõ chữ có dấu bên trong ngoặc | ra đúng chữ, không có dấu ngoặc lạ, dấu đóng còn nguyên |
| 13 | Dán «("abc»; kéo thả chữ; Thay tất cả | giữ nguyên từng ký tự |
| 14 | Enter khi con trỏ ở giữa cặp trống | xuống đoạn như thường, hai dấu tách về hai đoạn; Hoàn tác về như cũ |
| 15 | Khung chỉ đọc; ô tìm, ô tên | không làm gì; ô nhập ngoài vùng viết giữ như nay |
| 16 | Tắt «Tự đóng ngoặc» | gõ ra đúng một dấu; phím Ctrl vẫn bọc |
| 17 | Kiểu ngoặc kép đặt «Thẳng» | `"` và `'` giữ dấu thẳng, vẫn tự đóng thành cặp |
| 18 | Chương 20.000 tiếng | gõ dấu mở không chậm hơn gõ một chữ thường |

## Phạm vi sửa

`app/src/lib/editor/`, `app/src/lib/features/settings-general/` (`shortcuts.ts`, `vi.json`), `app/src/lib/features/settings-writing/` (hai dòng), `app/src/lib/i18n/vi.json`, `app/src/app/DocPane.svelte` (truyền thiết lập), `app/tests/`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (`ed.auto_pair`, `ed.quote_style` ở `[setting.local]`, phiếu cho phép); tệp sinh; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không migration, không lệnh mới.

## Hợp đồng

- Bọc bằng Ctrl gọi **đúng lệnh `wrap`** của thanh nổi, thêm phần bỏ cặp (ca 2) để nút ở thanh nổi cũng dùng được. Menu Ngoặc ghi kèm phím.
- Nhận phím theo **ký tự** (`event.key`), không theo vị trí phím, để đúng trên mọi bàn phím. Với bàn phím Mỹ: Ctrl+Shift+9, Ctrl+[, Ctrl+Shift+[, Ctrl+Shift+', Ctrl+', Ctrl+Shift+,. Không đụng Ctrl+1…9, Ctrl+, và Ctrl+\ đang có.
- Các phím này vào nhóm «Định dạng» của danh sách phím tắt.
- Tự đóng đặt ở `handleTextInput` của trình soạn, **không** bật `enableInputRules`: những thứ khác tác giả gõ (`*…*`, `---`) vẫn giữ nguyên theo A14.
- Dấu do app thêm được nhớ bằng decoration hay trạng thái của plugin, đi theo giao dịch; quên khi con trỏ rời cặp, khi đổi tài liệu. Không ghi dấu vết nào vào bản văn hay kho.
- `ed.auto_pair`: bật sẵn. `ed.quote_style`: `curly` («Cong», sẵn), `straight` («Thẳng»), theo P10b hàng «Kiểu ngoặc kép». Đổi trong Cài đặt thì áp ngay cho khung đang mở.
- [P-E57](P-E57-cai-dat-soan-thao-that.md) đang chờ làm nhóm Soạn thảo của Cài đặt: chưa gộp thì phiếu này đặt hai dòng vào nhóm đó khi nó đã chạy thật, hoặc để P-E57 nối; bên gộp sau làm.
- Khoảng trắng không ngắt dòng của ngoặc kiểu Pháp: không thêm.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Telex, VNI bằng Unikey và bộ gõ của Windows; bàn phím Mỹ, Pháp, Đức; sáu chủ đề.
- **Ngoài miền:** đổi hàng loạt dấu thẳng đã có trong bài; tự đổi «...» thành «…»; đặt cặp dấu riêng; chữ viết từ phải sang trái.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Bọc và bỏ bọc bằng phím: ca 1 đến 4
- [ ] Tự đóng: ca 5 đến 14, 18
- [ ] Hai thiết lập: ca 16, 17
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca. Ca 12 trong bộ thử bằng chuỗi sự kiện ghép chữ như các ca Telex sẵn có.
- [ ] Bộ thử của trình soạn và thanh nổi đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** gõ thật ca 1, 5 đến 8, 12 trên Windows bằng Unikey, Telex.

## Không làm

Đổi bộ định dạng vai trò (A14).

## Bàn giao

Điền trước khi mở PR.
