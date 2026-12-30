# P-F42 · Thành phần chung: công tắc khóa phải mờ, viền ô nhập thấy được, dải báo đúng màu, Tương phản cao phân biệt được

- **Tạo lúc** 2026-12-30 05:55 (UTC+07:00)
- **Ảnh hưởng đến** mọi màn.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 5:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0510-cai-dat-soan-thao.md), HD-122, HD-124 đến HD-129.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F42`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/ui/basic/Switch.svelte` | dòng 1–108 | 1–108 | 222 |
| 2 | `app/src/lib/ui/basic/TextField.svelte` | dòng 60–120 | 60–120 | 98 |
| 3 | `app/src/lib/shell/ViewStateNotice.svelte` | dòng 40–70 | 40–70 | 63 |
| 4 | `app/src/lib/features/settings-writing/colors.ts` | dòng 1–11 | 1–11 | 49 |
| 5 | `app/src/lib/features/settings-writing/ItemDialog.svelte` | dòng 300–330 | 300–330 | 66 |
| 6 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 1–20 | 1–20 | 178 |

## Mục tiêu

Kho chỉ đọc: nhìn công tắc biết ngay là đang khóa. Bật Tương phản cao của Windows: vẫn biết công tắc nào bật. Chọn màu thẻ «Tím» thì thẻ ra tím. Nay công tắc khóa trông y như thường, Tương phản cao thì bật và tắt giống nhau từng điểm ảnh, còn «Tím» ra cam.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Công tắc khóa không đổi hình | cả khung, nền, nút tròn mờ 50 %, con trỏ chuột như nút mờ |
| 2 | Tương phản cao: công tắc mất nút tròn | nút tròn `ButtonText`, khi bật nền `Highlight`; bật và tắt khác nhau |
| 3 | Tương phản cao: sáu ô màu mất màu, mất vòng chọn | `forced-color-adjust: none` ở ô màu, vòng chọn bằng `outline` |
| 4 | Viền ô nhập 1,28 đến 1,60 : 1; chữ gợi ý xám của trình duyệt | `--color-control-line`, chữ gợi ý `--color-text-muted`; từ 3 : 1 và 4,5 : 1 ở sáu chủ đề |
| 4b | Hai `textarea` của Ý tưởng cũng viền mờ | để [P-F45](P-F45-trang-y-tuong-bao-loi-tai-cho.md), không sửa ở đây |
| 5 | Dải kho chỉ đọc, dải trùng tên nền hồng, giống dải lỗi | `--color-warning-bg`, `--color-warning`; đổi `ViewStateNotice` rồi mọi tệp còn pha `--color-warm` cho dải báo |
| 6 | Màu thẻ mượn token của thứ khác: Xanh lam gần đen, Tím ra cam | token màu thẻ riêng theo A22 (Tím `#7B5AA6`, Xanh lam `#2F6DB5`, Vàng đất `#B7791F`…), có mã cho từng chủ đề, chấm nào cũng từ 3 : 1 so với nền |
| 7 | Mục đã ẩn mờ 50 %, tên chỉ 2,92 : 1 | chữ `--color-text-muted`, bỏ độ mờ; «Đã ẩn» ở dòng phụ đủ phân biệt |

## Phạm vi sửa

`app/src/lib/ui/basic/` (`Switch`, `TextField`), `app/src/lib/ui/token/`, `app/src/lib/shell/ViewStateNotice.svelte`, `app/src/lib/features/settings-writing/`, các tệp còn pha `--color-warm` cho dải báo (kể tên ở PR), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Chạm nhiều màn: chạy đủ bộ thử giao diện, kể ca màu, ca ảnh nào đổi.
- Hàng 7: A22 vẽ mờ 50 %, trái luật tương phản của A1.1: ghi Chỗ lệch bản sao, chờ sửa thiết kế.
- [P-F33](P-F33-cai-dat-chung-tim-duoc-dat-lai-duoc.md) sửa `SegmentedControl`, [P-F35](P-F35-cai-dat-du-lieu-noi-dung-sao-luu.md) dùng công tắc mờ của phiếu này. Tiêu đề nhóm Soạn thảo theo các nhóm đang có ([P-E57](P-E57-cai-dat-soan-thao-that.md)).
- `Picker`: chỉ phần giá trị co lại khi hẹp, nhãn giữ đủ chữ (HD-203: «Người nói» bị cắt thành «Người …»).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Tương phản cao của Windows.
- **Ngoài miền:** nối Bộ danh sách vào app thật (chờ chủ dự án).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Bảy hàng đạt, đỏ trước khi sửa; hàng 2, 3 thử bằng `forced-colors: active`; hàng 4, 6 đo ở sáu chủ đề.
- [ ] **Người kiểm:** xem trên Windows, cả Tương phản cao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình của công tắc, ô nhập.

## Bàn giao

Điền trước khi mở PR.
