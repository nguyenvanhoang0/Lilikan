# P-F02 · Một khung vẫn là một tờ giấy đứng giữa; tiêu đề trong bài đúng độ đậm

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu giao diện 20:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2010-soan-thao.md), HD-37, HD-44. TL chọn theo A0 và A1.2 #67.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F01](P-F01-bam-giay-trong-la-viet-duoc.md), [P-E98](P-E98-bo-do-bong-giay-va-khung.md); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F02`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 200–262 | 200–262 | 313 |
| 2 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 160–200 | 160–200 | 81 |
| 3 | `app/src/lib/features/studio-tabs/PaperHead.svelte` | dòng 1–38 | 1–38 | 106 |
| 4 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 3940–3946 | 3940–3946 | 58 |
| 5 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4410–4420 | 4410–4420 | 253 |
| 6 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 77–77 | 77–77 | 97 |

## Mục tiêu

Mở một Chương ở cửa sổ 1.440 px: tờ giấy rộng 822 px đứng giữa nền bàn, viền 1 px, chữ 680 px. Cửa sổ hẹp hơn tờ giấy thì giấy chiếm hết chỗ, không còn lề. Tiêu đề 1, 2 trong bài đậm 600.

## Phạm vi sửa

`app/src/lib/features/studio-tabs/` (`layout.ts`, `DocFrame.svelte`, `PaperHead.svelte`), `app/src/lib/editor/DocEditor.svelte`, `app/src/lib/ui/token/tokens.css`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- Chỉ đổi khi có **một** khung; hai khung trở lên giữ như nay. Chỗ trống hai bên giấy vẫn bấm để viết được theo P-F01.
- Độ rộng giấy tính từ độ rộng cột chữ tác giả chọn ở [P-E57](P-E57-cai-dat-soan-thao-that.md), cộng đệm trong; không ghi cứng 822.
- Khoảng trên tiêu đề giữ 32 px của app (dễ đọc hơn A0): ghi Chỗ lệch để sửa thiết kế. Dòng nhỏ 11 px, tên bài đậm 500, cách dưới 18 px theo A0.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** hai trang giấy.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đo ở 1.440, 1.100, 760 px, sáu chủ đề: bề rộng giấy, viền, tâm; đổi giữa một và hai khung không mất con trỏ, chỗ cuộn.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi bố cục nhiều khung.

## Bàn giao

Điền trước khi mở PR.
