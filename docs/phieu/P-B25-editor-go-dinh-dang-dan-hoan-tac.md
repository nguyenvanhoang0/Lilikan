# P-B25 · Editor Việt–Anh: gõ, định dạng, dán và hoàn tác trên Chương thật

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** `app/src/lib/editor/`, ca nghiệm thu KT-ED-01, KT-ED-02 của tài liệu 03.
- **Bản sửa của** Không có. Dự kiến «Hoàn thiện editor Việt–Anh theo 03» (09/12), viết 18/12 và tách hai phiếu: phiếu này và [P-B51](P-B51-sao-chep-va-xuat-chuong-tu-soan-thao.md).

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** M · **Hạng** Thường · **Trạng thái** dang_lam · **Nhận** Codex (nguyenvanhoang0)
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

Một Chương Việt thật khoảng 2.000 tiếng đi trọn phần gõ và dán của KT-ED-01, KT-ED-02: gõ Telex/VNI giữa câu, gõ đè vùng chọn, Enter và Backspace quanh danh sách, trích dẫn, dấu phân cảnh đúng ED-01; dán từ Word và trang web giữ chữ nghiêng, danh sách, liên kết, ranh giới đoạn, bỏ định dạng ngoài lược đồ; mỗi lần dán hoàn tác bằng một Ctrl+Z.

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
- [ ] Bàn phím và cấu trúc (ED-01, ED-02)
- [x] Dán và hoàn tác (ED-03)
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Enter ở cuối mục danh sách tạo mục mới; Enter ở mục trống thoát danh sách; Backspace ở đầu đoạn sau dấu phân cảnh chọn dấu trước (mặc định `select`).
- [x] Dán HTML mẫu từ Word (chữ nghiêng, danh sách hai cấp, liên kết, «ế» NFD, emoji 👩‍👩‍👧): lưu ra JSON đúng lược đồ, chữ giữ nguyên từng điểm mã, không còn thẻ ngoài lược đồ.
- [x] Dán văn bản thuần (Ctrl+Shift+V): không mang định dạng, ranh giới đoạn theo dòng trống.
- [x] Mỗi lần dán là một bước hoàn tác; hoàn tác rồi làm lại trả đúng nội dung trước và sau.
- [ ] **Người kiểm:** trên Windows, gõ Telex và VNI qua Unikey giữa câu và gõ đè vùng chọn trên Chương thật, dán một đoạn từ Word; ghi bộ gõ và phiên bản. (chờ người kiểm)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Tìm và thay (ED-04); xuất, sao chép toàn Chương (P-B51); neo Wiki (ED-09); hiệu năng (ED-13); ngôn ngữ ngoài Việt và Anh.

## Bàn giao
