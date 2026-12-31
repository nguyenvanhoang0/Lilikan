# P-F86 · Thanh điều hướng: tên Chương dài không đẩy lệch cửa sổ, thanh không nhích, trình đọc màn hình nghe được đang về đâu

- **Tạo lúc** 2026-12-31 11:15 (UTC+07:00)
- **Ảnh hưởng đến** khung app.
- **Bản sửa của** Không có. [đối chiếu giao diện 31/12 10:09](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1009-khung-app.md), HD-335 đến HD-338. TL sửa 31/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1130.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F86`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/Navbar.svelte` | dòng 70–110 | 70–110 | 104 |
| 2 | `app/src/app/Navbar.svelte` | dòng 275–345 | 275–345 | 179 |

## Mục tiêu

Chương có tên dài cả câu, cửa sổ thu còn 820 px: trang đứng yên, nút Đóng ở đúng góc. Nay nhãn nổi đang ẩn đẩy trang rộng thêm 332 px, có hai thanh cuộn và nút Đóng trôi khỏi mép.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Dưới 840 px, nhãn nổi «Trở lại vùng viết» dài bằng tên Chương, ẩn mà vẫn chiếm chỗ (HD-335) | nhãn rộng tối đa bằng phần cửa sổ còn lại, cắt bằng «…»; lúc ẩn không chiếm chỗ. Tên 62, 101, 154 ký tự ở 600, 700, 820 px: `scrollWidth` bằng bề rộng cửa sổ, ở mọi trang |
| 2 | Vào Soạn thảo thì thanh rộng từ 158 lên 160 px, cả trang nhích (HD-336) | bề rộng thanh như nhau ở mọi trang, năm chủ đề |
| 3 | Cỡ Gọn: trình đọc màn hình không biết nút dẫn về Chương nào (HD-337) | có phần mô tả «Chương 1 · Cầu Bến Gió», như ở cỡ rộng |
| 4 | Tương phản cao: rê chuột lên mục của thanh không đổi gì (HD-338) | viền `Highlight` 1 px trong ô, như ba nút khung |
| 5 | Tiêu đề cửa sổ ở Soạn thảo | P-F63 (đã gộp #1521) làm rồi, theo «Truyện · Quyển · Chương 12 · tên», bản thảo ghi tên bản thảo. Phiếu này chỉ thêm ca thử: đổi tab thì tiêu đề trên thanh tác vụ đổi theo |

## Phạm vi sửa

`app/src/app/Navbar.svelte`, `app/src/app/App.svelte`, `app/src/lib/ui/tokens.css`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Ca 5: [P-F33](P-F33-cai-dat-chung-tim-duoc-dat-lai-duoc.md) hàng 11 lo tiêu đề của màn mô-đun; phiếu này chỉ lo Soạn thảo.
- Ca 4 tách khỏi [P-F42](P-F42-thanh-phan-chung-cong-tac-o-nhap-dai-bao.md) vì cùng tệp với ca 1.

## Miền hỗ trợ

- Trong miền: 600 đến 1.920 px; sáu chủ đề; chuột, bàn phím, trình đọc màn hình.

## Tiến độ

- [ ] Ca đỏ
- [ ] Sửa
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi thứ tự hay thêm mục trên thanh.

## Bàn giao

Điền trước khi mở PR.
