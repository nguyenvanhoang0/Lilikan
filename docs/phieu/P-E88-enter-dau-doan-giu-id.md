# P-E88 · Enter ở đầu đoạn: chữ giữ nguyên ID đoạn, cảnh không nhảy sang đoạn trống

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** trình soạn, cảnh gắn đoạn, ghi chú, điểm Viết tiếp.
- **Bản sửa của** Không có. Tách 29/12 (TL) từ mô phỏng [#1221](https://github.com/nguyenvanhoang0/Lilikan/pull/1221), hàng 13 của P-E70 cũ. **Làm sớm:** lỗi thật đang làm sai chỗ gắn cảnh, trước đây tưởng là ca thử chập chờn (cũng làm đỏ CI của #1182, #1139). TL sửa 30/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1330.md). TL sửa 31/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0530.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E88`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/editor/extensions.ts` | dòng 120–200 | 120–200 | 355 |
| 2 | `app/tests/editor.spec.js` | dòng 379–400 | 379–400 | 115 |
| 3 | `docs/phieu/P-B04-editor-toi-thieu.md` | dòng 30–60 | 30–60 | 344 |

## Mục tiêu

Cảnh «Đêm trên đò» gắn với đoạn «Hạnh bước lên cầu.». Tác giả đặt con trỏ trước chữ «Hạnh» rồi nhấn Enter để chừa một dòng: câu «Hạnh bước lên cầu.» vẫn thuộc cảnh. Nay đoạn trống mới giữ ID cũ, câu văn nhận ID mới, nên cảnh, ghi chú nhảy sang dòng trống (mô phỏng đo 10/10 lượt).

## Bất biến

1. **ID đi theo chữ.** Tách một đoạn: phần **có chữ** giữ ID; cả hai có chữ thì phần đầu giữ, như nay.
2. Mỗi ID có ở đúng một khối; mọi khối nội dung đều có ID.
3. Hoàn tác, Làm lại trả đúng cây và ID như trước thao tác; không thêm bước hoàn tác thừa.
4. Lưu lại bản không đổi chữ không tạo revision mới chỉ vì ID.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, đoạn thường | đoạn trống nhận ID mới, câu văn giữ ID, cảnh giữ đúng câu |
| 2 | Enter ở giữa đoạn; ở cuối đoạn | phần đầu giữ ID; đoạn trống phía sau nhận ID mới, như nay |
| 3 | Enter ba lần liền ở đầu đoạn | câu văn giữ ID suốt |
| 4 | Enter ở đầu tiêu đề có chữ | giữ nguyên như nay, đã đúng: xanh cả trước lẫn sau |
| 5 | Enter ở đoạn trống | đoạn đang có giữ ID, đoạn mới nhận ID mới |
| 6 | Ca 1 rồi Ctrl+Z, Ctrl+Y; Backspace nối lại | ID về đúng, cảnh còn nguyên |
| 7 | Dán một đoạn có sẵn ID trùng vào ngay trước đoạn gốc | đoạn gốc giữ ID, đoạn dán nhận ID mới, như nay |
| 8 | Đang ghép Telex ở đầu đoạn rồi Enter | chữ không mất, như ca 1 |
| 9 | Cảnh và điểm Viết tiếp ở đoạn đó | vẫn trỏ câu văn (ghi chú do P-G01 thử) |

## Phạm vi sửa

`app/src/lib/editor/extensions.ts` và bộ thử của nó, `app/tests/editor.spec.js`, một ca ở bộ thử cột Cảnh. Không Rust.

## Hợp đồng

- Sửa ở bước chọn khối giữ ID khi hai khối trùng ID sau một lần tách: xét nội dung trước vị trí. Đường dán và đường nạp nội dung giữ luật hiện tại. Lượt đổi ID của lần tách ở đầu đoạn nằm **trong cùng bước hoàn tác**, như đường dán đang làm: để ngoài lịch sử thì Ctrl+Z nối hai đoạn lại sẽ giữ ID mới và cảnh mất chỗ. Ca 6 hôm nay đang đúng, là ca hồi quy: xanh cả trước lẫn sau.
- **Sửa ca cũ** `keeps a paragraph id while its text is edited or split`: chờ con trỏ về đầu dòng rồi mới bấm Enter. Nay ca chỉ xanh khi con trỏ chưa kịp về đầu dòng, tức không hề kiểm điều nó nói.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Doc 20.000 tiếng.
- **Ngoài miền:** sửa lại chỗ gắn đã sai trong kho cũ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 9 đỏ trước khi sửa.
- [ ] Ca cũ đã sửa chạy lặp 120 lượt khi máy tải nặng: 0 đỏ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách sinh ID.

## Bàn giao

Điền trước khi mở PR.
