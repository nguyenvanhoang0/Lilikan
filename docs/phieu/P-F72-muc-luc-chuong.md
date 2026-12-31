# P-F72 · Mục lục của Chương: nhảy tới tiêu đề, tới từng cảnh ngăn bằng dấu phân cảnh

- **Tạo lúc** 2026-12-30 19:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 19:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1914-viet-hang-ngay.md), MD-187. Đặc tả 03 dòng 31 và 09 dòng 350 xếp mức P0; phím Ctrl+Shift+O chốt 22/12 (A1.2 #97); chưa phiếu nào làm. TL sửa 30/12 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2030.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 20:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2016-viet-hang-ngay.md), MD-296.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-F15](P-F15-goi-ho-so-khi-dang-viet.md) đã gộp #1434); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F72`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/command-palette/StudioPalette.svelte` | dòng 1–163 | 1–163 | 512 |
| 2 | `app/src/lib/features/command-palette/commands.ts` | dòng 55–110 | 55–110 | 185 |
| 3 | `app/src/lib/features/command-palette/studio-commands.ts` | dòng 1–131 | 1–131 | 473 |
| 4 | `docs/thiet-ke/van-ban/T2-Quy-tac-bo-cong-cu.md` | dòng 40–52 | 40–52 | 406 |

## Mục tiêu

Một Chương 5.000 tiếng, sáu cảnh ngăn bằng dấu phân cảnh. Đang viết cảnh sáu, bấm Ctrl+Shift+O, thấy sáu dòng, chọn dòng hai: tới đúng đoạn mở của cảnh hai. Nay phải cuộn dò hơn chục màn, hoặc nhớ đúng một cụm chữ để tìm.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng phím và bằng Bảng lệnh («mục lục», «muc luc») | như Mục tiêu |
| 2 | Chương có Tiêu đề 1, Tiêu đề 2 và dấu phân cảnh | theo thứ tự trong bài, tiêu đề 2 thụt vào; phần giữa hai dấu cảnh lấy mấy chữ đầu |
| 2b | Tiêu đề đứng ngay sau dấu phân cảnh | một dòng, lấy tên tiêu đề |
| 3 | Phần trống giữa hai dấu cảnh | «(trống)»; chọn thì tới và chọn chính dấu phân cảnh đó, không chèn đoạn mới |
| 4 | Mở danh sách | dòng đang chọn sẵn là phần chứa con trỏ |
| 5 | Gõ chữ | lọc như Mở nhanh, có dấu và không dấu |
| 6 | Enter; Esc | con trỏ ở đầu phần đó, cuộn vào khung nhìn; về đúng chỗ cũ |
| 7 | Khung chỉ đọc, bản cũ, bản dịch | cuộn tới, không nhận quyền sửa |
| 8 | Chương không có tiêu đề, dấu cảnh nào | «Chương này chưa có tiêu đề hay dấu phân cảnh.» |
| 8b | Tác giả ngăn cảnh bằng dòng chỉ có `***`, `* * *`, `---` hay `#`, gõ tay hoặc dán từ Word (MD-296) | tính là ranh giới cảnh như dấu phân cảnh, cùng luật với bộ đọc tệp Word (P-G34); không đổi chữ của tác giả |
| 9 | Cảnh trong Timeline đã đặt tên cho phần đó | hiện tên cảnh ở phần mà cảnh **bắt đầu**, phần có nhiều cảnh thì cảnh đầu kèm «+1»; Timeline tắt thì như ca 2 |
| 10 | Chương 20.000 tiếng, 200 phần; đang ghép Telex | mở dưới 100 ms; phím không cướp chữ đang ghép |

## Phạm vi sửa

`app/src/lib/features/command-palette/`, `app/src/lib/editor/` (một hàm đọc tiêu đề, dấu cảnh), `app/src/app/StudioPage.svelte` (nối), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Dùng lại khung của Mở nhanh, không dựng hộp thứ hai. Danh mục đã có `more.outline`: nối việc cho nó.
- Đọc từ bản văn đang mở của **khung đang có con trỏ**, không từ kho; tên cảnh lấy từ danh sách mà cột Cảnh đã đọc, chưa đọc thì bỏ qua.
- Chưa cần bảng riêng trên cột công cụ (T2 vẽ): ghi Chỗ lệch.
- Ca 8b: luật dòng ngăn cảnh nay ở `n1_vault/manuscript/label.rs`; giao diện viết lại đúng luật đó, kèm bảng ca chung. Gõ `:canh:` để chèn dấu phân cảnh để sau bản beta.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đổi thứ tự phần bằng mục lục; mục lục của cả Truyện.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử với UniKey trên Windows.

## Không làm

Tạo, sửa cảnh.

## Bàn giao

Điền trước khi mở PR.
