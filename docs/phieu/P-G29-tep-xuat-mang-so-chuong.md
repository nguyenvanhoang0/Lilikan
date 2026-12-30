# P-G29 · Xuất Markdown: tên tệp mang đúng số Chương, Chương chưa tên vẫn nhận ra được (lõi)

- **Tạo lúc** 2026-12-30 12:45 (UTC+07:00)
- **Ảnh hưởng đến** Xuất Markdown.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 12:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1215-nhap-xuat.md), MD-146. TL đã đọc `export/snapshot.rs`: số ở tên tệp là thứ tự trong lượt xuất (`index + 1`), còn màn ghi «theo thứ tự trong Truyện».

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-A94](P-A94-markdown-trong-noi-sao-luu.md)

## Mục lục đọc

**4 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G29`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/export/snapshot.rs` | dòng 60–170 | 60–170 | 337 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/export/files.rs` | dòng 1–120 | 1–120 | 413 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/export/markdown.rs` | dòng 1–60 | 1–60 | 132 |
| 4 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 215–235 | 215–235 | 108 |

## Mục tiêu

Xuất Quyển 2 gửi biên tập: tệp là `026-Cầu Bến Gió.md` đến `050-…`, đúng số Chương người nhận thấy trong truyện. Xuất riêng Chương 26 cũng ra `026-`. Nay lượt nào cũng đánh từ `001`, nên Quyển 2 trông như Chương 1, và hai Chương chưa tên xuất riêng thì đè nhau.

## Bất biến

1. Số ở tên tệp là số Chương đang hiện trong Truyện, không phụ thuộc phạm vi xuất.
2. Hai Chương khác nhau không bao giờ ra cùng một tên tệp trong một thư mục của cùng Truyện.
3. Không tự xóa tệp nào; không đè khi chưa được đồng ý.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; Quyển 1 rồi Quyển 2 vào cùng thư mục | hai Quyển không xen nhau, không trùng số |
| 2 | Chương chưa có tên | tệp `026-Chương 26.md`, dòng đầu «# Chương 26»; nay là dấu `#` trống |
| 3 | Đưa một Chương lên đầu rồi xuất lại cả Truyện vào thư mục cũ | tệp mới theo số mới; kết quả nêu tên các tệp của lượt trước nay thừa, không xóa |
| 4 | Ngoại truyện | theo số của [P-F13](P-F13-ngoai-truyen-so-rieng.md); chưa có thì `NT-<tên>` |
| 5 | Bản thảo ngoài Truyện | không có số, theo tên như nay |
| 6 | Truyện trên 999 Chương; tên có ký tự Windows cấm; tên rất dài | bốn chữ số khi cần; theo luật làm sạch sẵn có |
| 7 | Chương ở Lưu trữ có trong phạm vi | theo số đã cấp, có dấu trong kết quả như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/export/` và bộ thử; trường «tệp thừa» ở kết quả xuất và tệp sinh; `app/src/lib/features/transfer/` (một câu báo, `vi.json`), `app/tests/`; sửa Bất biến 2 của P-A19 (ghi một dòng trỏ sang phiếu này). Không migration, không lệnh mới.

## Hợp đồng

- Số Chương lấy cùng cách tính với trang Truyện, không tính lại ở đây.
- Nhận ra «tệp của lượt trước» bằng dấu xuất đã có; không có dấu thì coi là tệp của tác giả, không nhắc.
- P-A94 dùng luật đặt tên này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05.
- **Ngoài miền:** xuất Word; gộp cả Quyển vào một tệp.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nội dung Markdown.

## Bàn giao

Điền trước khi mở PR.
