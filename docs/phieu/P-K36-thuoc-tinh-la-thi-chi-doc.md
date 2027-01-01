# P-K36 · Bài viết bằng bản app mới hơn: thuộc tính lạ cũng mở chỉ đọc, không bị bỏ lặng lẽ

- **Tạo lúc** 2027-01-02 00:44 (UTC+07:00)
- **Ảnh hưởng đến** Người dùng hai máy chạy hai bản app khác nhau.
- **Bản sửa của** Không có. [kiểm định mã nguồn 1/1 23:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/2348.md), mục 1. Bất biến 4 của [P-F07](P-F07-gach-chan-gach-ngang-lien-ket.md) mới nói «dấu hay khối».

- **Làn** B · **Bước** Đợt 5 (trước beta) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**2 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K36`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/editor/foreign-content.ts` | dòng 1–65 | 1–65 | 318 |
| 2 | `app/src/lib/editor/create-editor.ts` | dòng 240–290 | 240–290 | 188 |

## Mục tiêu

Bản app sau này cho căn giữa một đoạn. Mở bài đó ở máy còn chạy bản đầu: bài mở chỉ đọc, có câu «viết bằng bản Lilikan mới hơn». Nay bản đầu vẫn cho sửa, và lượt tự lưu đầu tiên bỏ hết căn lề của Chương mà không nói gì. Bản đã phát hành thì không sửa lại được, nên phải có từ bản đầu.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Đoạn, tiêu đề, trích dẫn có thuộc tính mà trình soạn không khai | chỉ đọc, câu báo như khối lạ; không lượt lưu nào |
| 2 | Liên kết, dấu định dạng có thuộc tính lạ | như ca 1 |
| 3 | Thuộc tính lạ mang giá trị trống (`null`) | như ca 1: không đoán là vô hại |
| 4 | Mọi bài của kho mẫu, bài nhập từ Word, Markdown, bài từ bản app cũ hơn | sửa được như nay, không báo nhầm |
| 5 | Bài Wiki, ý tưởng, ghi chú dùng cùng trình soạn | cùng luật |
| 6 | Chương 20.000 chữ | mở chậm thêm không quá 5 ms; ghi số đo |

## Phạm vi sửa

`app/src/lib/editor/` và bộ thử; `app/tests/editor-marks.spec.js`. Không Rust.

## Hợp đồng

- So thuộc tính có trong nội dung gốc với thuộc tính mà lược đồ của trình soạn khai, trước khi ProseMirror bỏ chúng. Một danh sách nhỏ cho thuộc tính cũ đã biết là bỏ được, mỗi dòng kèm lý do.

## Miền hỗ trợ

- Trong miền: MHT-05.
- **Ngoài miền:** hiện đúng định dạng của bản mới hơn.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Chặn ở lõi.

## Bàn giao

Điền trước khi mở PR.
