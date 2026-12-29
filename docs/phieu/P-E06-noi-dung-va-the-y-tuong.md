# P-E06 · Ý tưởng: nơi dùng, đổi tên và bỏ thẻ trên kho thật

- **Tạo lúc** 2026-12-25 17:50 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng; phiếu nối Ghi ý nhanh, Duyệt nhanh (dự kiến).
- **Bản sửa của** Không có. Phần mà [P-B46](P-B46-noi-trang-y-tuong.md) để lại vì chưa có tên lệnh; bảy tên lệnh đã có ở #871, lõi có từ [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md), [P-M61](P-M61-khoi-phuc-noi-dung-da-go.md); chủ dự án đồng ý 25/12 17:46. Sửa 25/12 (TL) theo mô phỏng #892, chủ dự án đồng ý 21:22: cách gọi Timeline trong lệnh đọc, cảnh nào chọn được, thẻ Thư viện khi một Truyện tắt Ý tưởng. Sửa 28/12 (TL) theo báo cáo 28/12 12:30, chủ dự án đồng ý 28/12 14:00: thêm Doc để mở Soạn thảo, nghĩa của `created` khi gửi lại. Sửa 28/12 (TL) theo mô phỏng #1006, chủ dự án đồng ý 28/12 21:11: mở `read_transaction` trong lõi, chọn Doc chính xác định, đọc hết trang bản thảo, `module.off` khi bỏ thẻ, đích ở Lưu trữ không mở được.

- **Làn** B · **Bước** Đợt 3 (7A) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1006 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B46](P-B46-noi-trang-y-tuong.md) đã gộp #936); **Mở khóa** phiếu nối Ghi ý nhanh, Duyệt nhanh (dự kiến)

## Mục lục đọc

**24 mục · khoảng 7.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E06`; không mở cả tệp. Đọc đủ 24/24 mục trước khi sửa, ghi "Đã đọc 24/24" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 12–312 | 12–312 | 1.221 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/tags.rs` | dòng 55–112 | 55–112 | 202 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 225–275 | 225–275 | 170 |
| 4 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 28–45 | 28–45 | 79 |
| 5 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 95–125 | 95–125 | 150 |
| 6 | `app/src/lib/features/ideas/IdeaDetail.svelte` | dòng 1–150 | 1–150 | 496 |
| 7 | `app/src/lib/features/ideas/AttachDialog.svelte` | dòng 1–75 | 1–75 | 194 |
| 8 | `app/src/lib/features/ideas/TagManager.svelte` | dòng 1–95 | 1–95 | 319 |
| 9 | `app/src/lib/features/ideas/actions.ts` | dòng 1–27 | 1–27 | 186 |
| 10 | `src-tauri/src/idea.rs` | dòng 1–92 | 1–92 | 222 |
| 11 | `docs/phieu/P-B46-noi-trang-y-tuong.md` | dòng 33–55 | 33–55 | 702 |
| 12 | `crates/lilikan-core/src/modules/m01_idea/tags.rs` | dòng 213–235 | 213–235 | 81 |
| 13 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 43–129 | 43–129 | 290 |
| 14 | `app/src/lib/types/gen/TlViewGetRes.ts` | dòng 1–36 | 1–36 | 131 |
| 15 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 1–330 | 1–330 | 1.248 |
| 16 | `app/src/lib/features/ideas/idea-editor.svelte.ts` | dòng 1–112 | 1–112 | 404 |
| 17 | `app/src/lib/features/ideas/leave.ts` | dòng 1–62 | 1–62 | 233 |
| 18 | `app/src/lib/features/ideas/IdeaDetail.svelte` | dòng 250–320 | 250–320 | 149 |
| 19 | `app/src/lib/features/ideas/TagNameDialog.svelte` | dòng 1–67 | 1–67 | 209 |
| 20 | `app/src/lib/features/ideas/ideas.ts` | dòng 1–30 | 1–30 | 145 |
| 21 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 396–416 | 396–416 | 69 |
| 22 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 498–507 | 498–507 | 69 |
| 23 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 69–105 | 69–105 | 171 |
| 24 | `app/src/lib/types/gen/TlPlannedScene.ts` | dòng 1–26 | 1–26 | 78 |


## Mục tiêu

Ý «Hạnh giấu lá thư trong mái chèo»: tác giả bấm «Gắn nơi dùng», chọn Chương 12, ý ghi «Tham khảo». Viết xong thì đổi thành «Đã dùng». Bấm vào nơi dùng thì mở Chương 12. Gỡ rồi Hoàn tác. Mở «Quản lý thẻ…», đổi «Lá thư» thành «Thư Hạnh»: mọi ý mang thẻ đổi theo; bỏ thẻ thì được báo số ý đang gắn trước khi làm.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/commands.rs` (tách tệp khi cần), `uses.rs` (trả thêm `created`, ngữ cảnh, lúc gắn) và bộ thử (ngoài làn B, phiếu cho phép): hàm lệnh, tên nơi dùng; `foundation/n1_vault/storage/mod.rs`: **chỉ** đổi `Vault::read_transaction` từ `pub(super)` sang `pub(crate)` (làn A, phiếu cho phép); `src-tauri/src/idea.rs`, `main.rs` và bộ thử adapter; `app/src/lib/features/ideas/`, `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; kiểu TS sinh lại. Không migration, không thêm tên lệnh.

## Hợp đồng

- **Bảy lệnh:** `idea_use_list`, `idea_use_attach`, `idea_use_set`, `idea_use_detach`, `idea_use_restore`, `idea_tag_rename`, `idea_tag_remove`, gọi thẳng ca dùng lõi cùng nghĩa.
- **`idea_use_list`** trả mỗi lượt **đang gắn**: `use_id`, `target_id`, `target_kind`, `use_code`, `target_state`, `target_title` (trống được), `chapter_no`, `story_id`, `story_title`, `context_id`, `open_doc_id`, `created_utc_ms`; xếp theo lúc gắn. `context_id` là ngữ cảnh đã lưu ở lượt dùng. `open_doc_id` là Doc chính của Chương, hoặc chính Doc của bản thảo; trống với cảnh, đích ở Lưu trữ và đích đã mất. Hai trường đọc trong cùng giao dịch. Bảng không chặn hai Doc `main`, nên chọn như `n2_library/chapter.rs`: `role_code = 'main'`, `ORDER BY position, doc_id LIMIT 1`; không có thì trống và màn không hiện nút mở. `target_kind` trả mã của kho (`chapter`, `doc`, `tl_scene`); màn ánh xạ sang `chapter`, `draft`, `scene` ở một chỗ. `story_id`, `story_title` trống khi đích thuộc Thư viện. Lượt đã gỡ không trả. Tên Chương, bản thảo, Truyện đọc ở N2; tên cảnh đọc qua `timeline.v1` (`scene_get`), adapter truyền bên cung cấp. Bên cung cấp chỉ chạy trong giao dịch, nên lệnh đọc chạy cả lượt trong `Vault::read_transaction`; **không** dùng `vault.write`. Không đọc được tên cảnh (Timeline tắt, cảnh đã xóa) thì trống, lượt vẫn có. Số câu SQL không tăng theo số lượt, trừ một lượt `scene_get` theo lô (tới 500 ID) cho mỗi ngữ cảnh.
- **`idea_use_attach`** trả `use_id` và `created` (`true` khi `use_id` bằng `op_id` của lượt gửi, kể cả gửi lại; `false` khi đích đã gắn từ trước); màn khi đó đưa focus tới dòng có sẵn, không báo đã gắn.
- **Chọn đích:** hộp hai bước trong một hộp: chọn Truyện (ý thuộc Truyện thì cố định Truyện đó; ý của Thư viện thì chọn; hộp chỉ liệt kê Truyện, chưa gắn vào bản thảo của Thư viện), rồi chọn trong danh sách có ô tìm không dấu: Chương (`lib_chapter_list`), bản thảo (`lib_draft_list`, gọi cho từng Quyển và phần ngoài Quyển, mỗi nơi đọc tới **hết trang**: mặc định chỉ trả 24 dòng), cảnh **dự kiến** và cảnh chưa phân bổ (`tl_timeline_list` rồi `tl_view_get`, chỉ khi có Timeline). Lệnh này không trả cảnh đã gắn bản văn: chưa chọn được, ghi Chỗ lệch. Đích đang gắn hiện mờ kèm «Đã gắn». Danh sách dài không làm nút chính ra ngoài hộp.
- **Trạng thái dùng:** Tham khảo, Dự định dùng, Đã dùng; đổi là ghi ngay.
- **Gỡ** có Hoàn tác bằng `idea_use_restore`; `conflict.state` thì đọc lại ý và danh sách: ý đã ở Lưu trữ thì hiện trạng thái đó, không thì báo «Nơi này đã được gắn lại».
- **Mở nơi dùng:** Chương và bản thảo mở Soạn thảo bằng `context_id`, `open_doc_id`, không đọc thêm `lib_chapter_list`; đích ở Lưu trữ thì hiện «Đang ở Lưu trữ», đích mất thì «Nơi dùng không còn», cả hai không có nút mở nhưng gỡ được. `IdeaDetail.svelte` hiện chỉ chặn đích mất: chặn cả đích ở Lưu trữ, ở dòng và ở menu. Cảnh chưa có chỗ mở nên không có nút (ghi Chỗ lệch).
- **Thẻ:** «Quản lý thẻ…» liệt kê theo phạm vi. Đổi tên trùng thẻ khác trong cùng phạm vi (so bằng `normalized_name`, giữ dấu): báo tại ô, giữ hộp. Thẻ của Thư viện đang gắn ở ý của một Truyện tắt Ý tưởng thì lõi trả `module.off`, khi **đổi tên lẫn bỏ thẻ**: giữ hộp, hiện `loi.module.off`, không báo đã xong. `TagNameDialog` đang nhận kết quả đúng sai tức thì: đổi sang chờ kết quả, phân biệt trùng tên, tính năng tắt và lỗi khác. Bỏ thẻ hỏi xác nhận kèm số ý đang gắn, **không có Hoàn tác** vì lõi xóa hẳn thẻ và liên kết; hộp nói rõ. Số ý lấy từ `total` của `idea_list` lọc theo phạm vi và thẻ, cộng ý ở Lưu trữ.
- **Sau mỗi lượt ghi** đọc lại ý đang mở, và số ở danh sách đổi theo. Chữ đang gõ dở trong nội dung không mất.
- Ý tưởng tắt (đọc bằng `cfg_scope_get` của [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md)): nút ghi mờ; nơi dùng vẫn đọc. Ý ở Lưu trữ: chỉ xem.
- Gợi ý tên Wiki trong nội dung vẫn không hiện.

## Miền hỗ trợ

- Trong miền: 200 nơi dùng mỗi ý, Truyện 3.000 Chương, 500 thẻ; cửa sổ từ 840 px; Telex, VNI; MHT-05, MHT-06.
- Ngoài miền: gắn nhiều đích một lượt; gộp hai thẻ; ngữ cảnh nhánh.

## Tiến độ

- [x] Hàm lệnh, tên nơi dùng, adapter và bộ thử
- [x] Ca đỏ của giao diện trên cầu mẫu
- [x] Nơi dùng, quản lý thẻ
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu qua IPC và trên màn; mở lại kho, tải lại trang giữa các bước.
- [x] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter.
- [x] Ý của Thư viện gắn vào hai Truyện; đích ở Lưu trữ, đích đã xóa vĩnh viễn, cảnh khi Timeline tắt.
- [x] Gắn lại đích đang gắn; gỡ, gắn lại, rồi Hoàn tác lượt gỡ cũ.
- [x] Truyện có 30 bản thảo ngoài Quyển và 30 trong Quyển 1: hộp chọn đủ 60.
- [x] Bỏ thẻ Thư viện đang gắn ở ý của Truyện tắt Ý tưởng: hộp ở lại, báo tính năng đang tắt, thẻ còn.
- [x] Hết hạn chờ khi gắn rồi gửi lại: một nơi dùng, màn báo đã gắn chứ không báo «đã gắn sẵn».
- [ ] Truyện 3.000 Chương: bấm nơi dùng là Chương 12 mở đúng Chương 12, không gọi danh sách Chương.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1042 đã duyệt Đạt).
  Ca trên màn dùng Truyện mẫu hai Chương: tuyến mở đúng Doc, không gọi `lib_chapter_list`. Chưa chạy trên Truyện 3.000 Chương.
- [x] Đổi tên thẻ trùng sau khi chuẩn hóa (khoảng trắng, hoa thường; «la» và «lá» là hai thẻ); bỏ thẻ đang gắn ở ý Lưu trữ: số trong hộp tính cả ý đó.
- [x] Đang gõ nội dung thì gắn nơi dùng: chữ không mất, lượt tự lưu sau đó không `conflict.stale`.
- [x] Ý tưởng tắt; kho chỉ đọc. Không có nút nào bấm mà không làm gì.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1042 đã duyệt Đạt.
- [ ] **Người kiểm:** gắn một ý vào Chương rồi mở từ nơi dùng trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Ghi ý nhanh, ý cạnh bản văn, Duyệt nhanh; chia sẻ và chép ý sang Truyện khác.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 24/24 mục phiếu, báo cáo #1006 (phiên đầu); phiên hai đọc 5/5 mục bước tiếp tục, 1/1 mục TypeScript, mọi tệp ở `features/ideas/`, bộ thử của trang và phần cầu mẫu liên quan. Mở thêm `m01_idea/ideas.rs` (cách đếm `total`), `app/router.ts` (vòng import).
- **Đã xong** Bảy lệnh ở lõi, adapter và trên màn. `UseList` dùng chung cho trang mẫu và kho thật; `VaultUses`, `VaultTagManager` nối lệnh; `PendingOp` giữ `op_id` khi chưa rõ kết quả. Sau mỗi lượt ghi đọc lại ý, nơi dùng, danh sách; chữ đang gõ và mốc tự lưu được giữ.
- **Kiểm** 14 ca ở `app/tests/ideas-uses.spec.js` đều đỏ trên mã cũ vì chưa có nút hay lệnh, nay xanh. Ca gửi lại bắt được lỗi thật: mất phản hồi sau khi đã ghi thì nút Thử lại bị mờ. Ca adapter mới cho tag Thư viện ở ý của Truyện tắt Ý tưởng xanh ngay từ đầu (hồi quy, lõi đã đúng). Kết quả bộ kiểm đầy đủ ở PR #1042. Ảnh ở `app/tests/screenshots/P-E06/`.
- **Điểm nối** Màn trong `features/` không import `app/router`: router chờ sổ đăng ký, sổ đăng ký nạp chính màn đó, trang trắng mà không báo lỗi. Đặt `location.hash`.
- **Còn mở** Ô Người kiểm trên Windows; [nợ hình](../phat-trien/no-hinh/P-E06.md).
- **Tiêu hao** Hai phiên. Không có số đo hạn mức; ngữ cảnh mỗi phiên ước lượng quá mốc 150k.
- **Câu hỏi cho TL** Số ý khi bỏ tag của Thư viện: phiếu ghi lọc theo phạm vi, nhưng như vậy sót ý của các Truyện cũng mất tag. Đã đếm ở mọi nơi (không gửi `scope_id`); ý của Truyện đang ở Lưu trữ vẫn chưa được đếm. Giữ cách này không?

### Chỗ lệch bản sao

- Chưa chọn được cảnh đã gắn bản văn, vì `tl_view_get` không trả; nơi dùng là cảnh chưa có nút mở.
- Hộp gắn có thêm ô chọn Truyện và ô tìm, danh sách vẽ từng 200 đích kèm «Hiện thêm».
- Hộp «Quản lý tag» trên kho thật liệt kê một phạm vi mỗi lần. Chữ giữ «tag» như trang đã có, phiếu viết «thẻ».
- «Sao chép để dùng riêng…» của A26 chưa có, ngoài phạm vi phiếu.

**Đóng phiếu (TL, 29/12):** PR #1042 đã gộp vào `main` qua PR ghép #1143. Giữ cách đếm mọi ý mang thẻ (chủ dự án chốt 29/12 09:48). Cảnh đã gắn chưa có nút mở: [P-E59](P-E59-don-loi-y-tuong-va-timeline-that.md) thêm lối «Mở Timeline».
