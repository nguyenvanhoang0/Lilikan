# P-K36 · Bài viết bằng bản app mới hơn: thuộc tính lạ cũng mở chỉ đọc, không bị bỏ lặng lẽ

- **Tạo lúc** 2027-01-02 00:44 (UTC+07:00)
- **Ảnh hưởng đến** Người dùng hai máy chạy hai bản app khác nhau.
- **Bản sửa của** Không có. [kiểm định mã nguồn 1/1 23:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/2348.md), mục 1. Bất biến 4 của [P-F07](P-F07-gach-chan-gach-ngang-lien-ket.md) mới nói «dấu hay khối». TL sửa 2/1 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0130.md).

- **Làn** B · **Bước** Đợt 5 (trước beta) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**2 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K36`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/editor/foreign-content.ts` | dòng 1–65 | 1–65 | 330 |
| 2 | `app/src/lib/editor/create-editor.ts` | dòng 240–290 | 240–290 | 188 |

## Mục tiêu

Bản app sau này cho căn giữa một đoạn. Mở bài đó ở máy còn chạy bản đầu: bài mở chỉ đọc, có câu «viết bằng bản Lilikan mới hơn». Nay bản đầu vẫn cho sửa, và lượt tự lưu đầu tiên bỏ hết căn lề của Chương mà không nói gì. Bản đã phát hành thì không sửa lại được, nên phải có từ bản đầu.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Đoạn, tiêu đề, trích dẫn có thuộc tính mà trình soạn không khai | chỉ đọc, câu báo như khối lạ; không lượt lưu nào |
| 2 | Liên kết, dấu định dạng có thuộc tính lạ | như ca 1 |
| 3 | Thuộc tính lạ mang `null`, ở một đoạn hay ở mọi đoạn | sửa được: bỏ `null` không mất gì. Trình soạn ghi ra cả thuộc tính còn trống, nên bản app sau chỉ thêm căn lề là mọi đoạn nó lưu đều có `null` |
| 4 | Mọi bài của kho mẫu, bài nhập từ Word, Markdown, bài từ bản app cũ hơn | sửa được như nay, không báo nhầm |
| 5 | Bài Wiki, ý tưởng, ghi chú dùng cùng trình soạn | cùng luật |
| 6 | Chương 20.000 chữ | mở chậm thêm không quá 5 ms; ghi số đo |

## Phạm vi sửa

`app/src/lib/editor/` và bộ thử; `app/tests/editor-marks.spec.js`; `docs/quy-trinh/quy-uoc-ma.md`. Không Rust.

## Hợp đồng

- **Luật cho về sau**, ghi vào `docs/quy-trinh/quy-uoc-ma.md` (phiếu cho phép, một dòng): thuộc tính thêm vào lược đồ phải có mặc định `null`, nghĩa là «như cũ»; không thì bản app cũ mở mọi bài ở chế độ chỉ đọc.
- So thuộc tính có trong nội dung gốc với thuộc tính mà lược đồ của trình soạn khai, trước khi ProseMirror bỏ chúng. Một danh sách nhỏ cho thuộc tính cũ đã biết là bỏ được, mỗi dòng kèm lý do.

## Miền hỗ trợ

- Trong miền: MHT-05.
- **Ngoài miền:** hiện đúng định dạng của bản mới hơn.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Chặn ở lõi.

## Bàn giao

Một phiên. Đã đọc 2/2. Đọc thêm: `extensions.ts`, `link.ts`, `content-schema.json` (thuộc tính nào đang khai), chỗ gọi `readDoc` ở `DocPane.svelte`, `doc-text.ts`, và `BodyEditor.svelte` (ca 5).

**Đã làm:** `readDoc` ở `foreign-content.ts` xem nội dung gốc: thuộc tính khác `null` mà lược đồ không khai, ở nút, dấu hay chính `doc`, thì bài là nội dung lạ. Khóa sửa, câu báo và việc không lưu đi đường có sẵn của P-F07, không thêm chữ. Luật cho thuộc tính mới ghi ở `quy-uoc-ma.md` mục 5.

**Ca → bộ thử** (`editor-marks.spec.js`, tên bắt đầu `P-K36`)

| Ca | Trên mã cũ |
|---|---|
| 1: đoạn, tiêu đề, dấu phân cảnh, `doc`, giá trị `0`; nội dung mới đến lúc đang mở; Chương ở Soạn thảo không có lượt lưu nào | đỏ |
| 1: trích dẫn | hồi quy, vì trích dẫn vốn là khối lạ |
| 2: liên kết, chữ đậm | đỏ |
| 3: `null` ở một đoạn, ở mọi khối và dấu | hồi quy |
| 4: kho mẫu, hình bài nhập, bài cũ chưa có ID; mọi thuộc tính đã công bố đều được khai | hồi quy |
| 5: bài Wiki | đỏ |
| 6: 20.000 chữ | hồi quy; thêm 0,4 đến 0,6 ms |

Một ca giữ luật mới: thuộc tính trong lược đồ có mặc định khác `null` thì đỏ, trừ `heading.level` có từ bản đầu.

**Chỗ cần biết**

- Danh sách thuộc tính cũ bỏ được (`DROPPABLE`) đang trống: tìm trong lịch sử repo, kho mẫu và mã nhập không thấy bản nào ghi thuộc tính ngoài lược đồ.
- Ý tưởng hiện nhập bằng ô chữ thường. Ghi chú gắn đoạn còn ở #1946. Ca 5 vì vậy chỉ thử bài Wiki; nơi nào mở `DocEditor` cũng qua `readDoc` nên cùng luật.
- Bài nhập từ Word, Markdown: mã nhập còn ở #1797, nên ca 4 dùng cây có đúng các nút, dấu, thuộc tính mà nhánh đó ghi ra, không chạy lượt nhập thật.
- Không đổi hiển thị nên không có nợ hình.

**Chạm PR khác:** #1922 ở `editor-marks.spec.js` và `quy-uoc-ma.md`, khác đoạn; bên gộp sau lấy main. Dòng mới ở `quy-uoc-ma.md` làm số dòng của `muc-luc-doc-theo-buoc.md` và P-G49 lệch một (chỉ cảnh báo); để TL chạy `--fix`, vì #1922 cũng sửa mục lục đó.

**Câu hỏi cho TL:** không có.

**Tiêu hao:** một phiên; không đo được % hạn mức. Kết quả bộ kiểm ở bình luận PR.
