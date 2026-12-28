# P-K09 · Gộp hai hồ sơ Wiki đều có bài viết, và hoàn tác

- **Tạo lúc** 2026-12-29 07:00 (UTC+07:00)
- **Ảnh hưởng đến** gộp hồ sơ ([P-E30](P-E30-noi-gop-ho-so-wiki.md)).
- **Bản sửa của** Không có. Tách 29/12 (TL) từ [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) theo mô phỏng [#1076](https://github.com/nguyenvanhoang0/Lilikan/pull/1076). **Bản đầu**: TL kiểm lại số dòng và tên hàm trước khi chuyển `san_sang`.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K09`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 28–215 | 28–215 | 573 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 241–345 | 241–345 | 418 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/section.rs` | dòng 187–210 | 187–210 | 62 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/section.rs` | dòng 308–317 | 308–317 | 41 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/copies.rs` | dòng 60–117 | 60–117 | 161 |
| 6 | `docs/phieu/P-K07-bai-viet-cua-muc-wiki.md` | dòng 36–86 | 36–86 | 1.144 |

## Mục tiêu

«Sáu lái đò» có bài ở «Tổng quan» và «Ngoại hình»; «Ông Sáu» có bài ở «Tổng quan». Gộp «Sáu lái đò» vào «Ông Sáu»: bài Ngoại hình sang thẳng, bài Tổng quan của «Sáu lái đò» thành mục nhỏ «Từ hồ sơ Sáu lái đò» dưới Tổng quan. Trước và sau đều đủ ba bài. Hoàn tác thì hai hồ sơ như cũ.

## Bất biến

1. **Gộp không bỏ chữ.** Số Doc có chữ trước và sau bằng nhau. Không tự nối hai bài.
2. **Mục chỉ có bài ở hồ sơ nguồn:** bài chuyển sang mục cùng mã của hồ sơ đích; đích chưa có mục đó thì thêm mục trong cùng lượt.
3. **Mục lớn mà cả hai có bài:** bài nguồn thành một mục nhỏ dưới mục đó, tên «Từ hồ sơ <tên nguồn>», trùng tên dưới cùng cha thì thêm số.
4. **Mục nhỏ mà cả hai có bài** (hai bản sao của một hồ sơ Dùng chung có mã mục nhỏ giống nhau): Wiki chỉ có hai cấp mục, nên mục mới đặt **cùng cấp**, dưới cùng mục lớn, ngay sau mục trùng.
5. **Mục nhỏ chỉ có ở nguồn:** giữ mã; thiếu mục lớn thì thêm mục lớn trước; trùng tên dưới cùng cha thì thêm số; giữ cờ ẩn.
6. **Bài rỗng:** một bên rỗng thì dùng bài có chữ, không thêm mục nhỏ.
7. **Hoàn tác** gỡ mục đã thêm, trả từng bài về đúng hồ sơ, đúng mục, cả bài rỗng của đích. Bài đã sửa sau khi gộp: xem Câu hỏi cho chủ dự án.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, rồi hoàn tác | như Mục tiêu |
| 2 | Nguồn có mục lớn mà đích chưa có | thêm mục, bài sang thẳng; hoàn tác thì mục đó mất |
| 3 | Hai hồ sơ có cùng mã mục nhỏ, đều có bài | mục mới cùng cấp, ngay sau; đủ hai bài |
| 4 | Dưới mục đó đã có «Từ hồ sơ Sáu lái đò» | tên thêm số |
| 5 | Bài đích rỗng; bài nguồn rỗng | dùng bài có chữ; hoàn tác trả đúng con trỏ cũ |
| 6 | Mục nguồn đang ẩn có bài | bài sang, mục vẫn ẩn |
| 7 | Sửa bài đã chuyển rồi hoàn tác; sửa bài vốn của đích rồi hoàn tác | theo Câu hỏi cho chủ dự án; hoàn tác được |
| 8 | Gộp, Sao chép cả Truyện, hoàn tác ở bản sao | như ca 1 trên bản sao, bản gốc không đổi |
| 9 | Gộp nối tiếp A vào B, B vào C, hoàn tác từ lượt mới nhất | mỗi lượt trả đúng |
| 10 | Lỗi giữa chừng | kho không đổi |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` gồm `lifecycle.rs`, `lifecycle/`, `section.rs`, `package/copies.rs` và bộ thử. Không migration (nhật ký gộp là JSON), không lệnh mới.

## Hợp đồng

- Bỏ chỗ từ chối gộp của P-K07.
- Nhật ký gộp ghi thêm: từng Doc đã chuyển, mục nguồn, mục đích, mục đã thêm, con trỏ bài rỗng của đích, và dấu nội dung (`content_key`) lúc gộp. Không dùng ID revision, vì Sao chép Truyện đổi ID revision.
- `copies.rs` dựng lại nhật ký từ một danh sách khóa cố định: phải mang khóa mới, nếu không ca 8 mất bài.
- Gỡ con trỏ ở nguồn trước khi gán cho đích, vì `body_doc_id` có chỉ mục duy nhất.
- Lượt gộp cũ không có khóa mới: hoàn tác như nay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hai hồ sơ 18 mục, mỗi mục một bài.
- **Ngoài miền:** trộn hai bài thành một; chọn bài nào giữ ngay lúc gộp.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử gộp, hoàn tác sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; lệnh xem trước ([P-E30](P-E30-noi-gop-ho-so-wiki.md)).

## Câu hỏi cho chủ dự án

1. **Sửa bài đã chuyển sau khi gộp, rồi bấm Hoàn tác?** (a) Từ chối, như luật của trường hiện nay: chỉ thêm một chữ là không tách lại hai hồ sơ được nữa. (b) Vẫn hoàn tác, bài về hồ sơ cũ **kèm phần vừa sửa**, không mất chữ. Đề xuất (b), đúng lời đặc tả «trả lại cả hai hồ sơ».

## Bàn giao

Điền trước khi mở PR.
