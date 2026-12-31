# P-F82 · Timeline có ô «Tìm cảnh» theo tên và tóm tắt

- **Tạo lúc** 2026-12-31 07:05 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, Tìm kiếm.
- **Bản sửa của** Không có. [Đối chiếu mục đích 31/12 6:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0611-tim-kiem.md), MD-239. TL sửa 31/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0730.md). TL sửa 31/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1930.md). TL sửa 31/12 theo [đối chiếu giao diện 31/12 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/2112-timeline.md), HD-395 đến HD-397.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F43](P-F43-tim-kiem-chon-truyen-va-xem-doan-ke.md) ([P-F27](P-F27-xep-canh-du-kien-va-gan-arc.md) đã gộp #1557); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F82`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/timeline/ArcColumn.svelte` | dòng 80–140 | 80–140 | 115 |
| 2 | `app/src/lib/features/timeline/LiveTimeline.svelte` | dòng 1–120 | 1–120 | 453 |
| 3 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 1–60 | 1–60 | 410 |
| 4 | `app/src/lib/features/timeline/TimelineTab.svelte` | dòng 1–140 | 1–140 | 646 |

## Mục tiêu

200 cảnh dự kiến. Nhớ có cảnh «Hạnh mở bức thư» mà quên đặt ở Quyển nào: gõ «buc thu» vào ô «Tìm cảnh», cảnh ở Quyển 3 được tô và cuộn tới, Enter tới cảnh kế. Nay phải mở từng nhóm rồi cuộn; trang Tìm kiếm không đọc tên hay tóm tắt cảnh nên trả lời 0.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, có dấu và không dấu, chuột và chỉ bàn phím | như Mục tiêu |
| 2 | Khớp trong tóm tắt | hàng hiện câu có chữ khớp, tô chữ |
| 3 | Timeline độc lập | cũng có ô này, tìm trên các mục đang hiện |
| 4 | Đang lọc «Chỉ hiện Arc này», lọc theo loại cảnh, hay cả hai cùng lúc | chỉ tìm trong phần đang hiện, ghi «2 cảnh khớp, 3 cảnh khác đang bị lọc» kèm «Bỏ lọc»; bấm thì bỏ **mọi** bộ lọc đang bật |
| 5 | Không có cảnh nào | «Không có cảnh nào khớp.», danh sách giữ nguyên |
| 6 | Esc khi đang đứng ở một cảnh khớp; Esc khi không có cảnh khớp; xóa hết chữ | đóng tìm, focus vào đúng cảnh đó, không cuộn đi; hai ca sau về chỗ cuộn cũ |
| 6b | Chỉ bàn phím: gõ, Enter hai lần, Esc, Enter; Enter khi đang ghép chữ | mở đúng cảnh thứ hai; Enter thuộc về bộ gõ |
| 7 | Ctrl+F ở trang Timeline; ở tab Timeline trong Soạn thảo khi có Chương đang sửa ở tab khác | vào ô này; cũng vậy, không mở thanh Tìm của Chương đang bị ẩn |
| 8 | 3.000 cảnh | gõ không giật, ghi số đo |
| 9 | Chọn Arc tên 103 ký tự ở cửa sổ 1.100 px: dòng cảnh cao 756 px, tên cảnh mỗi hàng một chữ cái (HD-395) | tên Arc ở dòng cảnh tối đa nửa dòng, một dòng, có «…» và chú giải, đúng kiểu dòng Chương đang làm |
| 10 | Đang bật «Chỉ hiện Arc này» mà tạo Arc mới; chọn một Arc trống; gỡ cảnh cuối khỏi Arc đang lọc: cả Timeline trống trơn (HD-396) | tạo Arc thì tắt công tắc; mọi lượt lọc ra trống có một câu kèm «Bỏ lọc», focus vào nút đó |
| 11 | Từ 9 Arc, «Loại cảnh», công tắc và «+ Arc» trôi khỏi màn hình (HD-397) | chỉ danh sách Arc cuộn; phạm vi, tìm, loại cảnh ở trên, công tắc và «+ Arc» ở chân cột; ô chọn không co lại |

## Phạm vi sửa

`app/src/lib/features/timeline/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `app/src/app/StudioPage.svelte` (`findKeys`); màn trống của Tìm kiếm (`features/search/`) thêm lối «Tìm trong Timeline» cạnh hai lối của [P-F43](P-F43-tim-kiem-chon-truyen-va-xem-doan-ke.md). Không Rust.

## Hợp đồng

- Tìm trên bảng mà màn đang vẽ, bỏ dấu bằng `foldVi`; không gọi lệnh mới.
- Ca 7: `findKeys` ở `StudioPage.svelte` nghe cả cửa sổ. Một luật: tab đang xem là một màn thì `findKeys` không nhận phím; [P-F19](P-F19-trang-ung-dung-thanh-tab.md) dùng lại luật này.
- Bản thiết kế chỉ vẽ «Tìm Arc»: ghi Chỗ lệch.
- Hàng 11 chưa có trong A25: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 3.000 cảnh.
- **Ngoài miền:** điều kiện theo Arc, góc nhìn, nhân vật (Kế hoạch đợt 6, N5 bước 2); tìm cảnh ở trang Tìm kiếm.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Chỉ mục cho cảnh ở lõi.

## Bàn giao

Điền trước khi mở PR.
