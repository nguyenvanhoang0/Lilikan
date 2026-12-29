# P-F06 · Truyện chưa chia Quyển cũng xếp lại được Chương; Chương ngoài Quyển đặt được vào giữa mạch

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-17; chủ dự án đã chốt 02/12 (đặc tả §3.3). **Làm sớm:** Truyện mới không chia Quyển hiện không có lệnh nào để đổi thứ tự Chương.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E91](P-E91-sap-lai-trang-quyen.md)

## Mục lục đọc

**6 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F06`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/structure/LiveChapters.svelte` | dòng 300–490 | 300–490 | 585 |
| 2 | `app/src/lib/features/structure/MoveDialog.svelte` | dòng 1–135 | 1–135 | 574 |
| 3 | `app/src/lib/features/structure/renumber.ts` | dòng 1–157 | 1–157 | 721 |
| 4 | `app/src/lib/features/structure/ChapterPanel.svelte` | dòng 1–120 | 1–120 | 488 |
| 5 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 75–80 | 75–80 | 156 |
| 6 | `docs/thiet-ke/van-ban/F7-Xoa-Quyen-gop-ho-so.md` | dòng 40–56 | 40–56 | 168 |

## Mục tiêu

Truyện 20 Chương chưa chia Quyển: kéo hồi tưởng ở Chương 9 lên sau Chương 3, hoặc dùng Lên, Xuống, hoặc «Dời…» rồi chọn chỗ. Truyện có Quyển: đặt ngoại truyện giữa Chương 5 và 6 của Quyển 1 mà vẫn ở ngoài Quyển.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai ca ở Mục tiêu; Hoàn tác | như Mục tiêu; số tính lại, về đúng chỗ |
| 2 | Hộp Dời, chọn «Chương ngoài Quyển» | ô Vị trí có «Đầu Truyện», «Sau Chương N · tên (Quyển K)» cho mọi Chương, «Cuối Truyện» |
| 3 | Trang Quyển 1 có một Chương ngoài Quyển nằm xen giữa | một dòng mờ đúng chỗ, nhãn «Ngoài Quyển», bấm mở được, không tính vào số Chương của Quyển |
| 4 | Khối Chương ngoài Quyển ở trang Truyện, các Chương không liền nhau | mỗi nhóm ghi đang đứng sau Chương nào; Lên, Xuống đi trong **thứ tự kể của Truyện**, có xem trước số đổi |
| 5 | Dời đi rồi về đúng chỗ cũ | không ghi, không đổi số |
| 6 | 300 Chương ngoài Quyển, đang «Hiện thêm» | kéo, Lên, Xuống giữ focus, danh sách không thu lại |
| 7 | Danh sách ở nơi khác vừa đổi | `conflict.stale`: đọc lại, giữ hộp |
| 8 | Chỉ bằng bàn phím; kho chỉ đọc | đủ lối; mờ kèm lý do |

## Phạm vi sửa

`app/src/lib/features/structure/`, `app/src/lib/features/library/` (`StoryPage`, `VolumePage`), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust: lõi đã dời được.

## Hợp đồng

- Dùng lại lệnh dời và cách xem trước của trang Quyển.
- **Làm trước khi có kiểu danh sách mới** ([P-T25](P-T25-danh-sach-va-trang-doc.md)): chỉ thêm lệnh và hộp Dời, giữ hình hiện nay của khối; phần tính thứ tự để ở mô-đun riêng cho khung danh sách mới dùng lại.
- Ô Vị trí quá 50 dòng thì là khung chọn có ô tìm theo số, tên.
- A21 chưa vẽ ca 3, 4: ghi Chỗ lệch. Cùng sửa trang Truyện với [P-E82](P-E82-sap-lai-trang-truyen.md): bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. MHT-06.
- **Ngoài miền:** ngoại truyện có dãy số riêng ([P-F13](P-F13-ngoai-truyen-so-rieng.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3 đỏ trước khi sửa. Bộ thử của P-B79, P-E02 đạt.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách đánh số.

## Bàn giao

Điền trước khi mở PR.
