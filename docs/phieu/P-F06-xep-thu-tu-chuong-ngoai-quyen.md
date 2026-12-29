# P-F06 · Truyện chưa chia Quyển cũng xếp lại được Chương; Chương ngoài Quyển đặt được vào giữa mạch

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-17; chủ dự án đã chốt 02/12 (đặc tả §3.3). **Làm sớm:** Truyện mới không chia Quyển hiện không có lệnh nào để đổi thứ tự Chương.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1255 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-E91](P-E91-sap-lai-trang-quyen.md)

## Mục lục đọc

**11 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F06`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/structure/MoveDialog.svelte` | dòng 1–135 | 1–135 | 574 |
| 2 | `app/src/lib/features/structure/renumber.ts` | dòng 1–157 | 1–157 | 721 |
| 3 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 75–80 | 75–80 | 156 |
| 4 | `docs/thiet-ke/van-ban/F7-Xoa-Quyen-gop-ho-so.md` | dòng 40–56 | 40–56 | 168 |
| 5 | `app/src/lib/features/structure/LiveChapters.svelte` | dòng 402–472 | 402–472 | 200 |
| 6 | `app/src/lib/features/structure/ChapterPanel.svelte` | dòng 1–120 | 1–120 | 488 |
| 7 | `app/src/lib/features/structure/ChapterPanel.svelte` | dòng 248–311 | 248–311 | 156 |
| 8 | `app/src/lib/features/structure/ChapterRows.svelte` | dòng 1–252 | 1–252 | 1.022 |
| 9 | `app/src/lib/features/structure/OrderDialog.svelte` | dòng 1–87 | 1–87 | 263 |
| 10 | `app/src/lib/features/library/VolumePage.svelte` | dòng 85–180 | 85–180 | 329 |
| 11 | `app/src/lib/features/structure/live-moves.ts` | dòng 97–157 | 97–157 | 278 |

## Mục tiêu

Truyện 20 Chương chưa chia Quyển: kéo hồi tưởng ở Chương 9 lên sau Chương 3, hoặc dùng Lên, Xuống, hoặc «Dời…» rồi chọn chỗ. Truyện có Quyển: đặt ngoại truyện giữa Chương 5 và 6 của Quyển 1 mà vẫn ở ngoài Quyển.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai ca ở Mục tiêu; Hoàn tác | như Mục tiêu; số tính lại, về đúng chỗ |
| 2 | Hộp Dời, chọn «Chương ngoài Quyển» | ô Vị trí có «Đầu Truyện», «Sau Chương N · tên (Quyển K)» cho mọi Chương, «Cuối Truyện»; chọn mốc trong Quyển K thì Chương vẫn ở **ngoài** Quyển |
| 3 | Trang Quyển 1 có một Chương ngoài Quyển nằm xen giữa | một dòng mờ đúng chỗ, nhãn «Ngoài Quyển», bấm mở được, không tính vào số Chương của Quyển; kéo thả qua dòng mờ vẫn đúng chỗ |
| 4 | Khối Chương ngoài Quyển ở trang Truyện, các Chương không liền nhau | mỗi nhóm ghi đang đứng sau Chương nào; Lên, Xuống đi trong **thứ tự kể của Truyện**, có xem trước số đổi. Dòng đầu khối vẫn Lên được nếu trước nó còn Chương; chỉ mờ ở đầu và cuối **Truyện** |
| 5 | Dời đi rồi về đúng chỗ cũ | không ghi, không đổi số |
| 6 | 300 Chương ngoài Quyển | kéo, Lên, Xuống giữ focus |
| 7 | Danh sách ở nơi khác vừa đổi | không ghi, giữ hộp, hiện «Xem trước lại» |
| 8 | Chỉ bằng bàn phím; kho chỉ đọc | đủ lối; mờ kèm lý do |

## Phạm vi sửa

`app/src/lib/features/structure/`, `app/src/lib/features/library/` (`StoryPage`, `VolumePage`), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust: lõi đã dời được.

## Hợp đồng

- Dùng lại lệnh dời và cách xem trước của trang Quyển.
- **Làm trước khi có kiểu danh sách mới** ([P-T25](P-T25-danh-sach-va-trang-doc.md)): chỉ thêm lệnh và hộp Dời, giữ hình hiện nay của khối; phần tính thứ tự để ở mô-đun riêng cho khung danh sách mới dùng lại.
- Ô Vị trí dùng nguyên khung chọn sẵn có (tự có ô tìm từ 8 mục). Thêm ca mở hộp ở Truyện 3.000 Chương, ghi số đo; quá 300 ms thì chỉ vẽ phần đang thấy.
- Lên, Xuống đi qua **một** Chương của Truyện mỗi lần; đi xa dùng «Dời…». Thả dưới dòng X thì đứng ngay sau X, thả trên dòng đầu thì ngay trước dòng đó.
- Hộp Dời của Chương ngoài Quyển: Truyện chưa có Quyển thì chọn sẵn «Chương ngoài Quyển», có Quyển thì như nay.
- Dòng «đang đứng sau Chương nào»: Truyện không có Quyển thì không ghi; nhóm ở đầu ghi «Đầu Truyện». Dòng mờ ở trang Quyển chỉ hiện giữa Chương đầu và Chương cuối của Quyển.
- Giữ `lib_chapter_move` và phép so ở giao diện.
- A21 chưa vẽ ca 3, 4: ghi Chỗ lệch. Cùng sửa trang Truyện với [P-E82](P-E82-sap-lai-trang-truyen.md): bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. MHT-06.
- **Ngoài miền:** ngoại truyện có dãy số riêng ([P-F13](P-F13-ngoai-truyen-so-rieng.md)).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 3 đỏ trước khi sửa. Bộ thử của P-B79, P-E02 đạt; chỉ đổi kỳ vọng menu trang Truyện ở ca «up, down and dragging change the order…» của `live-structure.spec.js`.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1285 đã duyệt Đạt.

## Không làm

Đổi cách đánh số.

## Bàn giao

- **Đã đọc** 11/11. Đọc thêm: phần còn lại của `ChapterRows.svelte`, `labels.ts`, `volume-options.ts`, `LiveChapters.svelte` 20–200 (chính là mã phải sửa); `Dropdown.svelte` (đo danh sách 3.000 Chương).
- **Đã xong** Khối Chương ngoài Quyển có Lên, Xuống, kéo thả theo thứ tự kể của cả Truyện. Hộp Dời đặt được Chương cạnh Chương bất kỳ mà vẫn ở ngoài Quyển. Trang Quyển có dòng mờ «Ngoài Quyển» đúng chỗ. Phần tính thứ tự là hàm thuần ở `structure/story-order.ts`, P-T25 dùng lại được.
- **Kiểm** Ca 1 đến 8 đỏ trên mã cũ, nay xanh. Toàn bộ Playwright, `node --test`, check, lint, format, fmt, clippy, bộ kiểm tài liệu và `tools/check_*.py` đạt. `cargo test`: ba ca `rebuild_faults` về quyền chỉ đọc đỏ vì phiên chạy bằng root, chạy lại bằng người dùng thường thì đạt. Sửa một ca cũ ngoài danh sách phiếu: `rename.spec.js` B57-2 cuộn hàng vào khung nhìn trước khi đo, vì dòng chữ nhóm làm trang dài thêm. Còn chờ: Người kiểm xem hình trên Windows.
- **Đo** Mở ô Vị trí ở Truyện 3.000 Chương: 172, 150, 149 ms trên máy đám mây, dưới 300 ms, nên giữ nguyên khung chọn. Ca này đặt hạn 300 ms cho lần nhanh nhất trong ba lần.
- **Chỗ lệch bản sao** A21 chưa vẽ hai khối này. (1) Trang Truyện: dòng chữ nhỏ trên mỗi nhóm, «Đầu Truyện» hay «Sau Chương N · tên (Quyển K)». (2) Trang Quyển: dòng mờ gồm số, tên bấm mở được, nhãn «Ngoài Quyển»; không có nhãn trạng thái, menu hay bút đổi tên.
- **Còn mở** Chạm #1247 ở `ChapterPanel`, `ChapterRows`, `LiveChapters`, `structure/vi.json`, `live-structure.spec.js`: bên gộp sau lấy `main`. Phần hình ở [nợ hình](../phat-trien/no-hinh/P-F06.md).
- **Tiêu hao** 1 phiên; không đọc được % hạn mức trong phiên tự động.

**Câu hỏi cho TL** (đã chọn cách hẹp nhất):

1. Ranh giới hai nhóm ở trang Truyện có hai chỗ thả khác nhau. Đã chọn: thả dưới dòng cuối nhóm trên thì ngay sau dòng đó; thả từ dòng chữ của nhóm dưới trở xuống thì ngay trước dòng đầu nhóm dưới.
2. Trang Quyển: Lên, Xuống đi qua một dòng **đang hiện**, kể cả dòng mờ, và mờ ở đầu, cuối Quyển như cũ. Ở đó chưa ghi lý do mờ, vì ca cũ của P-E02 đòi đúng chữ «Lên»; chỉ ghi lý do khi kho chỉ đọc. Có cần thêm không?
3. Chương của Quyển khác nằm xen trong Quyển đang xem không hiện dòng mờ (phiếu chỉ nói Chương ngoài Quyển).

**Đóng phiếu (TL, 30/12):** PR #1285 đã gộp vào `main` qua PR ghép #1325. TL trả lời: không còn câu nào.
