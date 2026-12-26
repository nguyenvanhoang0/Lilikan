# P-M41 · Mệnh đề: lượt theo cảnh hoặc Chương, loại lượt và người trong lượt

- **Tạo lúc** 2026-12-20 22:30 (UTC+07:00)
- **Ảnh hưởng đến** phiếu luật R01–R25 và điểm kết thúc (8C-3), lượt mất cảnh (8C-4), codec `m06_prop` (8C-6), [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), `danh_muc_ma.toml` mục `[m06.prop]` (thêm 20/12), 09 M6 (MD-02 phần dữ liệu), hợp đồng D-03.
- **Bản sửa của** Không có. Phiếu 8C-2 của Kế hoạch đợt 4, viết 20/12 sau khi chủ dự án chốt Q1 (22:03): `prop_turns` thiếu loại lượt, người nói, người nghe mà A8 cần; phiếu này thêm migration `m06_prop/0002` và chốt phần dữ liệu của D-03. Sửa 21/12 theo báo cáo định kì 23:30, 05:30, 07:30: lấy lại `chapter_id` mỗi lần ghi, `hidden` chỉ do tác giả đổi, Độc giả trong lượt, đáp án gắn hồ sơ. Sửa 21/12 theo mô phỏng (nhóm 3): kiểm phạm vi hồ sơ qua `objects` trước `wiki.v1.profile_get`. Sửa 21/12 theo mô phỏng #501 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo báo cáo định kì 08:30: chặn hai hàng Độc giả cùng vai. Sửa 21/12 theo lựa chọn A1 (chủ dự án 13:54): «Chứng kiến» bắt buộc có người nhận, lõi không tự điền. Sửa 22/12 (TL) theo mục 🔴 của PR #532 đã đối chiếu với main `63741d6`. Sửa 22/12 (TL) theo mô phỏng #579, chủ dự án đồng ý 20:03: một bảng trường theo loại lượt, đáp án của Chứng kiến và Bằng chứng, thứ tự, sửa và tắt lượt, Timeline tắt, cột ngụ ý, dữ liệu mẫu; mở phiếu.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Mô phỏng** #579 đã duyệt 22/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M40](P-M40-menh-de-tao-dap-an-nguoi-tham-gia.md) đã gộp #530, cùng thư mục, bảng mệnh đề và đáp án; [P-M22](P-M22-hop-dong-doc-timeline-v1-that.md) đã gộp 21/12 #517); **Mở khóa** 8C-3, 8C-4, 8C-6 (Kế hoạch đợt 4)

## Mục lục đọc

**8 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M41`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | M6. Mệnh đề | 987–1016 | 504 |
| 2 | `docs/thiet-ke/van-ban/A8-Menh-de.md` | dòng 1–41 | 1–41 | 421 |
| 3 | `docs/phat-trien/sqlite/workspace/m06_prop/0001_khoi_tao.sql` | dòng 22–78 | 22–78 | 307 |
| 4 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 337–343 | 337–343 | 85 |
| 5 | `docs/phieu/P-M40-menh-de-tao-dap-an-nguoi-tham-gia.md` | Bất biến | 27–37 | 601 |
| 6 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 57–165 | 57–165 | 550 |
| 7 | `crates/lilikan-core/src/modules/m06_prop/validation.rs` | dòng 81–197 | 81–197 | 330 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 191–322 | 191–322 | 498 |

## Mục tiêu

Mệnh đề «Ai làm vỡ chậu cây?» (Truyện A, bắt đầu ở cảnh 20.1) có ba lượt: cảnh 20.1 «Chứng kiến», tác giả chọn người chứng kiến là Anh thợ; cảnh 20.3 «Nói», Anh thợ nói với Lan và Minh đáp án «Dũng», Lan Tin, Minh Nghi, kèm ngụ ý sang mệnh đề «Dũng có nói dối không?» đáp án «Có»; cảnh 22.2 «Bằng chứng» cho Ông lão. Lượt 20.1 và 22.2 không ghi đáp án (theo sự thật). Đọc lượt của mệnh đề theo thứ tự kể; tắt lượt 20.3 rồi bật lại. Tắt Timeline ở Truyện A: ba lượt hiện theo Chương 20, 20, 22; bật lại về đúng cảnh.

## Bất biến

1. **Một lượt thuộc một mệnh đề, gắn một chỗ kể.** Lượt luôn có `chapter_id` (Chương chứa cảnh, để dùng khi Timeline tắt) và có `scene_id` khi gắn cảnh; cảnh phải là `tl_scene` cùng phạm vi, Chương của cảnh **lấy lại ở mỗi lần ghi lượt**, không import M4, theo đúng cách P-M40 đã làm ở `m06_prop/validation.rs` (sửa 22/12, TL): `Scene` của `timeline.v1.scene_get` không có `chapter_id`, nên `scene_get` chỉ dùng để biết cảnh tồn tại và `planning` (loại `cut`); Chương đọc từ đơn vị có đúng `scene_id` đó trong `timeline.v1.narrative_units` của cả ngữ cảnh (`from_chapter_id`, `to_chapter_id` để trống); đơn vị có `chapter_id` trống là cảnh chưa có vị trí; không có đơn vị nào thì `input.invalid` (`scene_id`). Cảnh đã Lưu trữ đọc ở sổ `objects` của N1 (như hàm `active` của P-M40), vì `scene_get` trả cả cảnh `archived`. Timeline tắt thì chỉ nhận lượt gắn Chương; gửi `scene_id` trả `module.off` (`detail = "tl.lin"`), khác `start` của P-M40. Cảnh dời Chương giữa hai lần ghi thì 8C-4 cập nhật `chapter_id` qua sự kiện `tl.order_changed`; phiếu này không nghe sự kiện. Lượt không đứng trước điểm bắt đầu của mệnh đề theo thứ tự kể: `input.invalid`.
2. **Loại lượt và trường** theo `[m06.prop] turn_kind` và bảng dưới (thay mọi cách tả rải rác trước 22/12). Thiếu trường bắt buộc hay có trường không nhận đều trả `input.invalid` theo trường.

   | Loại | `from` | `to` | Phản ứng (`[m06.prop] reaction`) | Đáp án | Ngụ ý |
   |---|---|---|---|---|---|
   | `say`, `rebut` | bắt buộc | bắt buộc | bắt buộc cho từng `to` | bắt buộc | tùy chọn |
   | `reveal` | bắt buộc | bắt buộc | bắt buộc cho từng `to` | bắt buộc | không nhận |
   | `propaganda` | bắt buộc | bắt buộc | tùy chọn cho từng `to` | bắt buộc | tùy chọn |
   | `pretend` | bắt buộc | bắt buộc | không nhận | bắt buộc | không nhận |
   | `unmask` | không nhận | bắt buộc | không nhận | bắt buộc | tùy chọn |
   | `evidence` | không nhận | bắt buộc | không nhận | không nhận | tùy chọn |
   | `witness` | không nhận | bắt buộc | không nhận | không nhận | không nhận |

   «Bắt buộc» ở `from`, `to` là ít nhất một người. Lõi không tự điền người có mặt cho «Chứng kiến» (lựa chọn A1, 21/12); gợi ý «Đã đoán sẵn» là việc của giao diện 8C-8. Đáp án là đáp án của mệnh đề ở phiên bản hiện hành, kèm cờ «Không phải X» khi cần. `witness` và `evidence` luôn theo sự thật của mệnh đề nên để trống đáp án, cờ «Không phải» bằng 0; 8C-3 tính sự thật, nhờ vậy đổi sự thật thì hai loại này tính lại.
3. **Ngụ ý (R16)** ở các loại bảng trên cho phép: một mệnh đề khác của cùng ngữ cảnh và một đáp án của nó; không trỏ chính mệnh đề, không trỏ mệnh đề đã Lưu trữ. Lượt giữ phiên bản đáp án ngụ ý lúc ghi, như đáp án chính.
4. **Người trong lượt là hồ sơ hoặc Độc giả.** Hồ sơ đọc qua `wiki.v1.profile_get`, lưu ID hiện hành sau `resolve`; vai theo `[m06.prop] turn_role`; kiểm phạm vi hồ sơ như P-M40 Bất biến 5. Độc giả (A8 §3–4: người nhận của lượt và điều kiện của điểm kết thúc) là một hàng có `is_reader = 1` và hồ sơ trống; mỗi lượt tối đa một hàng Độc giả mỗi vai.
5. **Thứ tự và bật tắt.** Lượt xếp theo thứ tự kể của chỗ gắn (`timeline.v1.narrative_units`), rồi `sort`, rồi `turn_id`. Lượt gắn Chương đứng trước cảnh đầu của Chương đó; lượt ở cảnh chưa có vị trí đứng ở chỗ của Chương đã lưu, như lượt gắn Chương. Phép kiểm «không đứng trước điểm bắt đầu» dùng đúng thứ tự này. Timeline tắt thì xếp theo Chương rồi `sort`. Chuyển lượt gắn Chương sang cảnh khi Chương được chia cảnh là việc của 8C-4. Tắt lượt chỉ đổi cờ và không kiểm lại cảnh, nên lượt ở cảnh đã `cut` vẫn tắt được (dùng `hidden` hiện có), không xóa người hay đáp án; bật lại như cũ. `hidden` chỉ do tác giả đổi; `orphan_code` và việc ẩn lượt mất cảnh thuộc 8C-4, phiếu này không ghi hai thứ đó.
6. **Timeline tắt rồi bật** không ghi gì vào lượt: đọc khi tắt dùng `chapter_id`, bật lại dùng `scene_id` như trước.
7. **Migration `m06_prop/0002`** chỉ thêm, không đổi nghĩa cột cũ; hàng lượt cũ (nếu có) nhận loại mặc định `say`. Người làm đề xuất DDL trong kế hoạch (bảng con người trong lượt khóa theo `turn_id`, người, vai, kèm phản ứng và cột `is_reader` với `CHECK ((is_reader = 1) = (subject_id IS NULL))` và chỉ mục duy nhất `(turn_id, role_code) WHERE is_reader = 1`, vì khóa có cột trống không chặn được hai hàng Độc giả cùng vai; cột loại lượt; cờ `answer_negated`; ba cột ngụ ý cho mệnh đề, đáp án và phiên bản đáp án, cùng có hoặc cùng trống, khóa ngoại ghép gồm cả ngữ cảnh, cột chữ `implication` cũ giữ nguyên không dùng; hai cột tùy chọn `answer_profile_id`, `answer_profile_kind` ở `prop_answers` cho đáp án lấy từ hồ sơ Wiki (A8 §4–5), đổi tên hồ sơ không đổi `answer_text` đã lưu, và `revise_answer` chép hai cột này sang phiên bản mới; mỗi cột khóa ngoại mới có chỉ mục); TL duyệt trước khi viết mã. Không thêm `CHECK IN` cho ba tập mã ở danh mục.
8. **Tính năng và Lưu trữ** như P-M40: ghi kiểm `wiki.prof`, `wiki.prop` (`module.off`); mệnh đề Lưu trữ không nhận lượt mới (`conflict.state`), mệnh đề không tồn tại trả `notfound.object`. Hàm chung `change` của P-M40 gộp hai trường hợp này thành `notfound.object`, nên tệp lượt có phép kiểm riêng.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | ba lượt đúng loại, người, phản ứng, ngụ ý; đọc theo thứ tự kể |
| 2 | Lượt «Nói» không có người `from` | `input.invalid` (`from`) |
| 3 | Lượt «Nói» thiếu phản ứng của Minh | `input.invalid` (`reaction`) |
| 4 | Lượt «Chứng kiến» không chọn người nhận | `input.invalid` (`to`) |
| 5 | Lượt ở cảnh đứng trước cảnh bắt đầu | `input.invalid` |
| 6 | Ngụ ý trỏ chính mệnh đề | `input.invalid` |
| 7 | Đáp án «Không phải Dũng» | lưu đáp án Dũng kèm cờ «Không phải» |
| 8 | Sửa đáp án «Dũng» (phiên bản 2) sau khi có lượt | lượt giữ phiên bản đã nói; đọc thấy phiên bản lượt dùng |
| 9 | Tắt rồi bật lượt 20.3 | người, đáp án, phản ứng giữ nguyên |
| 10 | Timeline tắt rồi bật | Chương khi tắt, đúng cảnh khi bật; không có ghi |
| 11 | Người `to` là hồ sơ đã gộp | lưu ID hồ sơ đích |
| 12 | Kho có hàng `prop_turns` trước migration | hàng còn, loại `say`, không mất cột cũ |
| 13 | Dời cảnh 20.3 sang Chương 21 (bản giả `timeline.v1`), sửa lượt 20.3 gửi Chương 21, rồi tắt Timeline; làm lại nhưng gửi Chương 20 cũ | `chapter_id` là Chương 21, khi tắt hiện ở Chương 21; gửi Chương 20: `input.invalid` (`chapter_id`) |
| 14 | Lượt «Bằng chứng» ở cảnh 22.2 cho Độc giả | một hàng `to` có `is_reader = 1`, hồ sơ trống |
| 15 | Đáp án «Dũng» lấy từ hồ sơ Dũng, rồi đổi tên hồ sơ | đáp án giữ `answer_profile_id`; `answer_text` không đổi |
| 16 | Tắt lượt rồi đọc | `hidden = 1`, `orphan_code` vẫn `none` |
| 17 | Gửi hai hàng Độc giả cùng vai `to` trong một lượt | `input.invalid` |
| 18 | Lượt gắn cảnh 20.3 đã Lưu trữ (`scene_get` vẫn trả cảnh này) | `input.invalid` (`scene_id`), không ghi |
| 19 | Mệnh đề đã Lưu trữ nhận lượt mới; mệnh đề không tồn tại | `conflict.state`; `notfound.object` |
| 20 | `tl.lin` tắt, gửi lượt có `scene_id`; gửi lượt chỉ có Chương | `module.off` (`detail = "tl.lin"`); ghi được |
| 21 | Gửi lại cùng `op_id`: cùng nội dung; khác nội dung | trả cùng ID, một lượt; `conflict.state` |
| 22 | `sort` trống khi tạo ba lượt ở 20.1, 20.3, 22.2 | `sort` 1, 2, 3; tắt Timeline thì 20.1 vẫn trước 20.3 trong Chương 20 |
| 23 | Ngụ ý ở «Chứng kiến»; ngụ ý trỏ mệnh đề đã Lưu trữ | `input.invalid` (`implication`) cả hai |
| 24 | Mệnh đề bắt đầu ở 20.3, lượt ở 20.2 cùng Chương | `input.invalid` |
| 25 | Gửi đáp án cho «Bằng chứng»; gửi `from` cho «Lật vỏ» | `input.invalid` (`answer`); `input.invalid` (`from`) |
| 26 | «Tuyên truyền» cho nhóm Dân làng và Độc giả, chỉ Độc giả có phản ứng | ghi được, Dân làng trống phản ứng |
| 27 | Sửa chữ đáp án gắn hồ sơ | phiên bản 2 còn `answer_profile_id` |
| 28 | Cảnh của lượt thành `cut`, rồi tắt lượt | `hidden = 1`, không lỗi |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` (tệp mới cho lượt, bộ thử) và migration `docs/phat-trien/sqlite/workspace/m06_prop/0002_*.sql`, kèm mục sổ chủ sinh bằng `kiem_tra.py --tao-so`. Được sửa **đúng một câu** ở `docs/phat-trien/sqlite/du_lieu_mau/workspace.sql`: `INSERT INTO prop_answers` (dòng 125) liệt kê tên tám cột hiện có, giữ nguyên giá trị; không sửa thì thêm cột vào `prop_answers` làm `kiem_tra.py` và sáu bộ thử nhúng tệp này hỏng ngay. Bộ thử Workspace ở `foundation/n1_vault/storage/tests.rs` đọc số bảng và số migration từ `so_chu_so_huu.toml` và thư mục migration, nên không sửa tay (sửa 21/12, mô phỏng #493, #501). Đọc hồ sơ, cảnh chỉ qua `crate::contracts`. Không lệnh Tauri.

## Hợp đồng

- Tám loại lượt (A8 «Loại»): `witness` Chứng kiến, `say` Nói, `rebut` Phản bác, `reveal` Lộ dấu hiệu, `pretend` Giả vờ, `evidence` Bằng chứng, `propaganda` Tuyên truyền, `unmask` Lật vỏ. Nhãn chữ do giao diện lấy qua `t()`.
- Phiếu chỉ ghi và đọc dữ liệu lượt; không tính câu trả lời theo người, không gắn nói dối, tin sai, không điểm kết thúc (8C-3). Ràng buộc riêng của `propaganda` (nhóm tin cứng, R13) và `unmask` (vỏ nhiều tầng, R9) thuộc 8C-3; ở đây chỉ kiểm trường theo bảng ở Bất biến 2.
- Phần dữ liệu của D-03 (lượt, đáp án) chốt theo phiếu này; ghi vào Bàn giao để TL cập nhật Tổng hợp quyết định.

**Chốt 21/12** (mô phỏng #501, chủ dự án đồng ý 09:03):

- **Chương và cảnh của lượt:** bên gọi luôn gửi `chapter_id`; khi có cảnh, áp như P-M40 Bất biến 3 (Chương phải khớp Chương của cảnh lấy từ `narrative_units` theo Bất biến 1 khi cảnh có vị trí). Cảnh phải còn hoạt động, không `cut`, không Lưu trữ; sai thì `input.invalid` (`scene_id`).
- **Trường theo loại lượt:** theo bảng ở Bất biến 2 (sửa 22/12).
- **Sửa lượt** nhận đủ các trường như lúc tạo, kể cả `chapter_id`, kiểm lại như lúc tạo và giữ `turn_id`. **Tắt bật** là hàm riêng, chỉ đổi `hidden`. Gửi lại cả hai cho cùng kết quả.
- **Đáp án nói ra:** dùng lại `leans_answer_id`, `leans_version` cho đáp án mà lượt nói ra (khớp dữ liệu mẫu), migration thêm cờ `answer_negated` cho «Không phải X». Ghi nghĩa mới của hai cột này vào Bàn giao để TL cập nhật D-03.
- **Timeline tắt:** chỉ nhận lượt gắn Chương; gửi `scene_id` khi `tl.lin` tắt trả `module.off` kèm `detail = "tl.lin"`. Khi sửa lượt mà đổi Chương lúc Timeline tắt, bên gọi phải để trống `scene_id`; gửi lại y hệt khi đó cho cùng kết quả (MHT-06), còn vẫn gửi cảnh đã bỏ thì trả `module.off` (Quyết định TL 23/12 19:47).
- **`op_id` và thứ tự:** `turn_id` là `op_id` (gửi lại cùng nội dung trả cùng ID, khác nội dung trả `conflict.state`); `sort` trống thì tự gán bằng `sort` lớn nhất của cả mệnh đề cộng 1; một người được giữ cả `from` và `to`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; mệnh đề vài chục lượt.
- Ngoài miền: luật R01–R25, bảng câu trả lời, mệnh đề lồng, lượng từ, đánh giá, vỏ nhiều tầng; lượt mất cảnh (8C-4); mẫu lượt (`prop_turn_templates`, Nâng cao).

## Tiến độ

- [x] DDL đề xuất ở thân PR (tự động II không nộp kế hoạch, [lam-tu-dong.md](../quy-trinh/lam-tu-dong.md) mục 4)
- [x] Ca đỏ theo Bảng ca
- [x] Migration, ghi và đọc lượt
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Hai mươi tám ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa. (bảng 28 ca kèm kết quả đỏ trước khi sửa ở thân PR #605)
- [x] Các lệnh kiểm ở mục Lệnh của `AGENTS.md` đạt và CI xanh. (PR #605; duyệt vòng 3 chỉ còn Chặn vì CI Windows, CI xanh đủ 8 job ở `cdb1d85` sau khi lấy `main`; chủ dự án cho gộp 24/12 21:21, gộp `d9915b0`)

## Không làm

Luật và điểm kết thúc (8C-3); lượt mất cảnh, `orphan_code`, cập nhật `chapter_id` khi cảnh dời Chương (8C-4); gộp hồ sơ (8C-5); codec, lệnh Tauri, giao diện.

## Bàn giao

- **Đã đọc** 8/8 mục phiếu, 12/12 mục bước đầu, 1/1 Rust, mô phỏng #579. Đọc thêm `m06_prop/{mod,read,validation}.rs` (phiếu sửa chính mã này), `m04_tl/reader.rs` phần `narrative` (để bản giả giống M4), bộ chạy migration N1.
- **Đã xong** Tạo, sửa, tắt bật và đọc lượt; đáp án lấy từ hồ sơ; migration `m06_prop/0002`. Hàm công khai: `create_turn`, `update_turn`, `set_turn_hidden`, `list_turns`, `add_profile_answer`.
- **DDL** SQLite không thêm được khóa ngoại ghép bằng `ADD COLUMN`, nên `0002` dựng lại `prop_answers`, `prop_turns`, `prop_endpoints`, giữ nguyên cột và hàng cũ. `prop_turn_people` khóa bằng hai chỉ mục duy nhất, vì bảng STRICT không cho cột trống trong khóa chính.
- **Cho D-03** `leans_answer_id`, `leans_version` nay là đáp án mà lượt nói ra; `answer_negated` là «Không phải X»; ba cột `implied_*` là ngụ ý; `implication` cũ bỏ không dùng.
- **Kiểm** M6 đạt 61/61; bảng ca và bộ kiểm đầy đủ ở thân PR, ca đỏ của từng lượt sửa ở bình luận PR #605.
- **Sửa vòng 1** (23/12):
  - Mỗi mệnh đề có một lượt ở mỗi cảnh, và một lượt gắn cả Chương ở mỗi Chương (MD-02); lượt đang tắt vẫn giữ chỗ.
  - Sửa lượt mà bỏ `sort` thì giữ số cũ; «lớn nhất cộng 1» chỉ dùng khi tạo.
- **Sửa vòng 2** (23/12, kèm Quyết định TL 19:47):
  - `get_proposition`, `list_propositions` đọc được mệnh đề chỉ lưu cảnh bắt đầu, dùng chung `start_of` với lượt. `Proposition.chapter` nay là `Option<ChapterId>`.
  - Gửi lại bỏ `sort` so với số suy từ `sort` hiện tại của các lượt tạo trước. Lượt trước đã đổi `sort` thì trả `conflict.state`, không ghi gì (ngoài MHT-06).
- **CI Windows** hai vòng chỉ đỏ `b17_*`, thuộc quy tắc tạm ở duyet-pr.md §1.
- **Còn mở** Chưa thử chung với `TimelineReadProvider` thật, vì mô-đun không import nhau. `list_turns` nhận `&Transaction`, mà `Vault::read` chỉ đưa `&Connection`: phiếu lệnh Tauri cần N1 mở đường đọc có giao dịch.
- **Tiêu hao** 4 phiên; không có số đo hạn mức.

**Câu hỏi cho TL:**

1. Quyết định 19:47 mục 2 nói `start_of` suy Chương từ cảnh, nhưng hàm này chỉ đọc hai cột đã lưu. Mệnh đề chỉ có cảnh bắt đầu trả `chapter` trống, và lọc theo Chương không thấy nó. Muốn hiện Chương của cảnh thì hai hàm phải nhận cổng Timeline. Có cần không?
