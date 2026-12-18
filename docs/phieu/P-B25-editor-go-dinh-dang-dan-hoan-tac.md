# P-B25 · Editor Việt–Anh: gõ, định dạng, dán và hoàn tác trên Chương thật

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** `app/src/lib/editor/`, ca nghiệm thu KT-ED-01, KT-ED-02 của tài liệu 03.
- **Bản sửa của** Không có. Dự kiến «Hoàn thiện editor Việt–Anh theo 03» (09/12), viết 18/12 và tách hai phiếu: phiếu này và [P-B51](P-B51-sao-chep-va-xuat-chuong-tu-soan-thao.md).

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** Codex (nguyenvanhoang0)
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
- [x] Dán văn bản thuần (Ctrl+Shift+V) bỏ định dạng, giữ ranh giới đoạn và dòng trống từ cả đoạn rỗng tường minh lẫn HTML do trình duyệt tạo. Kiểm phím thật trên Chromium khi Clipboard chỉ có HTML. Dán thuần phần chép chỉ có dấu phân cảnh giữ bản văn và vùng chọn.
- [x] Mỗi lần dán là một bước hoàn tác; hoàn tác rồi làm lại trả đúng nội dung trước và sau.
- [x] Lượt dán có surrogate lẻ hoặc ký tự điều khiển ngoài MHT-12 giữ nguyên bản văn và vùng chọn.
- [ ] **Người kiểm:** trên Windows, gõ Telex và VNI qua Unikey giữa câu và gõ đè vùng chọn trên Chương thật, dán một đoạn từ Word; ghi bộ gõ và phiên bản. (chờ người kiểm)
- [ ] **Người kiểm:** trên Windows/WebView2 với quyền mặc định của Lilikan, Ctrl+Shift+V từ Clipboard chỉ có HTML đưa vào ba đoạn «Trước», rỗng, «Sau», giữ Unicode gốc và hoàn tác bằng một Ctrl+Z. Ghi phiên bản WebView2 và việc có yêu cầu cấp quyền. (chờ người kiểm)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

Theo [quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/376#issuecomment-7829998313), Enter ở mục danh sách, tạo danh sách và trích dẫn, và giữ đích liên kết khi dán chuyển sang [đề xuất phiếu đổi hợp đồng lưu #383](https://github.com/nguyenvanhoang0/Lilikan/issues/383).

## Không làm

Tìm và thay (ED-04); xuất, sao chép toàn Chương (P-B51); neo Wiki (ED-09); hiệu năng (ED-13); ngôn ngữ ngoài Việt và Anh.

## Bàn giao

- **Đã đọc** 12/12 mục bước đầu + 5/5 mục phiếu, 1/1 mục TypeScript và 6/6 mục sửa theo góp ý. Đọc báo cáo vòng 1 và các quyết định trên #376. Đối chiếu 17 §5.2, §6.8, hai lược đồ và vùng viết T1. Xem nơi đọc Clipboard, ghi lịch sử và bộ thử để tái hiện lỗi.
- **Đã xong** Ctrl+Shift+V nhận Clipboard chỉ có HTML ngay cả khi sự kiện dán thiếu định dạng. Khôi phục dòng trống trước khi phân tích HTML. Lượt đọc bị từ chối, dữ liệu đến sau một lần sửa, hoặc kết quả rỗng giữ nguyên vùng chọn và bản văn. Mỗi lượt dán có nội dung dùng một bước hoàn tác, giữ Unicode và ID khi làm lại.
- **Kiểm** `pnpm exec playwright test tests/editor.spec.js -g 'P-B25 R1'` trên Chromium kiểm phím thật, đoạn rỗng, mỗi lượt hoàn tác, Clipboard rỗng, quyền và lượt đọc đến muộn. Mã cũ đỏ 5 ca, xanh hồi quy 3 ca. Bản sửa đạt 8/8 ca. Xem CI của đầu nhánh trên PR.
- **Đã gộp** PR #376 (`67c4391`), lethihaha Đạt vòng 2 trên `b01399b`, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50254351949).
- **Còn mở** Người kiểm chạy Telex/VNI, Word trên Chương thật và Ctrl+Shift+V trên Windows/WebView2 với quyền mặc định. Chromium tự động kiểm ở hai hệ điều hành. Hợp đồng lưu mở rộng theo [#383](https://github.com/nguyenvanhoang0/Lilikan/issues/383).
- **Tiêu hao** 3 phiên. Hạn mức 5 giờ trước → sau và ngữ cảnh đỉnh không có số đo.
- **Chỗ lệch bản sao** T1 `1797521026-cef4` có lề dọc 14 px quanh dấu phân cảnh. Editor dùng `--space-6`. Ca Playwright đo tâm và hai khoảng cách ở 760 và 1.200 px. Đối chiếu WebView2 theo [nợ hình](../phat-trien/Lilikan-No-hinh.md).

**Tự kiểm** Đã đọc quyết định trên phiếu và PR. Ca đỏ chạm phím thật, bộ đọc HTML và giao dịch trước khi sửa. Sửa tại đường lấy và đọc Clipboard. Ca đã chốt về Windows/WebView2 còn ở lượt Người kiểm.

### Câu hỏi cho chủ dự án

Phạm vi lược đồ đã chốt trên PR #376. Các câu hỏi về nút, dấu và lưu lại theo [#383](https://github.com/nguyenvanhoang0/Lilikan/issues/383).
