# P-F27 · Timeline: dàn ý xếp lại được; dọn lỗi nhỏ ở cảnh, Arc và thẻ ý tưởng

- **Tạo lúc** 2026-12-30 01:55 (UTC+07:00)
- **Ảnh hưởng đến** Timeline của Truyện, Timeline độc lập.
- **Bản sửa của** Không có. Gộp P-E59 vào phiếu này 30/12 17:00 để làm trong một PR (chủ dự án 30/12 16:50). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. [Đối chiếu mục đích 30/12 1:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0115-timeline.md), MD-57, MD-61, MD-63, MD-64. Lõi và lệnh đã có đủ, chưa màn nào gọi. TL sửa 30/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0230.md), mục 5 đến 7. TL chốt 30/12 theo mô phỏng vòng 2 [#1506](https://github.com/nguyenvanhoang0/Lilikan/pull/1506).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Mô phỏng** #1506 đã duyệt 30/12 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** — ([P-F26](P-F26-timeline-canh-nam-dung-chuong.md) đã gộp #1424); **Mở khóa** —

## Mục lục đọc

**14 mục · khoảng 5.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F27`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/timeline/LiveTimeline.svelte` | dòng 103–369 | 103–369 | 899 |
| 2 | `app/src/lib/features/timeline/TimelineTab.svelte` | dòng 330–600 | 330–600 | 632 |
| 3 | `app/src/lib/features/timeline/SceneRow.svelte` | dòng 1–166 | 1–166 | 423 |
| 4 | `app/src/lib/features/timeline/SceneDialog.svelte` | dòng 1–117 | 1–117 | 342 |
| 5 | `app/src/lib/features/timeline/ArcDialog.svelte` | dòng 100–200 | 100–200 | 214 |
| 6 | `app/src/lib/features/timeline/ArcColumn.svelte` | dòng 1–120 | 1–120 | 346 |
| 7 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 148–158 | 148–158 | 331 |
| 8 | `app/src/lib/features/scene-forms/Timelines.svelte` | dòng 1–83 | 1–83 | 291 |
| 9 | `docs/phieu/P-E19-timeline-va-arc-that.md` | dòng 28–60 | 28–60 | 702 |
| 10 | `docs/phieu/P-E06-noi-dung-va-the-y-tuong.md` | dòng 50–64 | 50–64 | 690 |
| 11 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 435–467 | 435–467 | 92 |
| 12 | `crates/lilikan-core/src/modules/m04_tl/timeline.rs` | dòng 135–155 | 135–155 | 87 |
| 13 | `app/src/lib/features/scene-forms/ChapterScenes.svelte` | dòng 150–215 | 150–215 | 256 |
| 14 | `app/src/lib/features/ideas/VaultTagManager.svelte` | dòng 85–152 | 85–152 | 270 |

## Mục tiêu

Chưa viết chữ nào, tác giả lập 30 cảnh, dời cảnh 30 lên thứ ba, đưa mười cảnh đầu vào Quyển 1 và gom chúng thành Arc «Lá thư cha để lại». Nay muốn chèn vào giữa phải xóa và gõ lại các cảnh phía sau, và Arc lập trước khi có Chương thì luôn trống.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím | như Mục tiêu |
| 2 | ⋯ của cảnh dự kiến | «Lên», «Xuống», «Chuyển tới…» (các Quyển, Chưa phân bổ), «Thuộc Arc…»; đầu nhóm thì «Lên» mờ |
| 3 | Dời rồi Hoàn tác ở thông báo; focus | về đúng chỗ cũ; focus đi theo cảnh |
| 4 | Thêm cảnh | hộp có ô «Đặt ở», mặc định nhóm vừa dùng |
| 5 | «Thuộc Arc…» | danh sách Arc đánh dấu được nhiều cái, có «Arc mới»; cảnh ở hai Arc |
| 6 | Cảnh đã viết | có «Thuộc Arc…», không có dời |
| 7 | Chọn Arc rải ở Chương 8, 40, 210 | cuộn tới thành viên đầu tiên; công tắc «Chỉ hiện Arc này» giữ thứ tự kể |
| 8 | Timeline độc lập | không có nhãn «Dự kiến», tiêu đề «Chưa phân bổ» hay câu mời bôi đoạn văn; danh sách Timeline đếm «mục», không gọi «sự kiện» |
| 9 | Hai cửa sổ cùng dời; mất phản hồi; kho chỉ đọc | cảnh mốc không còn trong nhóm (`input.invalid`) hoặc `conflict.state` thì đọc lại nhóm và báo một câu; chưa rõ kết quả lượt trước thì đọc lại rồi mới gửi lượt sau; mục mờ kèm lý do |
| 9b | Cột Timeline trong Soạn thảo không có cảnh lập ở trang Timeline («Chưa phân bổ») | cột có thêm nhóm đó, thu sẵn, khi nhóm có cảnh, đọc phần `unallocated` của `tl_view_get`; ⋯ có «Chuyển vào Quyển này». Chương ngoài Quyển thì không có nhóm thứ hai, không có «Quyển này» |
| 10 | Mười thao tác «Xuống» liền nhau, bấm nhanh | đúng thứ tự cuối, không nhảy chỗ |

## Phạm vi sửa

`app/src/lib/features/timeline/`, `app/src/lib/features/scene-forms/` (chỗ đếm mục; nhóm «Chưa phân bổ» ở `ChapterScenes`, `scene-book.svelte.ts`), chữ ở `vi.json` của từng thư mục, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi: `tl_scene_move`, `tl_arc_member_add`, `tl_arc_member_remove`, `tl_arc_create` đã có. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- `tl_scene_move` không trả `conflict.stale` và không dùng `op_id` để nhận lượt gửi lại: màn gửi **lần lượt**, một lượt một lúc. Ghi xong đọc lại đúng nhóm vừa đổi, giữ chỗ cuộn.
- Hoàn tác khi cảnh đứng làm mốc đã bị dời hay xóa: như ca 9, đọc lại nhóm và báo một câu.
- Khung tạm: A25; các lối này chưa vẽ, ghi Chỗ lệch.
- [P-F14](P-F14-cot-cong-cu-va-cot-timeline.md) (#1425) sửa gần hết các tệp này: nên làm sau khi PR đó gộp; mở trước thì lấy `main` trước khi nộp duyệt.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. 500 cảnh dự kiến.
- **Ngoài miền:** kéo thả; dời cảnh đã viết.

## Phần 2 · Dọn lỗi nhỏ ở thẻ ý tưởng, Arc và cảnh trên kho thật (từ P-E59 cũ)

### Mục tiêu

Tác giả tạo Arc «Bờ xa», máy chậm nên hộp báo chưa rõ kết quả. Tác giả sửa tên thành «Bờ gần» rồi Lưu: chỉ có một Arc, tên «Bờ gần».

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Tạo Arc «Bờ xa», hết hạn chờ dù lõi **đã** ghi, đổi tên rồi Lưu | một Arc «Bờ gần» |
| 2 | Đổi tên cảnh, hết hạn chờ dù đã ghi, gõ lại tên cũ rồi Lưu | cảnh mang tên cũ, không đóng hộp mà bỏ qua |
| 3 | Như ca 1 với hộp tạo Timeline | một Timeline, đúng tên mới |
| 4 | Như ca 1 nhưng lõi **chưa** ghi | một Arc, tên mới |
| 5 | Tạo thẻ «Lá thư» ở Thư viện, mất phản hồi, hủy, đổi sang một Truyện, tạo «Lá thư» | hai thẻ ở hai phạm vi, không báo «dữ liệu không khớp» |
| 6 | Bỏ thẻ của Thư viện mà ý của Truyện cũng mang | hộp ghi «{count} ý đang dùng tag này, chưa kể ý ở Truyện đang Lưu trữ.», không ghi «của Thư viện» |
| 7 | Mở nơi dùng trỏ Chương 2.900 của Truyện 3.000 Chương | tới đúng Chương |
| 8 | Tạo Arc với Chương 1 đến 200, hết hạn chờ dù đã ghi, rút còn 1 đến 20 rồi Lưu | Arc chỉ có Chương 1 đến 20 |
| 9 | Như ca 1 nhưng lượt cũ bị từ chối | một Arc với nội dung mới |
| 10 | Hoàn tác sau ca 1 | không còn Arc nào |

### Phạm vi sửa

`app/src/lib/features/timeline/`, `app/src/lib/features/scene-forms/`, `app/src/lib/features/ideas/` và bộ thử của chúng. Thêm đúng **một** lệnh `tl_timeline_rename` gọi `rename_timeline` có sẵn ở M4 (`src-tauri/src/timeline.rs`, `main.rs`, `m04_tl/commands.rs`, `lenh_nen_v0.toml`, tệp sinh; phiếu cho phép). Không sửa luật ở lõi.

### Hợp đồng

- Nơi dùng là **cảnh** đang có «Mở Timeline» khi Timeline của Truyện đó bật: `#/p/timeline?story=<ID>`, `idea_use_list` đã trả `story_id`. Cuộn tới đúng cảnh thì để sau, ghi Chỗ lệch.
- **Chưa rõ kết quả thì xử lý xong lượt cũ trước:** gửi lại đúng nội dung cũ với `op_id` cũ, có kết quả rồi mới gửi nội dung mới thành một lượt **sửa** với `op_id` mới. Khi lượt cũ còn treo thì không dùng lối tắt «không đổi gì».
  - Phần thêm, phần gỡ của lượt sửa tính từ **thành viên mà lượt cũ đã ghi**, không từ lúc mở hộp.
  - Lượt cũ bị từ chối hẳn thì gửi nội dung mới thành lượt **tạo** với `op_id` mới.
  - Chỉ có một câu báo; Hoàn tác đưa về trước lượt đầu.
- `tl_timeline_rename`: mutation, `op_id`, kiểm tên bằng đúng phép kiểm của `tl_timeline_create` ngay ở lệnh (`rename_timeline` không kiểm tên trống), sai thì `input.invalid`, kho chỉ đọc thì `vault.read_only`. Màn chỉ dùng cho ca 3; nút đổi tên Timeline ngoài phiếu này.
- Khóa chờ của thẻ thêm phạm vi: tạo ở Thư viện và ở Truyện là hai lượt khác nhau.
- Ca 7 chỉ thêm bộ thử, dựng theo ca 60 bản thảo đã có sẵn 3.000 Chương.
- **Thêm ở Timeline** (đối chiếu 11:11, một ca cho mỗi mục): lưu xong mà đọc lại lỗi thì thông báo nổi có «Thử lại», không để câu báo ngoài khung nhìn (HD-170); Hoàn tác và Thử lại trả focus về mục hay nút liên quan, không về `body` (HD-174); Quyển có tên ghi «Quyển 2 · Gió chướng» (HD-175); hộp xóa Arc ghi «Thuộc Arc: 9 Chương, 3 cảnh», bỏ phần bằng 0, chưa có Arc thì bỏ câu mời chọn (HD-176); viền nút Bản đồ Chương và các ô dùng `--color-control-line` (HD-177, ghi Chỗ lệch với A25); tên Arc ở dòng Chương cắt một dòng kèm chú giải (HD-178).

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; chuột, bàn phím.
- **Ngoài miền:** đếm ý ở Truyện đang Lưu trữ (lõi chưa có đường đọc).

## Tiến độ

- [x] Ca đỏ theo Bảng ca (Phần 1)
- [x] Phần chính
- [x] Phần 2: Bảng ca (10 ca), `tl_timeline_rename`, «Mở Timeline» ở nơi dùng là cảnh
- [x] Phần 2: HD-170, HD-174 đến HD-178; ba việc TL thêm 30/12; chọn «Đầu», «Cuối» ở «Chuyển tới…»
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 2, 5, 7, 8 đỏ trước khi sửa.
- [ ] **Người kiểm:** lập dàn ý mười cảnh trên Windows.
- [x] Phần 2: Ý dùng ở một cảnh: bấm «Mở Timeline» tới Timeline đúng Truyện; Timeline tắt thì không có nút.
- [x] Phần 2: Mọi ca của Bảng ca đạt; ca 1, 2, 3, 5, 6, 8 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đặt cảnh đã viết dưới Chương ([P-F26](P-F26-timeline-canh-nam-dung-chuong.md)).

## Bàn giao

**Cả hai phần xong, chờ duyệt.** Bốn phiên, phiên cuối sửa theo duyệt vòng 1. Đã đọc 14/14.

**Phần 1:** dời cảnh ở `timeline/scene-moves.svelte.ts`, hàm thuần ở `timeline.ts`. Bộ thử `outline.spec.js`.

**Phần 2, Bảng ca:** `timeline/pending-write.ts` giữ lượt chưa rõ kết quả, dùng chung cho cảnh, Arc và hộp Timeline mới; `tl_timeline_rename` theo câu trả lời 1 của TL. Bộ thử `unsure-writes.spec.js`, `ideas-uses.spec.js`, `timeline_rename` ở `src-tauri`.

**Phần 2, các mục thêm** (`timeline-details.spec.js`, 16 ca; một ca ở `timeline-written-scenes.spec.js`; cả 17 đỏ trên mã cũ)

- HD-170: thông báo của lượt ghi nối thêm «Chưa đọc lại được danh sách.» cùng nút «Thử lại», vẫn giữ Hoàn tác; đọc lại được thì thông báo về như cũ. Dùng nút xem có sẵn của thông báo với nhãn «Thử lại» như Wiki, nên **không cần sửa `shell/`**: câu hỏi cho TL ở phiên trước đã hết. Câu ở đầu trang vẫn còn, để thấy lỗi sau khi thông báo tự ẩn.
- HD-174: focus về nút ⋯ của mục; mục không còn thì về nút tạo; «Thử lại» ở đầu trang thì về tiêu đề, cả ở danh sách Timeline.
- HD-175 đến HD-178 đúng như phiếu.
- Loại cảnh: ô lọc nằm ở cột Arc, chỉ có tác dụng khi cột mở, ghép được với «Chỉ hiện Arc này». Cảnh mới hoặc vừa đổi loại mà bị lọc mất thì bỏ lọc.
- «Thuộc Arc…» cho Chương: chung hộp với cảnh (`MemberArcsDialog.svelte`, tên cũ `SceneArcsDialog`). Truyện chưa có Timeline thì tạo Timeline trước.
- Hộp «Xóa cảnh» sửa ở cả Timeline và cột Soạn thảo (`tool-column.spec.js`, hai ca có sẵn thêm phép kiểm).
- «Chuyển tới…» có «Đầu», «Cuối».

**Sửa sau duyệt vòng 1**

- Chặn, R1 đến R3: «Arc mới» của hộp «Thuộc Arc…» nay đi qua `PendingWrite` như hộp Arc. Arc của lượt chưa rõ kết quả được nhận ra bằng `op_id`: đánh dấu nó thì giữ, gõ thêm tên khác thì có hai Arc, bỏ cả hai thì nó vào Lưu trữ. Hoàn tác cất mọi Arc hộp vừa tạo. Chín ca `5 …` ở `unsure-writes.spec.js`, sáu ca đỏ trước khi sửa.
- Nên sửa 1: `PendingWrite`, thêm và gỡ Arc, tạo Timeline đều chờ có hạn (`cho_ket_qua_toi_da`). Bốn ca `a held write of …`, đều đỏ trước khi sửa.
- Nên sửa 2: chuỗi lệnh chung `hop-dong/mau-timeline/tl_write_cases.json` trên Timeline của Truyện, lõi và cầu mẫu cùng chạy và khớp; 13 ca giao diện mới chạy lặp đều 10/10.
- Lấy `main`: số ở danh sách Timeline độc lập ghi «mục» cả ở dòng lẫn trang đọc, theo câu trả lời 4 của TL; P-F73 đang ghi «sự kiện».

**Ngoài Phạm vi sửa:** `bridge/commands.ts`, `sample-timelines.ts`, `sample-commands.ts`, để màn gọi được lệnh và cầu mẫu thử được chúng; `hop-dong/mau-timeline/` và README cho chuỗi lệnh chung; `live-timelines.spec.js` vì chữ «mục».

**Chỗ lệch bản sao (A25):** các lối của phiếu chưa vẽ. Dòng Chương cao bằng nút ⋯ nên danh sách dài hơn. Viền Bản đồ Chương đậm hơn bản sao (HD-177). «Mở Timeline» mở Timeline của Truyện, chưa cuộn tới cảnh. [Nợ hình](../phat-trien/no-hinh/P-F27.md).

**Lỗi có sẵn ở lõi, cần TL giao phiếu:** ở Timeline độc lập trên kho thật, `tl_scene_move` và `tl_scene_archive` luôn trả `input.invalid`, nên «Lên», «Xuống» và «Xóa cảnh» không chạy; cầu mẫu thì chạy nên trước nay không thấy. `FactsShift::update` (`m07_facts/shift.rs`) gọi `readable_story`, hàm này đọc công tắc của Thư viện như của một Truyện. Phiếu ghi «Không sửa lõi» nên để nguyên. Đề xuất, chưa thử: ngữ cảnh không phải Truyện thì `with_scene_hooks` không gọi điểm nối.

**Câu hỏi cho TL, không chặn:** Arc của Timeline độc lập còn dùng ở Timeline khác mà màn này không thấy, nên hộp xóa Arc ở đó không đếm thành viên. Giữ vậy được không?

**Tiêu hao:** không đo được % hạn mức; 4 phiên.
