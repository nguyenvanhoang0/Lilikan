# P-G89 · Năm chỗ nhỏ ở lõi Timeline và Quan hệ: chèn cảnh sau khi xóa Quyển, chuyển loại quan hệ, mở cây gia đình

- **Tạo lúc** 2027-01-01 10:40 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, Quan hệ.
- **Bản sửa của** Không có. [kiểm định mã nguồn 1/1 9:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/0948.md), mục 1, 2, 4. TL sửa 1/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1130.md). Ca 8, 9 từ [#1806](https://github.com/nguyenvanhoang0/Lilikan/pull/1806) và [đối chiếu mục đích 1/1 12:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1212-bo-cong-cu.md) (MD-356). TL sửa 1/1 theo mô phỏng [#1828](https://github.com/nguyenvanhoang0/Lilikan/pull/1828). TL sửa 1/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1430.md). TL sửa 1/1 theo mô phỏng [#1841](https://github.com/nguyenvanhoang0/Lilikan/pull/1841). TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2230.md).

- **Làn** D · **Bước** Đợt 4 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N1) · **Mô phỏng** #1841 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G89`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/volume_lifecycle.rs` | dòng 19–135 | 19–135 | 396 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 464–594 | 464–594 | 465 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 329–449 | 329–449 | 433 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 275–336 | 275–336 | 195 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/chapter_scenes.rs` | dòng 200–240 | 200–240 | 159 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/direct/removal/batch.rs` | dòng 1–206 | 1–206 | 853 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/direct/removal/types.rs` | dòng 1–285 | 1–285 | 958 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 64–183 | 64–183 | 373 |
| 9 | `crates/lilikan-core/src/modules/m03_rel/commands/read_models.rs` | dòng 65–200 | 65–200 | 547 |

## Mục tiêu

Xóa Quyển 2 có hai cảnh dự kiến trong khi «Chưa phân bổ» cũng có hai cảnh: bốn cảnh nằm nối nhau, kéo một cảnh vào giữa hai cảnh nào cũng được. Nay bốn cảnh xen kẽ, và kéo vào giữa hai cảnh trùng khóa luôn báo «Thứ tự cảnh vừa đổi ở nơi khác» dù không ai đổi.

## Bất biến

1. Cấp lại khóa không đổi thứ tự đang thấy của cảnh nào.
2. Cùng một bộ quan hệ thì thêm một quan hệ và chuyển cả loại cho cùng một kết luận về số tối đa.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu; xóa Quyển, cất Quyển | — | cảnh của Quyển đứng **sau** các cảnh sẵn có, đúng thứ tự cũ |
| 2 | Kho đã có sẵn hai cảnh trùng khóa, chèn vào giữa | giữa lượt ghi | cấp lại khóa cho cả nhóm rồi chèn, trong một giao dịch; cảnh ở Lưu trữ giữ chỗ tương đối |
| 3 | Khôi phục Quyển, Hoàn tác xóa Quyển | — | cảnh về đúng chỗ trong Quyển, như nay |
| 3b | Xóa Quyển, sắp lại hai cảnh ở «Chưa phân bổ», rồi Hoàn tác | — | về Quyển theo thứ tự đang thấy; không lỗi |
| 4 | Sau lượt gộp hồ sơ, một món đồ có hai người «đang giữ»; chuyển loại khác sang «đang giữ» cho hồ sơ không liên quan | — | nhận |
| 5 | Như ca 4 mà lượt chuyển thêm người thứ ba vào đúng món đồ đó | — | từ chối, lỗi chỉ đúng cặp |
| 6 | Bỏ loại đang vượt số rồi lấy lại | — | lấy lại được |
| 6b | Loại có sẵn một vòng (sau khi gộp hồ sơ), bỏ rồi lấy lại | — | lấy lại được |
| 7 | Mở cây gia đình của Truyện 3.000 Chương, chọn một Chương | — | đọc đồ thị và mạch kể **một** lần cho cả ba phép tính; kết quả như nay; ghi số đo |
| 8 | Đổi tên một kỹ năng gắn hồ sơ đang ở Lưu trữ, không đổi hồ sơ | — | được; nay lõi trả `notfound.archived` |
| 9 | Quyển 1 tắt Timeline, Quyển 2 bật; dời Chương có ba cảnh từ 1 sang 2; chiều ngược lại | — | sửa, cất, lấy lại cảnh theo công tắc của Quyển **chứa Chương**; nay theo Quyển cũ nên báo «đang tắt ở đây». Cảnh dự kiến giữ như nay |
| 10 | Mở cây kỹ năng tổng, hỏi ai đang biết từng kỹ năng ở Chương 31 ([P-F30](P-F30-nhap-cay-ky-nang.md)) | — | lệnh chỉ đọc `rel_skill_learners_get` { `context_id`, `tree_id`, `unit` }: mỗi kỹ năng kèm người đang biết, cùng luật với `skills_at`; số câu SQL không theo số người. Khuôn `rel_rank_holders_get` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` (`scene.rs`, `volume_lifecycle.rs`, chỗ xét công tắc), `crates/lilikan-core/src/modules/m03_rel/direct/`, `skills/` (ca 8), `commands/read_models.rs`, và bộ thử. `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại sự kiện, phiếu cho phép). `src-tauri/src/relation.rs`, `main.rs`, `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh ở ca 10, phiếu cho phép); lệnh đọc mới khai vào ca quét của P-G31 (`story_archive/queries.rs`); tệp sinh. Không migration, không giao diện.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Ca 1:** cấp khóa mới **ngay lúc nhả cảnh**, nối sau nhóm đang có, giữ thứ tự tương đối. Không cần nhớ khóa cũ: cả nhóm cùng về Quyển thì vẫn đúng thứ tự với nhau. TL đã sửa Bất biến 3 của [P-A32](P-A32-diem-noi-vong-doi-quyen.md) cho khớp; câu chú thích cũ ở `volume_lifecycle.rs` sửa kèm. Ca 2: cùng cách với `renew_keys` của [P-A97](P-A97-ban-thao-doi-duoc-va-giu-thu-tu.md), nhưng hàm đó riêng của N2 và ghi vào `structure_op_items`; viết một hàm nhỏ trong `m04_tl/scene.rs`, không mở N2.
- **Ca 3b:** `move_scene` nay vô hiệu chỗ về của Quyển mỗi lần khóa đổi. Chỉ vô hiệu khi cảnh được đưa sang **Quyển khác**; `taking_back.rs` cũng so chuỗi khóa cũ nên sửa kèm; `undo_skips_a_scene_moved_back_to_the_same_unallocated_position` giữ nguyên.
- **Ca 8:** so hồ sơ theo ID sau khi đi hết chuyển hướng gộp.
- **Ca 9:** xét Quyển của Chương chứa **phần đầu** của cảnh, đọc thẳng `chapter_placements`, không lọc Lưu trữ; thiếu hàng thì theo cột cũ. Đừng gọi `chapter_volume` của `chapter_scenes.rs`: hàm đó trả `notfound.object` khi Chương hay Quyển đã cất.
- **Ca 6, 6b:** kho không nhớ chỗ vượt số hay vòng nào đã có từ trước, và hai bộ thử của P-M52 (`restores_variant_and_checks_cycles`, `mentor_cycle_after_edit`) đòi báo `cycle` khi khoảng bị sửa sau lúc chuyển. Vì vậy: lúc **bỏ** loại, ghi một sự kiện `core_events` loại `rel.type_removed`, `payload` gồm `op_id` và `items` là **mã mọi quan hệ** đang nằm ở chỗ vượt số hay vòng (`batch::validate` dừng ở lỗi đầu nên phải gom riêng), áp cho cả «gỡ hết» lẫn «chuyển loại»; lúc lấy lại thì các quan hệ đó tính là «đã có», quan hệ khác vẫn từ chối như nay. Không có sự kiện (lượt bỏ trước phiếu này, sự kiện đã dọn, hay kho dựng từ gói) thì như nay. Hai bộ thử P-M52 giữ nguyên kỳ vọng.
- Ca 4, 5: chỉ báo khi chỗ vượt số có quan hệ **đang chuyển** góp vào, như phần vòng đã làm ở P-G06. Một bộ ca chạy qua cả hai bản luật.
- #1806 (P-E62) và #1786 (P-G13) sửa cùng `skills/mod.rs`, `removal.rs`, `removal/types.rs`: lấy `main` sau khi hai PR đó gộp.
- Ca 7: [P-G78](P-G78-me-ke-em-chong-co-ten-goi.md), [P-G83](P-G83-qua-doi-thi-con-ho-hang.md) sửa cùng tệp; bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06; 5.000 quan hệ, 3.000 Chương.
- **Ngoài miền:** màn bỏ loại quan hệ.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 4, 6, 9 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật số tối đa.

## Bàn giao

- **Đã đọc:** 9/9. Đọc thêm: `taking_back.rs`, `chapter_scenes.rs` (phần đầu của cảnh), `ranks/read.rs` (khuôn ca 10), `configuration/scope.rs` (công tắc của Quyển đã cất).
- **Đã xong:** ca 1 đến 10. Bảng ca → bộ thử ở thân [#2007](https://github.com/nguyenvanhoang0/Lilikan/pull/2007).
  - Ca 1: nhóm rời Quyển đã đứng sau sẵn, như khi «Chưa phân bổ» trống, thì giữ khóa cũ; nhờ vậy các ca so chuỗi khóa của P-A32, P-G33 không phải sửa.
  - Ca 2: ca `legacy_scene_keys_…` của P-M20 đòi từ chối khi trùng khóa, nay đòi chèn được.
  - Ca 7: P-G78 đã gom ba phép tính; phiếu này thêm ca đếm. Số đo 3.000 Chương, bản debug: một lượt đọc 10,9 ms, ba lượt 27,2 ms.
  - Ca 6: 2.000 quan hệ, bản debug: chuyển loại 40 ms, lấy lại 14 ms.
- **Kiểm:** kết quả ở thân PR.
- **Còn mở:**
  - Ca 10: lõi Quan hệ dùng số câu cố định, nhưng cổng Wiki thật đọc từng hồ sơ; P-C49 ca 6 sửa chỗ đó.
  - `recorded_removal` tìm `op_id` trong `payload`: bên gộp sau đổi sang hàm chung của P-C49.

**Câu hỏi cho TL:**
1. Ca 9, Quyển chứa Chương đã vào Lưu trữ: N6 từ chối đọc công tắc của Quyển đã cất (`notfound.archived`), nên lõi theo công tắc của Truyện, như nay. Chương ở Lưu trữ trong Quyển đang mở thì theo Quyển. Có cần đọc công tắc cũ của Quyển đã cất không?
2. Ca 6b, loại **không hướng** có cờ chống vòng: giữ luật cũ (có sẵn vòng thì không lấy lại được). Không loại mẫu nào như vậy và màn không tạo được; chỉ có ở gói dựng tay.
