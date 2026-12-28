# Lilikan · Kế hoạch đợt 4: chia phiếu tạm cho 8A, 8B, 8C và 9

- **Tạo lúc** 2026-12-20 22:15 (UTC+07:00)
- **Ảnh hưởng đến** [15 §4](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) hàng 8A, 8B, 8C, 9 (chia thành phiếu); [docs/phieu](../phieu/README.md) (P-M40 viết cùng tài liệu này, các phiếu còn lại viết khi hết chặn); [Trạng thái điều phối](Lilikan-Trang-thai-dieu-phoi.md) (đợt 4 gồm 8A–8C và 9); DDL `m03_rel`, `m05_cal`, `m06_prop`, `m07_moc` (các điểm chờ chủ dự án chọn ở §2).
- **Bản sửa của** Không có. Viết 20/12 theo lệnh chủ dự án 21:49 («xem kế hoạch đợt 4 và chuẩn bị phiếu; viết được phiếu nào thì viết, còn không thì chỉ chia phiếu tạm»). Sửa 21/12 theo báo cáo định kì 03:30–07:30 (chủ dự án đồng ý 07:48): thêm 8A-9, 9-8; ghi rõ 8A-4, 8B-1, 8B-2, 8C-4, 8C-5, 9-3. Sửa 21/12 theo báo cáo định kì 08:30: chỉ mục duy nhất của 8A-4, `rel_skill_learned`, loại mẫu ở 8A-2, dời cảnh bắt đầu ở 8C-4. Sửa 21/12 theo lệnh chủ dự án 16:37: viết P-M46 (8B-1), P-M47 (9-2), P-D07 (4-D). Sửa 23/12 (TL, chủ dự án đồng ý 09:24): viết P-M52 đến P-M60 và P-A60; phần còn lại của 8A-3 (cây gia đình, xưng hô) chờ P-M60, phần báo dời mốc của 9-3 và 8C-4 chờ P-A60. Sửa 24/12 (TL, chủ dự án đồng ý 21:31): viết P-M65 đến P-M71, thêm hàng 4-S và 8C-3b, cập nhật trạng thái. Sửa 26/12 (TL, chủ dự án đồng ý 18:24): viết P-M84 (8A-6), P-M85 (9-6); 9-6 xếp sau 8A-6 vì giá trị theo mốc trỏ tới quan hệ. Sửa 26/12 (TL, lệnh chủ dự án 23:13): viết P-M86 (8C-6), không chờ 8C-3b vì codec nhận thêm bảng sau được; cập nhật trạng thái các phiếu đã gộp. Sửa 28/12 (TL, chủ dự án đồng ý 07:37): P-M84, P-M86 chờ P-A75 (đổi ID con khi Sao chép cả Truyện).

Đợt 4 làm lõi bốn mô-đun: **M3 Quan hệ và thế giới** (8A), **M5 Lịch và thời gian thế giới** (8B), **M6 Mệnh đề** (8C) và **M7 Dữ kiện theo mốc** (9). Theo 15 §4: 8A, 8C bắt đầu khi hợp đồng đọc Wiki đã chốt (P-M19 đã gộp); 8B khi hợp đồng đọc Timeline đã chốt ([P-M22](../phieu/P-M22-hop-dong-doc-timeline-v1-that.md), sẵn sàng); 9 cần cả hai và mốc thế giới của 8B nếu có. Mỗi mô-đun theo cùng chuỗi đã dùng ở đợt 3: lõi → codec gói → lệnh Tauri → giao diện (thiết kế đã có: P-T15 Mệnh đề, P-T17 Timeline và thời gian, A16, A17, A18, A5).

## 1. Đã viết

| Phiếu | Nội dung | Trạng thái |
|---|---|---|
| [P-M40](../phieu/P-M40-menh-de-tao-dap-an-nguoi-tham-gia.md) | 8C-1 · M6: tạo mệnh đề, đáp án có phiên bản, người tham gia, danh sách, Lưu trữ (MD-01, MD-03) | đã gộp 21/12 #530 |
| [P-M41](../phieu/P-M41-menh-de-luot.md) | 8C-2 · M6: lượt, loại lượt, người trong lượt, ngụ ý; migration `m06_prop/0002` (Q1) | đã gộp 24/12 #605 |
| [P-M64](../phieu/P-M64-loc-menh-de-theo-chuong-dang-chua-canh.md) | 8C-9 · M6: lọc và hiện mệnh đề theo Chương đang chứa cảnh bắt đầu (thêm 24/12, tách từ #605) | xong (25/12, #817) |
| [P-M42](../phieu/P-M42-quan-he-truc-tiep.md) | 8A-1 · M3: quan hệ trực tiếp, nửa cạnh (mỗi thái độ một loại), khoảng tồn tại, tối đa theo `max_side`, gieo loại mẫu; migration `m03_rel/0003` thêm `max_side`, đổi `calendar` thành `world` (Q2) | đã gộp 22/12 #535 |
| [P-M43](../phieu/P-M43-ddl-du-kien-theo-moc-bo-sung.md) | 9-1 · M7: migration `m07_moc/0002` (cột biên thiếu, CHECK chế độ ↔ cột, `line_id`) (Q3, Q4) | đã gộp 21/12 #498 |
| [P-M46](../phieu/P-M46-lich-hu-cau-co-ban.md) | 8B-1 · M5: lịch từ bốn mẫu A16, chỉnh con số Cơ bản, quy đổi vị trí ↔ phút thế giới bằng số nguyên chính xác, dòng `main`; migration `m05_cal/0002`; phiếu đầu nhóm N5 phần Lịch | đang duyệt, đã qua 3/4 vòng (#730) |
| [P-M47](../phieu/P-M47-trang-thai-theo-moc.md) | 9-2 · M7: ghi và tra trạng thái theo Chương, cảnh (Có giá trị, Chưa xác định, Cần đối chiếu, ô trống); biên theo neo để phiếu sau | đã gộp 22/12 #552 |
| [P-M52](../phieu/P-M52-go-quan-he-va-loai-quan-he.md) | 8A-2 · M3: gỡ quan hệ, xóa hoặc chuyển loại, xem trước, khôi phục | đã gộp 26/12 #753 |
| [P-M53](../phieu/P-M53-cay-noi-chon.md) | 8A-3, phần nơi chốn · M3: cây nằm trong, ai ở đâu | đã gộp 24/12 #724 |
| [P-M54](../phieu/P-M54-thang-cap-bac.md) | 8A-4, phần thang bậc · M3: hệ, bậc lớn, bậc theo mốc | đã gộp 28/12 #752 |
| [P-M55](../phieu/P-M55-cay-ky-nang.md) | 8A-4, phần cây kỹ năng · M3: cây, điều kiện học, đã học và đã mất theo mốc | sẵn sàng (28/12) |
| [P-M56](../phieu/P-M56-hop-dong-doc-rel-v1.md) | 8A-5 · hợp đồng `rel.v1` (TL đã viết) và bên cung cấp thật | đã gộp 24/12 #722 |
| [P-M57](../phieu/P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md) | 8A-9 mở rộng · M2, M3, M7: gộp hồ sơ chuyển quan hệ và dữ kiện, hoàn tác | đã gộp 24/12 #731 |
| [P-M58](../phieu/P-M58-lich-su-thay-doi-du-kien.md) | 9-3, phần lịch sử · M7: chuỗi bản ghi theo thứ tự kể | đã gộp 24/12 #729 |
| [P-M59](../phieu/P-M59-hop-dong-doc-moc-v1.md) | 9-8 · hợp đồng `moc.v1` (TL đã viết) và bên cung cấp thật | đã gộp 25/12 #821 |
| [P-M63](../phieu/P-M63-giu-ban-ghi-da-go.md) | 9-9 · M7: bản ghi đã gỡ vẫn ở Lịch sử, lấy lại được (thêm 24/12) | đã gộp 25/12 #882 |
| [P-M60](../phieu/P-M60-gioi-tinh-cua-nhan-vat.md) | Trường Giới tính để trống được, đầu vào của xưng hô (8A-3) | đã gộp 24/12 #728 |
| [P-A60](../phieu/P-A60-luu-tru-chuong-va-bao-mo-dun.md) | N2: Lưu trữ, khôi phục Chương và Quyển, báo mô-đun; đầu vào của 9-3 (phần dời mốc) và 8C-4 | đã gộp 23/12 #684 |
| [P-D07](../phieu/P-D07-du-lieu-mau-dot-4.md) | 4-D · dữ liệu mẫu đợt 4 (Quan hệ, Lịch, Mệnh đề, Dữ kiện) | đã gộp #986 |
| [P-D08](../phieu/P-D08-du-lieu-mau-the-gioi-dot-4.md) | 4-D · dữ liệu mẫu nơi chốn, cấp bậc, kỹ năng, giới tính (thêm 24/12) | chờ P-M55 |
| [P-M65](../phieu/P-M65-gop-ho-so-chuyen-menh-de.md) | 8C-5 · M6: gộp hồ sơ chuyển người tham gia, người trong lượt, đáp án | đã gộp 25/12 #860 |
| [P-M66](../phieu/P-M66-timeline-bao-canh-doi-cho.md) | 4-S · M4: báo mô-đun khi cảnh dời, Lưu trữ, khôi phục (thêm 24/12, còn thiếu trong kế hoạch) | xong (#836, 25/12) |
| [P-M78](../phieu/P-M78-bao-canh-chi-doc-chuong-bi-dong-toi.md) | 4-S · M4: lời báo cảnh chỉ đọc Chương bị động tới (thêm 25/12); cần trước 8C-7, 9-7 | đã gộp 26/12 #926 |
| [P-M67](../phieu/P-M67-bang-cau-tra-loi-theo-nguoi.md) | 8C-3, nửa đầu · M6: bảng câu trả lời theo người, xếp loại lời nói (R1–R3, R5–R7, R10, R12, R13, R15, R16, R20) | đã gộp 28/12 #987 |
| [P-M68](../phieu/P-M68-quan-he-tai-moc.md) | 9-5 · M7: quan hệ có hiệu lực tại mốc, giá trị của quan hệ theo mốc | đã gộp 25/12 #861 |
| [P-M69](../phieu/P-M69-doi-moc-anh-huong-du-kien.md) | 9-3, phần còn lại · M7: báo dữ kiện bị ảnh hưởng khi dời Chương, cảnh | đã gộp 26/12 #924 |
| [P-M70](../phieu/P-M70-luot-menh-de-mat-canh.md) | 8C-4 · M6: lượt mất cảnh; migration `m06_prop` kế tiếp | đã gộp 26/12 #922 |
| [P-M71](../phieu/P-M71-cay-gia-dinh-va-xung-ho.md) | 8A-3, phần còn lại · M3: cây gia đình và xưng hô tự tính | đã gộp 26/12 #923 |
| [P-M82](../phieu/P-M82-gop-ho-so-chuyen-gia-tri-quan-he.md) | 9-5 · M2, M3, M7: gộp hồ sơ giữ giá trị theo mốc của quan hệ trùng (thêm 25/12); cần trước 9-7 | sẵn sàng (25/12) |
| [P-M84](../phieu/P-M84-codec-goi-quan-he.md) | 8A-6 · codec gói `m03_rel`: loại, quan hệ, khoảng, nhật ký chuyển loại; thang bậc và kỹ năng thêm sau P-M54, P-M55 | chờ P-A75 (28/12) |
| [P-M85](../phieu/P-M85-codec-goi-du-kien-theo-moc.md) | 9-6 · codec gói `m07_moc`; phải gộp trước 9-7 | chờ P-M84 |
| [P-M86](../phieu/P-M86-codec-goi-menh-de.md) | 8C-6 · codec gói `m06_prop`; phải gộp trước 8C-7 | chờ P-A75 (28/12) |

Từ 28/12, mọi phiếu còn lại của đợt 4 đã viết, trừ 8C-3c và `prop.answer_conflict`; thứ tự ở [Sơ đồ phiếu](Lilikan-So-do-phieu-dot-3-4-5-2026-12-28.md). Mục dưới giữ nhãn tạm để tra.

## 2. Bốn chỗ đã chốt

**Chủ dự án chốt 20/12 22:03 theo cột «Hướng TL nghiêng».** Q1 vào P-M41 và mục `[m06.prop]` của `danh_muc_ma.toml`; Q2 vào 09 M3 §2 và P-M42; Q3, Q4 vào P-M43.

| # | Chỗ vướng | Nguồn | Chặn | Hướng TL nghiêng |
|---|---|---|---|---|
| Q1 | **Lượt mệnh đề thiếu cột.** `prop_turns` chỉ có `implication`, `leans_answer_id`; A8 cần loại lượt (chứng kiến, nói với, giả vờ…), người nói, người nghe, phản ứng để luật R01–R25 suy câu trả lời theo người. Hợp đồng D-03 còn mở | DDL `m06_prop/0001`, A8 §1, §7; Tổng hợp quyết định (còn mở D-03) | 8C-2, 8C-3 | Migration `m06_prop/0002` thêm bảng con người trong lượt (`turn_id`, hồ sơ, vai: người nói, người nghe, người chứng kiến, người giả vờ) và cột `turn_kind`; TL chốt D-03 bằng phiếu 8C-2 |
| Q2 | **`rel_spans` và `moc_relation_states` cùng ghi hiệu lực quan hệ.** Hai bảng cho cùng `relation_id`; chưa nói bên nào thắng; tên chế độ `calendar` (M3) khác `world` (M7) | Báo cáo định kì 13:30 ngày 20/12 mục 🟠 2 | 8A-1, 9-1 | `rel_spans` là khoảng tồn tại của quan hệ; giá trị đổi theo mốc chỉ ở M7, chỉ đọc trong khoảng `rel_spans`; thống nhất tên `world` |
| Q3 | **DDL M7 thiếu cột và CHECK.** `moc_relation_states` nhận mode `anchor` mà thiếu cột neo; `moc_knowledge` nhận `event` mà thiếu cột sự kiện; không bảng `moc_*` nào có CHECK mode ↔ cột | Báo cáo 13:30 mục 🟠 1 | 9-1 | Migration `m07_moc/0002` thêm cột và CHECK như `rel_spans` |
| Q4 | **M7 chưa có `line_id`.** Mode `world`, `event` không biết thuộc dòng thế giới nào; M5 cho mỗi dòng một lần đặt đã chốt | Báo cáo 13:30 mục 🟠 3; 09 M5 §4 «giữ chỗ cho định danh dòng» | 9-1 | Thêm `line_id` (trống là dòng chính) vào ba bảng `moc_*` ngay migration 0002; phiếu đầu vẫn chỉ dòng chính |

## 3. Phiếu tạm

**Ký hiệu cột Chặn:** Qn ở §2; tên phiếu là phiếu phải gộp trước. Cỡ ước, chỉnh khi viết.

### 8C · M6 Mệnh đề

| Nhãn | Nội dung | Cỡ | Chặn |
|---|---|---|---|
| 8C-1 | = P-M40 (đã viết) | M | — |
| 8C-2 | Lượt: mỗi cảnh (Chương khi chưa chia cảnh) một lượt, loại lượt, người trong lượt, ngụ ý (R16); migration `m06_prop/0002`; Timeline tắt thì lượt theo Chương chứa cảnh, bật lại về cảnh (MD-02 phần dữ liệu) | M | Q1, P-M40, P-M22 |
| 8C-3 | Luật R01–R25: bảng câu trả lời theo người, nói dối, tin sai, tin cứng, đúng mà căn cứ sai; điểm kết thúc (`prop_endpoints`); kiểm tra `prop.answer_conflict` Điểm bắt đầu «Nền» trước Chương đầu (A8 §4): phiếu này thêm migration cho `prop_propositions` (lựa chọn B1, chủ dự án chốt 21/12). | M | 8C-2 |
| 8C-3b | = [P-M91](../phieu/P-M91-dong-menh-de-va-goi-y-dong.md) (viết 28/12; «Nền» = [P-K03](../phieu/P-K03-menh-de-bat-dau-o-nen.md); `prop.answer_conflict` chưa viết). Nửa sau của 8C-3 (tách 24/12): điểm kết thúc và gợi ý đóng (R21–R25), điểm bắt đầu «Nền» kèm migration, kiểm tra `prop.answer_conflict`; thêm sáu ca còn thiếu của P-M67 (báo cáo duyệt #987) | M | 8C-3 (P-M67), 8C-4 (P-M70) |
| 8C-3c | Phần luật A8 chưa phiếu nào nhận: mệnh đề lồng (R8), vỏ bọc nhiều tầng (R9), phụ thuộc và Đánh giá (R11, R14), lời ghép (R17), sự thật theo mốc (R18), lượng từ (R19), nhóm người; P-M67 để ngoài miền. DDL chưa có bảng: thiết kế migration, thêm vào codec P-M86; quá cỡ M thì tách (thêm 28/12) | M | 8C-3 (P-M67), P-M86 |
| 8C-4 | Lượt mất cảnh (MD-04): cảnh hoặc Chương bị xóa, Lưu trữ thì lượt nổi lên, `turn_orphaned`, thiết lập `prop.hide_orphans_on_delete`; điểm nối với M4, N2 theo khuôn `VolumeLifecycleHook` Ẩn lượt mất cảnh **không dùng `hidden`** (cờ của tác giả, P-M41): migration của 8C-4 thêm giá trị `orphan_code` `chapter_archived` và cột `orphan_hidden`; khôi phục Chương hoặc cảnh thì trả `orphan_code = 'none'`, bỏ `orphan_hidden`, giữ nguyên `hidden`. Cảnh dời Chương thì cập nhật `prop_turns.chapter_id` và `prop_propositions.start_chapter_id` của mệnh đề bắt đầu ở cảnh đó qua `tl.order_changed`; lượt bị dời ra trước điểm bắt đầu thì nhận `orphan_code = 'scene_moved'` và nổi lên như lượt mất cảnh (ca: dời cảnh 3.2, điểm bắt đầu, sang Chương 25 khi có lượt ở Chương 20: lượt nổi lên `scene_moved`; báo cáo định kì 08:30) (ca: dời cảnh 20.3 sang Chương 21 rồi tắt Timeline, lượt hiện ở Chương 21). | S | 8C-2 |
| 8C-5 | Gộp hồ sơ (WIKI-15) gọi M6 chuyển người tham gia và người trong lượt Chuyển cả đáp án gắn hồ sơ (`answer_profile_id` của P-M41). | S | 8C-2 |
| 8C-6 | = P-M86 (viết 26/12); 8C-3b thêm bảng, cột nào thì thêm luôn vào codec | M | 8C-2, 8C-4, P-A46 |
| 8C-7 | = [P-E41](../phieu/P-E41-lenh-tauri-menh-de.md) (viết 28/12). Lệnh Tauri Mệnh đề | M | 8C-6, P-B24 |
| 8C-8 | = [P-E21](../phieu/P-E21-man-menh-de.md) (viết 28/12). Giao diện Mệnh đề (phần hình theo P-T15, dữ liệu mẫu) Gợi ý «Đã đoán sẵn» người chứng kiến theo người có mặt ở cảnh: TL thêm phương thức đọc theo cảnh vào `timeline.v1` khi viết phiếu này; lõi P-M41 bắt buộc người nhận (lựa chọn A1, 21/12). | M | dữ liệu mẫu đợt 4 |
| 8C-10 | = [P-M92](../phieu/P-M92-hop-dong-doc-prop-v1.md) (viết 28/12). Hợp đồng đọc Mệnh đề cho Tìm kiếm (TK-05, P-T07), khuôn P-M19 (thêm 28/12) | S | 8C-2 |

### 8A · M3 Quan hệ và thế giới

Đã có: loại quan hệ và họ 17 (P-M03), `create_relation_type` trong `m03_rel`. P-M12 chỉ chuyển `wiki_attribute_refs` khi gộp hồ sơ; chuyển `rel_relations` là 8A-9 (sửa 21/12).

| Nhãn | Nội dung | Cỡ | Chặn |
|---|---|---|---|
| 8A-1 | Quan hệ trực tiếp (WIKI-11 cơ bản): thêm quan hệ chọn thẳng loại, thái độ hai nửa cạnh, tính chất của loại (đối xứng, tối đa, không vòng), khoảng tồn tại `rel_spans`, kiểm chỉ báo lỗi chắc chắn sai | M | Q2 |
| 8A-2 | Gỡ quan hệ (QH-01): hiện cả hai chiều, xóa loại chuyển hoặc gỡ cặp, khôi phục; Lưu trữ hồ sơ ẩn quan hệ. Loại mẫu (`builtin_code`) chỉ Lưu trữ, không xóa hẳn. | S | 8A-1 |
| 8A-3 | Cây gia đình và xưng hô tự tính; cây nằm trong của nơi chốn (WIKI-11, WIKI-14 cơ bản) | M | 8A-1 |
| 8A-4 | Thang cấp bậc lớn, cây kỹ năng tổng (WIKI-13 cơ bản), kiểm `rel.rank_cross_system` Bậc và kỹ năng đã học là chuỗi mốc riêng của M3, không theo Q2: bậc tại mốc là lần giữ có mốc bắt đầu muộn nhất không sau mốc đó, trong cùng hệ. Migration cho phép `rank_id` trống (rời hệ, mất bậc) và thêm chỉ mục duy nhất theo biểu thức `(context_id, system_id, holder_id, from_mode, ifnull(from_chapter_id, x''), ifnull(from_scene_id, x''), ifnull(from_world_min, -1))`, vì SQLite coi các giá trị trống là khác nhau nên `UNIQUE` thường không chặn được trùng. `rel_skill_learned` dựng lại với khóa `learn_id`, thêm cột `lost INTEGER NOT NULL DEFAULT 0` (1 là mất kỹ năng từ mốc đó) và cùng kiểu chỉ mục duy nhất. «Đã học» không là loại quan hệ (P-M42 không gieo); danh sách quan hệ của hồ sơ hiện «đã học» đọc từ `rel_skill_learned`. Ca: Hạnh lên Trúc Cơ ở Chương 5, bị phế ở Chương 9: tại Chương 10 không có bậc; ghi hai lần Hạnh lên Trúc Cơ ở Chương 5: lần sau bị chặn (sửa 21/12, báo cáo định kì 08:30). | M | 8A-1 |
| 8A-5 | Hợp đồng đọc Quan hệ cho M7 và tab Quan hệ của hồ sơ (chưa có hợp đồng; TL viết `rel.v1` khi viết phiếu) | S | 8A-1 |
| 8A-6 | = P-M84 (viết 26/12) | M | 8A-1, P-A46 |
| 8A-6b | = [P-M96](../phieu/P-M96-codec-goi-thang-bac-va-ky-nang.md) (viết 28/12). Codec `m03_rel` mang thêm thang bậc và cây kỹ năng (bảng của P-M54, P-M55). P-M84 từ chối sao lưu khi các bảng này có hàng, nên phải gộp trước mọi lệnh ghi của chúng (thêm 28/12) | S | P-M84, P-M54, P-M55 |
| 8A-7 | = [P-E36](../phieu/P-E36-lenh-tauri-quan-he.md) (viết 28/12). Lệnh Tauri Quan hệ; lệnh ghi thang bậc, kỹ năng chờ 8A-6b | M | 8A-6, P-B24 |
| 8A-8 | = [P-E37](../phieu/P-E37-man-quan-he-cua-ho-so.md); nối kho thật [P-E38](../phieu/P-E38-noi-man-quan-he.md) (viết 28/12). Giao diện tab Quan hệ, sơ đồ (A18) | M | dữ liệu mẫu đợt 4 (P-D07, P-D08) |
| 8A-9 | Gộp hồ sơ (WIKI-15) gọi M3 chuyển quan hệ trong cùng giao dịch, ghi vào `wiki_merges.moved_links` để hoàn tác; quan hệ thành tự trỏ hoặc trùng thì Lưu trữ và liệt kê trong hộp gộp; vượt tối đa thì vào Cần đối chiếu (P-M57 chỉ trả `needs_review`; đưa vào Cần đối chiếu chờ điểm nối chung của N2, chưa có phiếu; phiếu đó đổi `needs_review` từ dãy ID phẳng sang có loại, vì từ P-M54, P-M55 dãy trộn quan hệ, lần giữ bậc và kỹ năng; nhật ký cũ chỉ có ID thì đọc là quan hệ). Ca: gộp Lão Lục vào Hạnh khi có «Lão Lục sư phụ của Hạnh»: quan hệ được Lưu trữ, hoàn tác gộp thì trả lại (09 M3 §3, 15 §4 hàng 8A) | S | 8A-1 |

### 8B · M5 Lịch và thời gian thế giới (bước 1: một dòng thế giới)

| Nhãn | Nội dung | Cỡ | Chặn |
|---|---|---|---|
| 8B-1 | Lịch hư cấu cơ bản (TL-10): lấy lịch quen rồi chỉnh con số (A16 chế độ Cơ bản), mốc lưu trên thời gian thế giới `start_world_min`, `end_world_min` là **nguồn** của mốc tuyệt đối; `['at', …]` chỉ giữ cách tác giả đã nhập để hiện lại; sửa hay đổi lịch không tính lại phút thế giới (09 M5 §3). Tạo dòng `line_kind = 'main'` khi Truyện bắt đầu dùng Lịch, thêm `UNIQUE (context_id) WHERE line_kind = 'main'`; `line_id` trống ở M7 và `cal_scene_times` nghĩa là dòng chính. | M | — (viết được sau khi TL đọc đủ A16 và đặc tả 30/11 §2–3) |
| 8B-2 | = P-M89 (viết 28/12). Công tắc: `tl.world` hoặc `tl.cal`, mốc theo lịch cần `tl.cal` (chốt 28/12 16:34). Gắn đầu, cuối cho cảnh; cuối trống lấy đầu cảnh kế theo thứ tự kể; cảnh thiếu giờ vào Cần xử lý (`scene_missing_time`) Cuối suy ra **không ghi** vào `end_world_min` mà tính lúc đọc theo `narrative_units` (P-M22); `end_world_min` chỉ có giá trị khi tác giả gắn cuối. Ca: cảnh 3.1 để trống cuối, dời cảnh 3.2 ra sau 3.3: cuối của 3.1 lấy đầu 3.3. Cảnh kế chưa gắn hoặc sớm hơn (hồi tưởng) thì cuối để trống. Ngưỡng nhảy thời gian đọc từ mốc gốc của Truyện; chưa có thì không áp ngưỡng. Bổ sung 28/12 (chủ dự án đồng ý 28/12 08:38): (a) `*_world_min` là gốc, `*_mark` kiểu `at` chỉ nhớ cách nhập, không dùng để tính lại; chú thích «dựng lại được» ở DDL `0001` viết ngược, đọc theo dòng này. Sửa lịch xong thì nhãn hiện theo quy đổi của phút, có thể khác mốc đã nhập. (b) Dạng mốc: `["w", <phút>]` hoặc `["at", <calendar_id>, {<level_id>: <số>}]`; bậc thiếu nghĩa là độ chính xác dừng ở bậc nhỏ nhất có mặt; P-D07 và 8B-5 dùng đúng dạng này. (c) Dòng chính luôn lưu `line_id` trống, không ghi ID; `lich.v1` trả ID dòng chính đã giải. Mẫu `du_lieu_mau/workspace.sql` đang ghi ID ở `cal_scene_times`, sửa trong PR của phiếu này. (d) Suy cuối thì bỏ qua cảnh kế chưa có bản văn. (e) `scene_missing_time` chỉ mở cho cảnh đứng sau cảnh đầu tiên đã gắn giờ theo thứ tự kể, và cảnh có đầu mà không suy được cuối; xét lại khi giờ, lịch hay thứ tự kể đổi, tự đóng khi đủ. Ca: Truyện 300 Chương chưa gắn giờ nào thì không có việc nào. | M | 8B-1, P-M22 |
| 8B-3 | = P-M90 (viết 28/12; người tham gia sự kiện, góc nhìn từng lần kể, quan hệ nhân quả chưa phiếu nào nhận). Sự kiện, mốc bắt đầu, lịch sử trước truyện, thứ tự tương đối trước/sau/đồng thời; một sự kiện kể qua nhiều cảnh. Mốc gốc của Truyện (`cal_story_origins`) kèm ngưỡng nhảy thời gian mà 8B-2 đọc: ca hai cảnh cách xa hơn ngưỡng thì cuối của cảnh trước để trống | M | 8B-1 |
| 8B-4 | = [P-M97](../phieu/P-M97-bo-lich-dang-dung.md) (viết 28/12). Bỏ lịch đang dùng (TG-01): kiểm ảnh hưởng, ẩn liên kết giữ giá trị gốc, `calendar_link_hidden`, khôi phục | S | 8B-2 |
| 8B-5 | = [P-M98](../phieu/P-M98-lich-v1-tren-du-lieu-that.md) (viết 28/12). Hợp đồng đọc `lich.v1` chạy trên dữ liệu thật thay bản giả (khuôn P-M19, P-M22); giờ sự kiện, mốc gốc chỉ có phút (P-M90); giải ID dòng chính cho giờ cảnh | S | 8B-2, 8B-3 |
| 8B-6 | = [P-M99](../phieu/P-M99-codec-goi-lich.md) (viết 28/12). Codec gói `m05_cal`; mang nguyên cả phút lẫn mốc, không tính phút lại từ mốc `at` | M | 8B-3, P-A46 |
| 8B-7 | = [P-E39](../phieu/P-E39-lenh-tauri-lich.md) (viết 28/12). Lệnh Tauri Lịch | M | 8B-6, P-B24 |
| 8B-8 | = [P-E22](../phieu/P-E22-man-bo-lich.md), [P-E23](../phieu/P-E23-man-gan-gio-va-truc-the-gioi.md) (viết 28/12). Giao diện Lịch, trục thế giới (A16, P-T17) | M | dữ liệu mẫu đợt 4 |

Bước 2 của M5 (nhiều lịch, sự kiện lặp, thời gian đặc biệt, nhánh, du hành, lượt lặp: TL-09, TL-11, TL-12) để đợt sau; DDL đã giữ chỗ `cal_world_lines`.

### 9 · M7 Dữ kiện theo mốc (bước 1: trạng thái theo mốc)

| Nhãn | Nội dung | Cỡ | Chặn |
|---|---|---|---|
| 9-1 | Migration `m07_moc/0002` (cột thiếu, CHECK mode ↔ cột, `line_id`) | S | Q2, Q3, Q4 |
| 9-2 | Trạng thái theo mốc (WIKI-07): ghi trạng thái của hồ sơ với biên mốc theo vị trí kể (Chương, cảnh; neo ở 9-10) qua `timeline.v1`; tra trước, trong, sau; «Chưa xác định», «Cần đối chiếu» | M | 9-1, P-M22 |
| 9-3 | Lịch sử thay đổi và cảnh báo khi dời mốc (WIKI-08), `moc_shift_impact`; đích bị Lưu trữ vào Cần gắn lại «Lịch sử thay đổi» (WIKI-08) là chuỗi bản ghi `moc_fact_states` của cùng hồ sơ và thuộc tính, xếp theo mốc, không phải lịch sử các lần sửa. Việc rà gộp theo dữ kiện (`dedupe = "shift:<fact_id>"`). | M | 9-2 |
| 9-4 | = [P-K01](../phieu/P-K01-du-kien-theo-moc-the-gioi.md) (viết 28/12). Mốc thế giới theo sự kiện (mode `world`, `event`). Trước khi có lệnh ghi phải xong ba việc (thêm 28/12): đường đọc của M7 nhận hai chế độ này (`READABLE` ở `storage.rs` nay bỏ qua lặng lẽ); `moc.v1` có chế độ biên và lý do tương ứng (chốt khi viết phiếu: giữ v1 hay lên v2); codec P-M85 mang thêm cột, vì nay một hàng `world` là cả Truyện không sao lưu được | M | 9-2, 8B-3, 9-6 |
| 9-5 | Quan hệ có hiệu lực theo mốc (Sở hữu, Đang giữ) | M | 9-2, 8A-5 |
| 9-6 | = P-M85 (viết 26/12) | M | 8A-6, 9-2, P-A46 |
| 9-7 | Phần hình = [P-E24](../phieu/P-E24-man-wiki-x-timeline.md) (viết 28/12); phần lệnh = [P-E43](../phieu/P-E43-lenh-tauri-du-kien-theo-moc.md), nối kho thật = [P-E44](../phieu/P-E44-noi-wiki-x-timeline.md). Lệnh Tauri và giao diện Wiki × Timeline (A5) | M | 9-6, 9-9, P-B24 |
| 9-8 | Hợp đồng đọc `moc.v1` cho Tìm kiếm (TK-07, P-T07) và A5, khuôn P-M19 | S | 9-2 |
| 9-9 | Gỡ bản ghi theo mốc là đánh dấu, giữ ở Lịch sử và lấy lại được (A1.2 #107, thêm 24/12) | S | 9-3 |
| 9-10 | = [P-K02](../phieu/P-K02-du-kien-theo-doan-van.md) (viết 28/12). Biên theo neo (mode `anchor`), phần P-M47 để lại; cần `timeline.v1` cho biết chỗ bắt đầu của cảnh trong Chương; codec và đường đọc như 9-4 (thêm 28/12) | M | 9-2, 9-6 |

Bước 2 của M7 (bản chất, vỏ bọc, ai biết, ai tin sai, mức tiết lộ, mốc thử và mốc chốt: TM-01, TM-02, TL-08) để đợt sau.

### Dùng chung

| Nhãn | Nội dung | Chặn |
|---|---|---|
| 4-D | Dữ liệu mẫu đợt 4 cho vỏ giao diện (khuôn P-D06) | Q1, Q2 (hình dạng dữ liệu) |
| 4-T | Rà thiết kế P-T15, P-T17, A16, A18, A5 so với DDL sau khi chốt Q1–Q4 | Q1–Q4 |
| 4-S | Timeline báo mô-đun khi cảnh đổi chỗ (P-M66, thêm 24/12) | P-A60, P-B43 |

## 4. Thứ tự đề nghị

1. Chủ dự án chọn Q1–Q4.
2. Làm song song: P-M40 (đã sẵn sàng), 8B-1, 9-1, 8A-1 (sau Q2), 8C-2 (sau Q1).
3. Sau khi P-M22, P-A46 gộp: 8B-2, 9-2 và các codec.
4. Lệnh Tauri sau codec và P-B24; giao diện dựng song song bằng dữ liệu mẫu.
