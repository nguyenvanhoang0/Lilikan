# P-E96 · Thư mục sao lưu có tệp «Đọc trước» nói đây là gì và Truyện nào ở đâu

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** nơi sao lưu.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 19:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1918-giu-ban-thao.md), MD-15. Kèm Markdown làm ở [P-A94](P-A94-markdown-trong-noi-sao-luu.md) (chủ dự án chốt 29/12 19:55).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Thường · **Dấu** Cơ chế (N1) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md); **Mở khóa** [P-A94](P-A94-markdown-trong-noi-sao-luu.md)

## Mục lục đọc

**3 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E96`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 60–160 | 60–160 | 329 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 599–641 | 599–641 | 124 |
| 3 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 605–620 | 605–620 | 592 |

## Mục tiêu

Máy hỏng, tác giả mở thư mục sao lưu ở máy mượn: thấy «Đọc trước.txt» ghi đây là bản sao lưu của Lilikan, cách phục hồi, và «Mùa gió chướng · bản lúc 21:04 ngày 29/12 · thư mục story\\…». Nay chỉ thấy tên thư mục toàn mã.

## Bất biến

1. Tệp này chỉ để người đọc: app không đọc lại, hỏng hay mất không ảnh hưởng phục hồi.
2. Ghi tệp lỗi thì bản sao lưu vẫn tính là thành công.
3. Không đè hay xóa tệp trùng tên không phải do Lilikan ghi.
4. Không chứa chữ của bản thảo; tên Truyện thì có.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Sao lưu xong một Truyện, một bản thảo độc lập, cả Thư viện | mỗi mục một dòng: tên, giờ theo lịch máy, đường dẫn tương đối của thế hệ mới nhất |
| 2 | Đổi tên Truyện rồi sao lưu | tên mới |
| 3 | Tên có dấu, ký tự lạ, rất dài, bản thảo chưa đặt tên | đọc được bằng Notepad trên Windows |
| 4 | Hai kho dùng chung một nơi lưu | mỗi kho một tệp trong thư mục của kho đó |
| 5 | Tác giả có sẵn tệp trùng tên; ghi lỗi | giữ tệp của tác giả, ghi tên khác; sao lưu vẫn thành công |
| 6 | Hai lượt sao lưu xong gần nhau | tệp không bị ghi dở |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` và bộ thử; 17 §7.3 (một dòng). Không lệnh mới, không đổi định dạng gói.

## Hợp đồng

- UTF-8 có BOM, xuống dòng kiểu Windows, tiếng Việt; ghi qua tệp tạm rồi đổi tên.
- Nằm ngoài thư mục thế hệ, nên không vào băm kiểm của gói và không bị lượt dọn thế hệ xóa.

## Miền hỗ trợ

- Trong miền: MHT-07, MHT-10; 500 Truyện.
- **Ngoài miền:** kèm Markdown ([P-A94](P-A94-markdown-trong-noi-sao-luu.md)); ngôn ngữ khác.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; bộ thử sao lưu, phục hồi, dọn thế hệ sẵn có đạt.
- [ ] **Người kiểm:** mở bằng Notepad trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn hình.

## Bàn giao

Điền trước khi mở PR.
