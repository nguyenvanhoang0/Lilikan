# P-F98 · Nhập gói nói thật: hồ sơ và ý tưởng nhận từ gói thay hẳn bản trong kho

- **Tạo lúc** 2027-01-01 06:40 (UTC+07:00)
- **Ảnh hưởng đến** Màn nhập gói.
- **Bản sửa của** Không có. HD-435 (mức đỏ), HD-437, HD-438, HD-439 ở [đối chiếu thiết kế 1/1 6:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/0616-nhap-xuat.md). HD-436 đăng lên #1667 (P-F42). TL sửa 1/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1030.md). Ca 9, 10 từ [đối chiếu mục đích 1/1 14:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1420-nhap-xuat.md) (MD-363).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-G85](P-G85-giu-ban-truoc-khi-nhap-goi.md)

## Mục lục đọc

**3 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F98`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/transfer/vi.json` | dòng 55–127 | 55–127 | 632 |
| 2 | `app/src/lib/features/transfer/ImportPackage.svelte` | dòng 1–120 | 1–120 | 467 |
| 3 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 165–205 | 165–205 | 408 |

## Mục tiêu

Nhập gói có hồ sơ «Ông Sáu» khác bản trong kho. Màn ghi «Hồ sơ và ý tưởng nhận từ gói sẽ thay hẳn bản trong kho. Muốn giữ cả hai thì chọn Tạo bản sao.» Nay màn ghi «bản đang có vẫn còn trong lịch sử» cho mọi loại mục, trong khi tóm tắt và các trường của hồ sơ bị thay hẳn, không lấy lại được.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bảng mục trùng chỉ có Chương, bản thảo | «Chữ đang có vẫn còn trong lịch sử; tên lấy theo gói.» Từ P-G28 «Nhận từ gói» thay cả tên |
| 1b | Chương, bản thảo có tên khác nhau ở hai bên | hàng ghi «Tên: «Chương 14» → «Lá thư gấp tư»»; lõi chưa trả tên cũ thì báo TL ở PR |
| 2 | Chỉ có hồ sơ, ý tưởng; có cả hai | chỉ câu mới ở Mục tiêu; cả hai câu, mỗi câu nói đúng loại của nó |
| 3 | Có cảnh, quan hệ, mệnh đề, lịch, thuật ngữ, Truyện, Quyển, Arc, ảnh, nơi đăng khác nhau | đọc lõi rồi xếp từng loại vào đúng một trong hai câu; ghi bảng loại nào giữ, loại nào thay ở Bàn giao |
| 4 | Bấm «Nhận bản trong gói» cho **tất cả** khi có hồ sơ khác nhau | câu mới đứng ngay cạnh nút đó, đọc được trước khi bấm Nhập |
| 5 | Bước «Tạo bản sao cả Truyện» | không có câu nào nói về thay bản trong kho, trừ hồ sơ Dùng chung còn phải chọn |
| 6 | Kho chỉ đọc, bước chọn gói (HD-437) | có dải «Kho đang mở chỉ đọc…» ngay từ đầu; vẫn chọn được gói để xem trước |
| 7 | «Chọn tệp khác…» ở gói không đọc được (HD-438) | mở lại đúng loại hộp vừa dùng, tệp hay thư mục; hủy hộp thì về bước đầu |
| 8 | Các câu đếm (HD-439) | «Hồ sơ: 110 trong gói, 12 mới», «2 Chương · 12 hồ sơ», «Hồ sơ chưa đặt tên» |
| 9 | Hai mốc cùng ngày: sửa ở nhà 08:15, ở máy kia 22:40 | luôn có giờ: «Trong kho sửa 31/12 08:15 · trong gói sửa 31/12 22:40»; nay hai dòng trông như nhau |
| 10 | Nhập xong mà có mục để nguyên «Giữ trong kho» | khung kết quả nêu tên: «Giữ như máy này: Chương 14 · Lá thư gấp tư», quá năm thì «và n mục khác» |

## Phạm vi sửa

`app/src/lib/features/transfer/`, `app/src/lib/i18n/vi.json`, `app/tests/transfer.spec.js`, `app/tests/import-package.spec.js`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- B4 dòng 198 ghi câu sai này: ghi Chỗ lệch để bản thiết kế sửa theo.
- [P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md) (#1698), [P-G76](P-G76-kiem-cheo-luc-nhap-cho-menh-de-va-ban-dich.md) cũng sửa thư mục này: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** giữ bản cũ của hồ sơ khi nhận từ gói ([P-G85](P-G85-giu-ban-truoc-khi-nhap-goi.md), sau beta).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 2, 6, 7 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách lõi ghi khi nhận bản trong gói.

## Bàn giao

Điền trước khi mở PR.
