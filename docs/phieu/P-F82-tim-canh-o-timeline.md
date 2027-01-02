# P-F82 · Timeline có ô «Tìm cảnh» theo tên và tóm tắt

- **Tạo lúc** 2026-12-31 07:05 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, Tìm kiếm.
- **Bản sửa của** Không có. [Đối chiếu mục đích 31/12 6:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0611-tim-kiem.md), MD-239. TL sửa 31/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0730.md). TL sửa 31/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1930.md). TL sửa 31/12 theo [đối chiếu giao diện 31/12 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/2112-timeline.md), HD-395 đến HD-397. TL sửa 1/1 theo [đối chiếu mục đích 1/1 3:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0313-timeline.md). TL sửa 1/1 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0430.md). [đối chiếu giao diện 2/1 3:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/0310-timeline.md), HD-522. TL sửa 2/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0830.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-F27](P-F27-xep-canh-du-kien-va-gan-arc.md) đã gộp #1557) ([P-F43](P-F43-tim-kiem-chon-truyen-va-xem-doan-ke.md) đã gộp #1676); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F82`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/timeline/ArcColumn.svelte` | dòng 80–140 | 80–140 | 136 |
| 2 | `app/src/lib/features/timeline/LiveTimeline.svelte` | dòng 1–120 | 1–120 | 562 |
| 3 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 1–60 | 1–60 | 410 |
| 4 | `app/src/lib/features/timeline/TimelineTab.svelte` | dòng 1–140 | 1–140 | 616 |

## Mục tiêu

200 cảnh dự kiến. Nhớ có cảnh «Hạnh mở bức thư» mà quên đặt ở Quyển nào: gõ «buc thu» vào ô «Tìm cảnh», cảnh ở Quyển 3 được tô và cuộn tới, Enter tới cảnh kế. Nay phải mở từng nhóm rồi cuộn; trang Tìm kiếm không đọc tên hay tóm tắt cảnh nên trả lời 0.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, có dấu và không dấu, chuột và chỉ bàn phím | như Mục tiêu |
| 2 | Khớp trong tóm tắt | hàng hiện câu có chữ khớp, tô chữ |
| 3 | Timeline độc lập | cũng có ô này, tìm trên các mục đang hiện |
| 4 | Đang lọc «Chỉ hiện Arc này», lọc theo loại cảnh, hay cả hai cùng lúc | chỉ tìm trong phần đang hiện, ghi «2 cảnh khớp, 3 cảnh khác đang bị lọc» kèm «Bỏ lọc»; bấm thì bỏ **mọi** bộ lọc đang bật |
| 4b | Không dùng Arc, muốn đọc lại các cảnh hồi tưởng (MD-324) | «Loại cảnh» đứng cạnh ô tìm, lọc được khi cột Arc đóng; đóng hay mở cột không bỏ lọc |
| 5 | Không có cảnh nào | «Không có cảnh nào khớp.», danh sách giữ nguyên |
| 6 | Esc khi đang đứng ở một cảnh khớp; Esc khi không có cảnh khớp; xóa hết chữ | đóng tìm, focus vào đúng cảnh đó, không cuộn đi; hai ca sau về chỗ cuộn cũ |
| 6b | Chỉ bàn phím: gõ, Enter hai lần, Esc, Enter; Enter khi đang ghép chữ | mở đúng cảnh thứ hai; Enter thuộc về bộ gõ |
| 7 | Ctrl+F ở trang Timeline; ở tab Timeline trong Soạn thảo khi có Chương đang sửa ở tab khác | vào ô này; cũng vậy, không mở thanh Tìm của Chương đang bị ẩn |
| 8 | 3.000 cảnh | gõ không giật, ghi số đo |
| 9 | Chọn Arc tên 103 ký tự ở cửa sổ 1.100 px: dòng cảnh cao 756 px, tên cảnh mỗi hàng một chữ cái (HD-395) | tên Arc ở dòng cảnh tối đa nửa dòng, một dòng, có «…» và chú giải, đúng kiểu dòng Chương đang làm |
| 10 | Đang bật «Chỉ hiện Arc này» mà tạo Arc mới; chọn một Arc trống; gỡ cảnh cuối khỏi Arc đang lọc: cả Timeline trống trơn (HD-396) | tạo Arc thì tắt công tắc; mọi lượt lọc ra trống có một câu kèm «Bỏ lọc», focus vào nút đó |
| 11 | Từ 9 Arc, «Loại cảnh», công tắc và «+ Arc» trôi khỏi màn hình (HD-397) | chỉ danh sách Arc cuộn; phạm vi ở trên, công tắc và «+ Arc» ở chân cột; ô chọn không co lại |
| 11b | Tương phản cao: mọi dòng Chương đều có vạch đen, không thấy Arc nào đang chọn, Chương vừa tới; chấm đầu dòng cảnh và hàng chờ biến mất (HD-522) | vạch của dòng thường dùng `Canvas`; dòng thuộc Arc, Chương vừa tới, thẻ đang chọn dùng `Highlight`; chấm dùng `CanvasText`; hàng chờ có viền |

## Phạm vi sửa

`app/src/lib/features/timeline/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `app/src/app/StudioPage.svelte` (`findKeys`); màn trống của Tìm kiếm (`features/search/`) thêm lối «Tìm trong Timeline» cạnh hai lối của [P-F43](P-F43-tim-kiem-chon-truyen-va-xem-doan-ke.md). Phần 1 không Rust.

## Hợp đồng

- Tìm trên bảng mà màn đang vẽ, bỏ dấu bằng `foldVi`; không gọi lệnh mới.
- Ca 7: `findKeys` ở `StudioPage.svelte` nghe cả cửa sổ. Một luật: tab đang xem là một màn thì `findKeys` không nhận phím; [P-F19](P-F19-trang-ung-dung-thanh-tab.md) dùng lại luật này.
- Bản thiết kế chỉ vẽ «Tìm Arc»: ghi Chỗ lệch.
- Hàng 11 chưa có trong A25: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 3.000 cảnh.
- **Ngoài miền:** điều kiện theo Arc, góc nhìn, nhân vật (Kế hoạch đợt 6, N5 bước 2); tìm cảnh ở trang Tìm kiếm.

## Phần 2 · Xếp dàn ý nhanh (MD-322)

Lập 30 cảnh cho Truyện mới rồi nhận ra ba cảnh cuối phải nằm ở phần mở đầu: nay khoảng 160 lần bấm. Một commit riêng.

| # | Tình huống | Được |
|---|---|---|
| 12 | Đưa cảnh 30 lên thứ ba, Truyện chưa có Quyển | «Chuyển tới…» luôn bấm được, có cả nơi đang đứng; «Đứng ở» thêm «Sau cảnh…» với ô chọn cảnh. Năm lần bấm, nay 54 |
| 13 | Thêm liên tiếp mười cảnh dự kiến | nút «Thêm cảnh» ở cuối mỗi nhóm; hộp có «Thêm và tiếp», giữ nơi đứng, con trỏ về ô tên |
| 14 | Chọn mười cảnh dự kiến rồi «Chuyển tới…» một Quyển | một lượt ghi, đứng liền nhau, giữ thứ tự giữa chúng; một Hoàn tác |
| 14b | Dời mười cảnh làm đổi chỗ của hai mệnh đề; ở Timeline độc lập; ở Timeline đã cất | một việc ở Cần xử lý, không phải mười; hai ca sau theo [P-G68](P-G68-timeline-doc-lap-doi-ten-cat-xoa.md), bên gộp sau nối, kèm một ca mỗi bên |
| 15 | Chọn tám cảnh rồi «Thuộc Arc…» | một lượt `tl_arc_save`; một Hoàn tác; cảnh đã ở Arc khác vẫn ở đó |
| 16 | Trong các cảnh chọn có cảnh đã gắn vào Chương | «Chuyển tới…» mờ, nêu «2 cảnh đang gắn với bản văn»; «Thuộc Arc…» vẫn dùng được |
| 17 | Shift bấm, Ctrl bấm, phím cách; Esc | chọn dải (chỉ cảnh đang hiện, bỏ cảnh bị lọc), thêm bớt; Esc lần đầu bỏ chọn, lần hai đóng tìm |
| 18 | Mười cảnh lấy từ ba Quyển, dời rồi Hoàn tác | về đúng ba nơi cũ, một lượt |
| 19 | Chọn quá 100 cảnh | nút mờ kèm lý do |

- **Cả lượt nằm trong một lần gọi `with_scene_hooks`**, kèm danh sách mọi cảnh được dời: mạch kể đọc một lần trước, một lần sau, các mô-đun khác chỉ xét thứ tự cuối.
- Ca 14: một lệnh mới `tl_scenes_move`, { `op_id`, `context_id`, `moves`: danh sách { cảnh, nơi đứng } theo thứ tự, tối đa 100 }, cả lượt một giao dịch, trả nơi đứng cũ cùng dạng: dời đi và Hoàn tác dùng chung lệnh này. Cảnh đứng kế mà cũng đang được dời thì lõi tìm cảnh kế tiếp không nằm trong lượt. Gửi lại cùng `op_id` trả kết quả cũ (ghi ở `core_events`); thêm `crates/lilikan-core/src/modules/m04_tl/`, `src-tauri/src/`, `lenh_nen_v0.toml`, `tham_so_mac_dinh.toml` (số 100), `danh_muc_ma.toml` (một loại sự kiện) vào Phạm vi (phiếu cho phép). Không migration.
- Phần chọn (Shift, Ctrl, phím cách, Esc) là **một tệp chung** ở `app/src/lib/ui/list-reader/`, thêm vào Phạm vi; [P-E91](P-E91-sap-lai-trang-quyen.md) Phần 3 cũng cần, phiếu nào gộp trước thì làm; chưa có trong bản thiết kế thì ghi Chỗ lệch. Kéo thả vẫn ngoài miền.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Chỉ mục cho cảnh ở lõi.

## Bàn giao

Đã đọc 4/4. Cả hai phần đã làm; canvas của bản sao A25 `1798614438-7b78`.

- **Tìm cảnh:** tìm trên các cảnh đang hiện, so chữ đã bỏ dấu, tô trong chữ gốc. Gõ thì cuộn tới cảnh khớp đầu; Enter lần đầu đứng vào cảnh đó, lần hai sang cảnh kế (ca 6b). Thanh tìm dính ở đầu vùng cuộn.
- **3.000 cảnh:** phím đầu 250 đến 315 ms, các phím sau 110 đến 170 ms, trên bản dev, mọi hàng đều khớp, máy đám mây 4 nhân. Chưa đo trên Windows. Ca thử chỉ chặn trên 2 giây.
- **Lõi:** `tl_scenes_move` ghi sự kiện `tl.scenes_moved`; trần ở `[timeline].canh_doi_moi_luot`. Cầu mẫu và lõi chạy chung chuỗi lệnh `tl_write_cases.json`.
- **Chọn nhiều dòng:** `app/src/lib/ui/list-reader/selection.svelte.ts`, [P-E91](P-E91-sap-lai-trang-quyen.md) Phần 3 dùng lại được.
- **Ca 7:** màn Timeline chưa nằm trong tab Soạn thảo ([P-F19](P-F19-trang-ung-dung-thanh-tab.md)), nên ca Soạn thảo thử bằng tab Hành trình viết.
- **Ca 14b:** mười cảnh dời làm hai mệnh đề mất chỗ thì mở hai việc, mỗi mệnh đề một việc; các mô-đun được gọi một lần. Timeline độc lập và Timeline đã cất chờ [P-G68](P-G68-timeline-doc-lap-doi-ten-cat-xoa.md): «Chuyển tới…» chưa hiện ở Timeline độc lập.

**Chỗ lệch bản sao:** A25 chỉ vẽ «Tìm Arc»; ô «Tìm cảnh», thanh lệnh của cảnh đang chọn và chân cột Arc đứng yên (hàng 11) chưa có trong A25. «Loại cảnh» dời từ cột Arc ra cạnh ô tìm. Số điều khiển ở màn Timeline lên 23, trần cũ của ca đo là 20.

**Ngoài Phạm vi sửa:** `app/src/lib/bridge/` và `tl_write_cases.json` (cầu mẫu của lệnh mới); `Highlight.svelte` dời từ `features/search/` sang `ui/basic/` vì hai màn cùng dùng.

**Chạm** #1992 ở `features/timeline/` và `m04_tl/`: bên gộp sau lấy main.

**Câu hỏi cho TL:**

1. Mục tiêu viết «Enter tới cảnh kế», ca 6b viết gõ rồi Enter hai lần thì mở cảnh thứ hai. Đã theo ca 6b. Có đổi để Enter đầu tiên sang luôn cảnh thứ hai không?
2. Ca 14b ghi «một việc ở Cần xử lý» khi hai mệnh đề đổi chỗ. Hiện là một việc cho mỗi mệnh đề. Có phải gom thành một không?

**Tiêu hao:** 1 phiên.
