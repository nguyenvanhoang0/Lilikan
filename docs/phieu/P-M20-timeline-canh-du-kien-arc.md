# P-M20 · Timeline: cảnh dự kiến theo Truyện hoặc Quyển và Arc phủ lên thứ tự kể

- **Tạo lúc** 2026-12-17 10:10 (UTC+07:00)
- **Ảnh hưởng đến** phiếu phần cảnh và neo (P-M21, dự kiến), lệnh Tauri Timeline (P-B43, dự kiến).
- **Bản sửa của** Không có. Bước 7C §1 của [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) (phần không có neo), danh sách đợt 3 ngày 17/12.

- **Làn** D · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** không; **Mở khóa** P-M21, P-B43 (dự kiến), [P-A32](P-A32-diem-noi-vong-doi-quyen.md)

## Mục lục đọc

**5 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M20`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 824–848 | 824–848 | 484 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 904–910 | 904–910 | 151 |
| 3 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 2.4. Vị trí Ý tưởng, Wiki và cảnh dự kiến theo Quyển | 72–82 | 286 |
| 4 | `docs/phat-trien/sqlite/workspace/m04_tl/0001_khoi_tao.sql` | dòng 1–99 | 1–99 | 575 |
| 5 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 162–170 | 162–170 | 90 |

Ngoài bảng: `modules/m02_wiki/mod.rs` (kiểu mô-đun, kiểm tính năng), `foundation/n1_vault/object_registry.rs` (kind `tl_scene`), `foundation/n1_vault/archive.rs`, `foundation/n2_library/chapter.rs` (đọc thứ tự kể của Chương ngoài và trong Quyển).

## Mục tiêu

Tác giả lập Timeline của Truyện, ghi cảnh dự kiến khi chưa có Doc hay Chương (ở Truyện hoặc đặt vào Quyển), sắp thứ tự dự kiến, tạo Arc gồm Chương hoặc cảnh, và đọc lại cấu trúc Truyện → Quyển → Chương có Arc phủ lên. Kiểm bằng ca 7C bước 1: hai Arc chồng lấn và một Chương ngoài Quyển hiện đúng thứ tự kể.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` (tệp mới theo ca dùng và bộ thử). Không sửa phần nền, DDL, migration, lệnh Tauri. Không ghi `tl_scene_parts`, `tl_anchor_issues`, `tl_mentions`, `tl_lanes` (phiếu sau).

## Hợp đồng

- **Timeline:** tạo, đổi tên Timeline `story` cho ngữ cảnh của Truyện (mỗi ngữ cảnh tối đa một Timeline `story`; tạo lần hai trả Timeline có sẵn); Timeline `standalone` có ở Thư viện.
- **Loại cảnh:** khi tạo Timeline đầu tiên của một phạm vi, nạp sáu loại builtin của `[tl_scene_type]` vào `tl_scene_types` nếu chưa có (lần sau chỉ bù hàng thiếu, giữ tên và màu tác giả đã đổi).
- **Cảnh dự kiến:** tạo `objects` kind `tl_scene` và hàng `tl_scenes` (`planning_code = planned`), `volume_id` tùy chọn; sửa tiêu đề, tóm tắt, loại; dời giữa «Chưa phân bổ» (`volume_id` NULL) và một Quyển cùng Truyện (17 §2.4: khác Truyện thì `input.invalid`); đổi thứ tự dự kiến bằng `plan_sort_key` (chuỗi xếp được chèn giữa, không đánh số lại các cảnh khác); Lưu trữ và khôi phục qua `archive.rs`.
- **Arc:** tạo, đổi tên, đổi màu; thêm, gỡ thành viên là cảnh hoặc Chương của cùng ngữ cảnh (`tl_arc_members`, chỉ mục duy nhất chặn trùng); một Chương hoặc cảnh thuộc được nhiều Arc. Các Timeline độc lập trong cùng ngữ cảnh Thư viện dùng chung danh sách Arc, kể cả Arc rỗng. Lớp phủ của mỗi Timeline chỉ gắn lên cảnh của Timeline đó.
- **Đọc:** cấu trúc theo thứ tự kể: Quyển → Chương (đọc từ N2), Chương ngoài Quyển đúng vị trí kể, nhóm «Chưa phân bổ» và cảnh dự kiến theo `plan_sort_key`; mỗi mục kèm danh sách `arc_id` phủ lên. Giữ khóa cảnh cũ, kể cả khóa rỗng hoặc trùng. Đọc theo khóa, thời điểm tạo rồi ID cảnh. Khi hết khe chèn, trả `conflict.state` và giữ nguyên các hàng cũ.
- Ghi kiểm `tl.lin` theo nơi thực thi. Tính năng tắt trả `conflict.state`, đọc vẫn chạy. Tạo cảnh dùng Quyển đích hoặc ngữ cảnh của nhóm Chưa phân bổ. Sửa, Lưu trữ và khôi phục dùng vị trí hiện hành. Dời kiểm cả nơi đi và nơi đến. Arc dùng phạm vi ngữ cảnh. `create_story_scene` nhận ngữ cảnh Truyện và tên Timeline từ bên gọi, có thể khởi tạo Timeline trong cùng giao dịch ghi cảnh. `create_scene` dùng khi đã có khóa Timeline.
- Không phát sự kiện mới; không có bộ chiếu tìm kiếm (Tìm cảnh là `search.scene`, mức Nâng cao).

## Miền hỗ trợ

Chỉ các mã MHT. Trong miền: vài trăm Chương, vài nghìn cảnh, vài chục Arc mỗi Truyện; một nhánh chính. **Ngoài miền:** phần cảnh và neo, cảnh gắn văn bản (P-M21), làn góc nhìn (`tl.multi`), thời gian thế giới (M5), nhánh phụ.

## Quyết định TL 17/12 (gỡ Dừng vá sau vòng 2, PR #321)

Chủ dự án giao TL gỡ rối. Hướng đã chọn: **giữ phần kiểm tính năng ở P-M20, tách vòng đời Quyển**.

- **Kiểm tính năng theo nơi thực thi** (17 §4.1): tạo cảnh lấy `tl.lin` hiệu lực ở Quyển đích nếu có, ở Truyện nếu «Chưa phân bổ»; kiểm **trước** khi dùng lại hoặc khởi tạo Timeline `story` duy nhất, rồi khởi tạo Timeline và ghi cảnh trong cùng giao dịch. Cảnh đầu tiên ở Quyển bật phải tạo được khi Truyện tắt. Sửa, dời, Lưu trữ, khôi phục cảnh: đọc vị trí **hiện hành** của cảnh rồi kiểm ở đó; dời thì kiểm cả nơi đi và nơi đến. Arc kiểm ở Truyện.
- Ca bắt buộc thêm: Truyện tắt + Quyển bật → tạo cảnh đầu được, có đúng một Timeline; Truyện bật + Quyển tắt → tạo bị từ chối, không có Timeline dư; sửa cảnh ở Quyển bật khi Truyện tắt → được, chiều ngược → từ chối; gửi lại cùng `op_id` và giao dịch hủy → không có Timeline hay cảnh dư.
- **Xóa và Lưu trữ Quyển có cảnh dự kiến (B2) chuyển sang [P-A32](P-A32-diem-noi-vong-doi-quyen.md).** Cho tới khi P-A32 gộp, đây là **ngoài miền** của P-M20: xóa Quyển còn cảnh trả lỗi và không ghi gì; Lưu trữ Quyển giữ cảnh theo Quyển đã Lưu trữ (không mất dữ liệu). Bỏ hai ô Nghiệm thu B2 khỏi phạm vi P-M20.
- Thêm **một vòng 4 chỉ xét kiểm tính năng** ở trên; còn Chặn ở đây thì gộp phần đạt và tách tiếp.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Timeline và loại cảnh
- [x] Cảnh dự kiến: tạo, sửa, dời, thứ tự, Lưu trữ
- [x] Arc và thành viên
- [x] Đọc cấu trúc, bộ kiểm đầy đủ, Bàn giao
- [x] Kiểm khả dụng tại nơi thực thi theo quyết định TL 17/12

## Nghiệm thu

- [x] Truyện chưa có Chương: tạo 3 cảnh dự kiến ở «Chưa phân bổ», đọc ra đúng thứ tự tạo.
- [x] Chèn cảnh giữa cảnh 1 và 2: thứ tự mới đúng, `plan_sort_key` của cảnh 1, 3 không đổi.
- [x] Đặt cảnh vào Quyển 1 cùng Truyện: được; vào Quyển của Truyện khác: `input.invalid`.
- [x] Arc A gồm Chương 1–3, Arc B gồm Chương 3–5, Chương 6 ngoài Quyển: đọc cấu trúc ra Chương 3 có cả A và B, Chương 6 đúng vị trí kể.
- [x] Thêm cùng Chương vào Arc A hai lần: một hàng thành viên.
- [x] Tạo Timeline `story` lần hai cho cùng Truyện: trả Timeline có sẵn.
- [x] Đổi tên loại «Hành động» rồi tạo Timeline cho Truyện khác: Truyện cũ giữ tên đã đổi.
- [x] `tl.lin` tắt: ghi bị từ chối, đọc vẫn được; bật lại dữ liệu giữ nguyên.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. Kiểm cục bộ đã đạt; CI 5/5 trên `e61e91f`, gộp 17/12 (`b1a13c4`, PR #321).

### Kiểm tính năng theo nơi thực thi

- [x] Truyện tắt và Quyển bật. Tạo được cảnh đầu tiên cùng một Timeline Truyện. Gửi lại cùng `op_id` trả cùng cảnh. Tạo cảnh thứ hai dùng chung Timeline.
- [x] Truyện bật và Quyển tắt. Tạo cảnh đầu tiên bị từ chối trước khi ghi Timeline hoặc cảnh.
- [x] Ép lỗi tại lệnh chèn cảnh đầu tiên sau khi đã ghi Timeline và đối tượng. Cả Timeline, loại cảnh mặc định và đối tượng cảnh quay lui. Gửi lại thành công chỉ tạo một Timeline và một cảnh.
- [x] Sửa cảnh kiểm theo Quyển hiện hành ở cả hai chiều ghi đè Truyện–Quyển.
- [x] Dời cảnh kiểm cả hai đầu, kể cả khi một đầu là Chưa phân bổ. Lượt từ chối giữ nguyên vị trí và khóa.
- [x] Lưu trữ và khôi phục cảnh kiểm theo vị trí đã lưu. Lượt từ chối giữ vòng đời cũ, lượt thành công giữ vị trí.

## Không làm

Phần cảnh, neo, Cần xử lý (P-M21); hợp đồng đọc `timeline.v1` thật (P-M22); Wiki theo Chương và cảnh (P-M28); lệnh Tauri, giao diện. Lựa chọn cho cảnh đi theo Quyển vào Lưu trữ thuộc phiếu giao diện sau.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 5/5 mục phiếu. Tra 17 §4.1, ma trận điều hướng dòng 286–293 và chữ ký đọc cấu hình N6 để đối chiếu nơi thực thi. Tra ca đổi Doc trong `src-tauri/src/tests/activity.rs` để chẩn đoán lượt kiểm nhanh. Đọc quyết định gỡ Dừng vá trên [PR TL #331](https://github.com/nguyenvanhoang0/Lilikan/pull/331).
- **Đã xong** Tạo cảnh đầu và khởi tạo Timeline trong cùng giao dịch, kiểm `tl.lin` ở đích trước khi ghi. Sửa, Lưu trữ và khôi phục dùng vị trí hiện hành. Dời kiểm cả hai đầu. Tạo cảnh tại Quyển bật hoạt động khi Truyện tắt. Commit mã `337ca54`.
- **Kiểm** `cargo test -p lilikan-core --lib modules::m04_tl::tests::review_r2` đỏ 7/7 trên `ef4e20d`. Ca cảnh đầu đi qua luồng cũ tạo Timeline rồi tạo cảnh. Ca ép lỗi chạm lệnh chèn sau khi đã ghi Timeline và đối tượng. Sau sửa, 21/21 ca M4 đạt. Bộ Rust, SQLite, hợp đồng, `tools/check_*.py` và ba lệnh pnpm đạt. Ca Tauri đổi Doc đỏ ở lượt nhanh, sau đó xanh khi chạy riêng và khi chạy lại toàn bộ với `RUST_TEST_THREADS=3`. Xem CI trên PR.
- **Tự kiểm** Đã rà góp ý và quyết định TL. Phép kiểm ở nơi thực thi dùng chung trong các ca dùng cảnh. Kiểm đích, khởi tạo Timeline và ghi cảnh dùng cùng giao dịch. Các ca ngoài phạm vi hiện tại theo quyết định TL.
- **Còn mở** Hà kiểm lại phần tính năng theo phạm vi PR TL #331. B2 về vòng đời Quyển thuộc [P-A32](P-A32-diem-noi-vong-doi-quyen.md). Việc dùng chung khóa xếp và điều kiện đọc N2 ở lượt dọn mã.
- **Tiêu hao** Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh không có số đo. Số phiên 4.
