# P-F01 · Bấm chỗ trống trên giấy là viết được; bỏ khung viền quanh chữ; cuối bài có khoảng trống

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu giao diện 20:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2010-soan-thao.md), HD-34, HD-35, HD-36. **Làm sớm:** Chương mới, bấm giữa trang rồi gõ thì chữ không vào đâu.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-F02](P-F02-mot-khung-la-to-giay.md)

## Mục lục đọc

**5 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F01`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/editor/DocEditor.svelte` | dòng 68–105 | 68–105 | 91 |
| 2 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 140–180 | 140–180 | 92 |
| 3 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 294–312 | 294–312 | 55 |
| 4 | `app/src/app/DocPane.svelte` | dòng 170–200 | 170–200 | 146 |
| 5 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 64–64 | 64–64 | 132 |

## Mục tiêu

Tạo Chương mới, bấm vào giữa trang giấy, gõ «Hạnh»: chữ vào bài. Viết ở cuối Chương dài: dòng đang gõ không dính mép dưới. Không còn hộp viền 2 px bao quanh chữ suốt buổi viết.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bấm chỗ trống dưới bài | con trỏ về cuối bài |
| 2 | Bấm hai bên chữ, ngang một dòng | con trỏ về dòng đó |
| 3 | Kéo chuột từ lề vào chữ để bôi | bôi được, không nhảy về cuối |
| 4 | Khung chỉ đọc, khung không giữ quyền sửa, kho chỉ đọc | như nay |
| 5 | Bài kết bằng dấu phân cảnh | con trỏ sau dấu, không xóa hay chọn dấu |
| 6 | Bấm vào thanh Tìm, nút, liên kết trong khung | không cướp focus |
| 7 | Gõ ở cuối Chương 30 đoạn | dưới dòng đang gõ còn khoảng 1/3 chiều cao khung |
| 8 | Đi bằng phím tới vùng viết; Tương phản cao | con trỏ nháy và dấu khung đang sửa đủ thấy; Tương phản cao vẫn có viền |
| 9 | Gõ Telex ngay sau cú bấm ở ca 1 | đủ chữ |

## Phạm vi sửa

`app/src/lib/editor/DocEditor.svelte`, `app/src/lib/features/studio-tabs/DocFrame.svelte`, `app/src/app/DocPane.svelte`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- Khoảng trống cuối bài thuộc vùng cuộn, không vào nội dung, không đổi vị trí cuộn đã lưu. Hàng «Chương sau» của [P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md) đứng ngay sau chữ cuối, khoảng trống nằm dưới hàng đó.
- Bỏ viền ở `.ProseMirror:focus-visible`, trừ trong `forced-colors`.
- Cùng sửa `DocFrame.svelte` với [P-E98](P-E98-bo-do-bong-giay-va-khung.md): bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** giữ dòng đang gõ ở giữa màn (Tập trung, [P-E87](P-E87-che-do-tap-trung.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 7 đỏ trước khi sửa.
- [ ] **Người kiểm:** ca 1, 9 trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cỡ chữ, độ rộng cột chữ.

## Bàn giao

Điền trước khi mở PR.
