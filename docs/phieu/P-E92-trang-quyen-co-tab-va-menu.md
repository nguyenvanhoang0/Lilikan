# P-E92 · Trang Quyển có tab Bản thảo, Tiến độ, Wiki và menu ⋯ đủ lệnh

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** trang Quyển.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu thiết kế 19:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/1910-quyen.md), HD-26, HD-30. Trang Quyển vẫn là trang riêng (A1.2 #119).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A98](P-A98-doi-cho-quyen.md), [P-E83](P-E83-trang-truyen-co-tab-va-menu.md), [P-E91](P-E91-sap-lai-trang-quyen.md), [P-E33](P-E33-luu-tru-tu-trang-truyen.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E92`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/VolumePage.svelte` | dòng 190–337 | 190–337 | 271 |
| 2 | `app/src/lib/shell/LibraryGroups.svelte` | dòng 1–97 | 1–97 | 467 |
| 3 | `docs/thiet-ke/bang/A21-Cau-truc-Truyen.dc.html` | dòng 370–374 | 370–374 | 187 |
| 4 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 5472–5496 | 5472–5496 | 905 |

## Mục tiêu

Trang Quyển 2 có tab «Chương 25», «Bản thảo 2», «Tiến độ 6/25»: không phải cuộn qua 25 Chương mới thấy bản thảo. ⋯ có «Quyển sau» để sang thẳng Quyển 3, và «Xuất Markdown…» với Quyển chọn sẵn.

## Phạm vi sửa

`app/src/lib/features/library/VolumePage.svelte`, `app/src/app/App.svelte`, `app/src/lib/shell/`, `register.ts` và phần nhận phạm vi của `progress`, `wiki-browse`; `app/src/lib/features/transfer/` (phạm vi chọn sẵn), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- Dùng dải tab và cách nhớ tab của [P-E83](P-E83-trang-truyen-co-tab-va-menu.md). Tiến độ là đúng màn của Truyện với bộ lọc Quyển khóa sẵn. Wiki theo Quyển của [P-E32](P-E32-wiki-o-trang-quyen.md) đặt vào dải này: phiếu nào gộp sau thì chuyển.
- ⋯ thêm vào menu của [P-E33](P-E33-luu-tru-tu-trang-truyen.md): Đổi tên, Đổi ảnh bìa…, Quyển trước, Quyển sau, «Đưa lên trước», «Đưa xuống sau» ([P-A98](P-A98-doi-cho-quyen.md), có Hoàn tác), Xuất Markdown…. Mục không có đích thì mờ kèm lý do. Bộ công cụ… chỉ hiện khi [P-E04](P-E04-noi-bo-cong-cu.md) đã gộp.
- Quyển trước, sau giữ tab đang xem.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** tab Công cụ của A0.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím. Quyển đầu, Quyển cuối: mục mờ đúng.
- [ ] Tab Tiến độ chỉ có Chương của Quyển; đang ghi dở mà đổi tab thì qua cổng chờ.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh lõi mới.

## Bàn giao

Điền trước khi mở PR.
