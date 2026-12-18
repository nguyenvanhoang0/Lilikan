# P-B25 · Editor Việt–Anh: gõ, định dạng, dán và hoàn tác trên Chương thật

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** `app/src/lib/editor/`, ca nghiệm thu KT-ED-01, KT-ED-02 của tài liệu 03.
- **Bản sửa của** Không có. Dự kiến «Hoàn thiện editor Việt–Anh theo 03» (09/12), viết 18/12 và tách hai phiếu: phiếu này và [P-B51](P-B51-sao-chep-va-xuat-chuong-tu-soan-thao.md).

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** Codex (nguyenvanhoang0)
- **Cần có trước** — (P-B04, P-B05, P-B10, P-B31 đã gộp); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B25`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | 2. Danh mục yêu cầu Writing Studio › dòng ED-01 | 26–26 | 91 |
| 2 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | 2. Danh mục yêu cầu Writing Studio › dòng ED-02 | 27–27 | 103 |
| 3 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | 2. Danh mục yêu cầu Writing Studio › dòng ED-03 | 28–28 | 112 |
| 4 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | 4. Ca nghiệm thu và cách đọc kết quả | 68–87 | 942 |
| 5 | `docs/phieu/P-B04-editor-toi-thieu.md` | Bàn giao | 52–126 | 2.086 |

## Mục tiêu

Một Chương Việt thật khoảng 2.000 tiếng đi trọn phần gõ và dán của KT-ED-01, KT-ED-02 trong phạm vi lược đồ editor hiện hành. Gõ Telex/VNI giữa câu, gõ đè vùng chọn và xử lý phím cạnh dấu phân cảnh theo thiết lập. Dán từ Word hoặc trang web giữ chữ nghiêng, nguyên văn và ranh giới đoạn, bỏ định dạng ngoài lược đồ. Mỗi lần dán hoàn tác bằng một Ctrl+Z.

## Phạm vi sửa

`app/src/lib/editor/` và bộ thử của nó; khóa chữ mới ở `app/src/lib/i18n/vi.json` nếu cần.

## Hợp đồng

- Nội dung lưu theo `noi_dung.schema.json`; không đổi lược đồ. Thứ gì ngoài lược đồ khi dán thì bỏ, giữ chữ.
- Giữ nguyên chuỗi Unicode tác giả nhập: dấu tổ hợp NFD, emoji ghép, khoảng trắng không ngắt U+00A0, U+202F (ED-03, ED-08). Không chuẩn hóa NFC khi dán.
- Backspace, Delete cạnh dấu phân cảnh theo thiết lập `ed.scene_break_backspace`.

## Miền hỗ trợ

Chỉ các mã MHT. Bộ gõ ngoài Telex/VNI qua Unikey và bộ gõ tiếng Việt của Windows: ngoài miền.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu (Node cho dán và lược đồ, Playwright cho phím)
- [x] Bàn phím và cấu trúc trong lược đồ hiện hành (ED-01, ED-02)
- [x] Dán và hoàn tác (ED-03)
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Backspace ở đầu đoạn sau dấu phân cảnh chọn dấu trước (mặc định `select`). Delete ở cuối đoạn trước xử lý đối xứng. Thiết lập `delete` xóa ngay.
- [x] Dán HTML mẫu Word lưu đúng lược đồ và giữ chữ nghiêng, «ế» NFD, emoji 👩‍👩‍👧 và khoảng trắng không ngắt. Danh sách hai cấp và trích dẫn giữ chữ, thứ tự và ranh giới đoạn. Liên kết giữ nhãn chữ, bỏ đích.
- [x] Dán văn bản thuần (Ctrl+Shift+V) bỏ định dạng, giữ ranh giới đoạn và dòng trống, kể cả khi Clipboard chỉ có HTML.
- [x] Mỗi lần dán là một bước hoàn tác; hoàn tác rồi làm lại trả đúng nội dung trước và sau.
- [x] Lượt dán có surrogate lẻ hoặc ký tự điều khiển ngoài MHT-12 giữ nguyên bản văn và vùng chọn.
- [ ] **Người kiểm:** trên Windows, gõ Telex và VNI qua Unikey giữa câu và gõ đè vùng chọn trên Chương thật, dán một đoạn từ Word; ghi bộ gõ và phiên bản. (chờ người kiểm)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

Theo [quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/376#issuecomment-7829998313), Enter ở mục danh sách, tạo danh sách và trích dẫn, và giữ đích liên kết khi dán chuyển sang [đề xuất phiếu đổi hợp đồng lưu #383](https://github.com/nguyenvanhoang0/Lilikan/issues/383).

## Không làm

Tìm và thay (ED-04); xuất, sao chép toàn Chương (P-B51); neo Wiki (ED-09); hiệu năng (ED-13); ngôn ngữ ngoài Việt và Anh.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 5/5 mục phiếu và 1/1 mục TypeScript.
- **Đọc thêm** 17 §5.2, §6.8, hai lược đồ, PR #28, #373 và quyết định trên #376 để đối chiếu Clipboard và cấu trúc. Tra danh mục `ed.scene_break_backspace`, quy trình Bàn giao, mẫu PR và tự duyệt. Xem `create-editor.ts`, `extensions.ts` và bộ thử để tìm nơi đọc Clipboard, cấp ID và ghi lịch sử. Xem vùng viết T1, thông tin phiên bản và `DocEditor.svelte` để ghi nợ hình.
- **Đã xong** Mỗi lượt dán là một bước hoàn tác riêng. Làm lại trả đúng cây và ID. Dán thuần từ HTML giữ dòng trống. Dán HTML mẫu Word giữ chữ nghiêng, điểm mã Unicode và ranh giới đoạn theo MHT-12. Lượt dán có Unicode lỗi bị từ chối trước khi sửa vùng chọn.
- **Kiểm** 9 ca đỏ trên mã cũ, 3 ca hồi quy xanh sẵn. Playwright 272/272 ở bộ đầu, 13/13 ca đích ở bản cuối. Ca Home/Enter cũ chập chờn 3/6 trên `main`. Rust fmt, clippy, test (1.029 đạt), kiểm hợp đồng, `tools/check_*.py`, pnpm check, lint, format:check, build và Node đều đạt.
- **Còn mở** Người kiểm chạy Telex/VNI và Word thật trên Chương thật ở Windows. Hỗ trợ đủ danh sách, trích dẫn và liên kết theo [#383](https://github.com/nguyenvanhoang0/Lilikan/issues/383).
- **Tiêu hao** 2 phiên. Hạn mức 5 giờ trước → sau và ngữ cảnh đỉnh không có số đo.
- **Chỗ lệch bản sao** T1 `1797521026-cef4`. Dấu phân cảnh nằm giữa các đoạn trong vùng viết. Bản sao dùng lề dọc 14 px, editor dùng `--space-6`. Ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md) để đối chiếu trên WebView2.

**Tự kiểm** Đã đọc quyết định trên phiếu và PR. Ca đỏ chạm lượt thay vùng chọn, định dạng hoặc thứ tự hoàn tác. Sửa tại biên Clipboard và lịch sử giao dịch. Hành vi ngoài lược đồ đã được chủ dự án chuyển sang #383.

### Câu hỏi cho chủ dự án

Phạm vi lược đồ đã chốt trên PR #376. Các câu hỏi về nút, dấu và khả năng lưu lại được theo dõi tại [#383](https://github.com/nguyenvanhoang0/Lilikan/issues/383).
