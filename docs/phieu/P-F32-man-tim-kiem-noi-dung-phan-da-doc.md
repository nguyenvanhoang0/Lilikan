# P-F32 · Tìm kiếm nói thật khi mới hiện một phần, có dấu đang tìm, Ctrl+Shift+F và phím không mất chỗ

- **Tạo lúc** 2026-12-30 02:50 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 2:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0210-tim-kiem.md), HD-92 (đỏ) đến HD-101.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md)

## Mục lục đọc

**8 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F32`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/search/SearchPage.svelte` | dòng 55–120 | 55–120 | 266 |
| 2 | `app/src/lib/features/search/SearchPage.svelte` | dòng 205–260 | 205–260 | 179 |
| 3 | `app/src/lib/features/search/SearchPage.svelte` | dòng 335–415 | 335–415 | 195 |
| 4 | `app/src/lib/features/search/SearchPage.svelte` | dòng 925–1010 | 925–1010 | 194 |
| 5 | `app/src/lib/features/search/SearchPreview.svelte` | dòng 300–485 | 300–485 | 375 |
| 6 | `app/src/lib/features/search/results.ts` | dòng 100–215 | 100–215 | 424 |
| 7 | `app/src/lib/bridge/tauri-search.ts` | dòng 150–200 | 150–200 | 192 |
| 8 | `docs/thiet-ke/van-ban/B5-Tim-toan-kho.md` | dòng 20–110 | 20–110 | 1.472 |

## Mục tiêu

Tìm «Hạnh» có 361 đoạn trong 96 Chương: màn nói «Đang hiện 100 trên 361 đoạn, thu hẹp phạm vi để xem hết», và không ghi số đoạn sai cho từng Chương. Nay danh sách thiếu 11 Chương và ghi Chương 1 có «1 đoạn» trong khi có 5, không câu nào báo.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Quá 100 đoạn khớp: danh sách thiếu, số sai | như Mục tiêu; bỏ «N đoạn» ở dòng Chương và Quyển khi chưa đọc đủ; đọc đủ thì như nay |
| 2 | Đang tìm câu mới: kết quả câu cũ nằm dưới, bấm mở được | sau một nhịp ngắn hiện «Đang tìm «Bến Gió»…», danh sách cũ mờ, nút mở khóa, có `aria-busy`; lần đầu cũng có câu này |
| 3 | Đang dựng chỉ mục lần đầu: bảo «Dựng chỉ mục» mà không có nút | «Đang dựng chỉ mục lần đầu» kèm thanh chạy; không có lệnh dựng thì không bảo tác giả dựng |
| 4 | Dải mật độ: mỗi Chương một nút 4–6 px, thiếu Chương không khớp | cả dải là một điều khiển, bấm chọn Chương khớp gần nhất, ← → đi qua Chương khớp; Chương không khớp là vạch thấp khi đã đọc đủ |
| 5 | Ctrl+Shift+F không làm gì; vào màn phải bấm ô tìm | phím chạy ở mọi màn, qua cổng rời màn; con trỏ vào ô tìm, chọn sẵn câu cũ |
| 6 | Mười nút bấm xong mất focus | focus tới phần vừa đổi; nút tới giới hạn dùng `aria-disabled`, không `disabled` |
| 7 | Cấp Đoạn: xem nhanh luôn «Đoạn 1 / 1» | k / N theo Chương, ← → sang đoạn kế; N = 1 thì ẩn cụm |
| 8 | ↑ ↓ ở đầu, cuối danh sách vẫn sáng | mờ bằng `aria-disabled` |
| 9 | 1.100 px: nút › rơi xuống hàng riêng ở hai chỗ | cụm nút và số không gãy |
| 10 | Ba chỗ chữ (HD-101) | «Không có đoạn hay hồ sơ nào khớp…», chỉ nhắc điều kiện khi có; «Tìm không dấu «ong Sau»»; không lặp tên Quyển dưới tiêu đề Quyển |

## Phạm vi sửa

`app/src/lib/features/search/`, `app/src/lib/bridge/tauri-search.ts`, `app/src/app/` (phím tắt), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- Hàng 1 dựa vào cờ `complete` và `counts` lõi đã trả, không đoán. Câu khi quá 1.000 đoạn do [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md) đặt: phiếu nào gộp sau thì ghép, chỉ một dòng.
- [P-E81](P-E81-tro-lai-dung-cho-dang-viet.md), [P-F19](P-F19-trang-ung-dung-thanh-tab.md) cũng sửa thư mục này: bên gộp sau lấy `main`.
- B5 chưa vẽ trạng thái đang tìm: ghi Chỗ lệch bản sao.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đọc hết quá 100 đoạn ([P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md)); nút dựng lại chỉ mục.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười hàng đạt; hàng 1 đến 6 có ca đỏ trước khi sửa, hàng 1 với 361 đoạn trong 96 Chương.
- [ ] **Người kiểm:** xem hình trên Windows ở 1.100 và 1.440 px.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi thứ tự xếp hạng.

## Bàn giao

Điền trước khi mở PR.
