# P-E91 · Trang Quyển theo thiết kế: «Viết tiếp», ghi Quyển số mấy, bấm dòng là mở

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** trang Quyển.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu thiết kế 19:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/1910-quyen.md), HD-24, HD-25, HD-27, HD-28, HD-29, HD-31, HD-32, HD-33.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E82](P-E82-sap-lai-trang-truyen.md) (dùng chung nút Viết tiếp, cỡ bìa, dải chỉ đọc); **Mở khóa** [P-E92](P-E92-trang-quyen-co-tab-va-menu.md)

## Mục lục đọc

**7 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E91`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/VolumePage.svelte` | dòng 60–130 | 60–130 | 284 |
| 2 | `app/src/lib/features/library/VolumePage.svelte` | dòng 190–337 | 190–337 | 271 |
| 3 | `app/src/lib/features/structure/ChapterRows.svelte` | dòng 1–120 | 1–120 | 473 |
| 4 | `app/src/lib/features/library/ChapterName.svelte` | dòng 1–44 | 1–44 | 143 |
| 5 | `app/src/lib/features/library/LoadError.svelte` | dòng 1–83 | 1–83 | 429 |
| 6 | `docs/thiet-ke/bang/A21-Cau-truc-Truyen.dc.html` | dòng 370–382 | 370–382 | 478 |
| 7 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 5472–5492 | 5472–5492 | 728 |

## Mục tiêu

Mở trang Quyển 2: trên tên có «Quyển 2 · Mùa gió chướng», dưới tên có «25 Chương · 6 đã viết · 2 bản thảo · sửa hôm nay», nút chính là «Viết tiếp · Chương 12». Bấm bất kỳ chỗ nào trên dòng Chương 14 là mở Chương 14.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Điểm Viết tiếp thuộc Quyển này; thuộc nơi khác | mở đúng chỗ đó; mở Chương sửa gần nhất của Quyển |
| 2 | Quyển trống | một khối: «Quyển chưa có Chương. Chương mới lấy số tiếp theo trong Truyện và mở trang viết ngay.» và nút «Viết Chương đầu của Quyển»; không có khối Bản thảo trống |
| 3 | Quyển chưa đặt tên | vẫn đọc được là Quyển số mấy, ở trang và ở tên cửa sổ |
| 4 | Bấm giữa dòng, bấm ô số; kéo quá ngưỡng; bấm nhãn, ⋯ | mở Chương; kéo như nay; không mở Chương |
| 5 | Kho chỉ đọc | một dải ở đầu trang, mọi nút ghi mờ |
| 6 | Lỗi đọc trang, bấm «Thử lại» bằng Enter, đọc được | focus về tên trang, ở cả trang Truyện |
| 7 | Dòng Chương đang viết dở | có nền nhạt, đọc được bằng trình đọc màn hình |

## Phạm vi sửa

`app/src/lib/features/library/` (`VolumePage`, `ChapterName`, `LoadError`, `DraftSection`), `app/src/lib/features/structure/ChapterRows.svelte`, `app/src/app/App.svelte` (điểm Viết tiếp), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- Dòng trên tên dùng khóa `structure.page.volume_of` có sẵn. Ba số lấy từ dữ liệu trang đã đọc; không có số tiếng, không có mô tả Quyển (lõi chưa có nguồn, A21 bản mới cũng không vẽ mô tả): ghi Chỗ lệch.
- Dòng Chương cao 46 px, tên 13,5 px, đậm vừa, màu chữ thường, chỉ gạch chân khi rê hoặc focus; trang đặt `--font-size-body`. Vùng bấm là cả dòng nhưng liên kết vẫn là một, để bàn phím và trình đọc màn hình không đổi.
- Câu nhỏ «chưa tạo được bản thảo» trong `NewDraftButton` chỉ được bỏ khi cả ba trang dùng nút này đã có dải chỉ đọc; phiếu nào gộp sau cùng thì bỏ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** tab, ⋯ ([P-E92](P-E92-trang-quyen-co-tab-va-menu.md)); Lưu trữ, Xóa Quyển ([P-E33](P-E33-luu-tru-tu-trang-truyen.md), [P-E66](P-E66-xoa-quyen-tren-kho-that.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; đi hết Mục tiêu chỉ bằng bàn phím. Quyển 520 Chương cuộn mượt như nay.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách dời, kéo, gán nhãn.

## Bàn giao

Điền trước khi mở PR.
