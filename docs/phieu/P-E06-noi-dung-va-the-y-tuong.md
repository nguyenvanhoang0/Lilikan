# P-E06 · Ý tưởng: nơi dùng, đổi tên và bỏ thẻ trên kho thật

- **Tạo lúc** 2026-12-25 17:50 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng; phiếu nối Ghi ý nhanh, Duyệt nhanh (dự kiến).
- **Bản sửa của** Không có. Phần mà [P-B46](P-B46-noi-trang-y-tuong.md) để lại vì chưa có tên lệnh; bảy tên lệnh đã có ở #871, lõi có từ [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md), [P-M61](P-M61-khoi-phuc-noi-dung-da-go.md); chủ dự án đồng ý 25/12 17:46.

- **Làn** B · **Bước** Đợt 3 (7A) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B46](P-B46-noi-trang-y-tuong.md); **Mở khóa** phiếu nối Ghi ý nhanh, Duyệt nhanh (dự kiến)

## Mục lục đọc

**11 mục · khoảng 3.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E06`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 12–260 | 12–260 | 1.057 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/tags.rs` | dòng 55–112 | 55–112 | 202 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 225–275 | 225–275 | 163 |
| 4 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 28–45 | 28–45 | 79 |
| 5 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 95–125 | 95–125 | 150 |
| 6 | `app/src/lib/features/ideas/IdeaDetail.svelte` | dòng 1–150 | 1–150 | 496 |
| 7 | `app/src/lib/features/ideas/AttachDialog.svelte` | dòng 1–75 | 1–75 | 194 |
| 8 | `app/src/lib/features/ideas/TagManager.svelte` | dòng 1–95 | 1–95 | 319 |
| 9 | `app/src/lib/features/ideas/actions.ts` | dòng 1–27 | 1–27 | 186 |
| 10 | `src-tauri/src/idea.rs` | dòng 1–92 | 1–92 | 218 |
| 11 | `docs/phieu/P-B46-noi-trang-y-tuong.md` | dòng 33–55 | 33–55 | 549 |


## Mục tiêu

Ý «Hạnh giấu lá thư trong mái chèo»: tác giả bấm «Gắn nơi dùng», chọn Chương 12, ý ghi «Tham khảo». Viết xong thì đổi thành «Đã dùng». Bấm vào nơi dùng thì mở Chương 12. Gỡ rồi Hoàn tác. Mở «Quản lý thẻ…», đổi «Lá thư» thành «Thư Hạnh»: mọi ý mang thẻ đổi theo; bỏ thẻ thì được báo số ý đang gắn trước khi làm.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/commands.rs` (tách tệp khi cần) và bộ thử: hàm lệnh, tên nơi dùng; `src-tauri/src/idea.rs`, `main.rs` và bộ thử adapter; `app/src/lib/features/ideas/`, `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; kiểu TS sinh lại. Không migration, không thêm tên lệnh.

## Hợp đồng

- **Bảy lệnh:** `idea_use_list`, `idea_use_attach`, `idea_use_set`, `idea_use_detach`, `idea_use_restore`, `idea_tag_rename`, `idea_tag_remove`, gọi thẳng ca dùng lõi cùng nghĩa.
- **`idea_use_list`** trả mỗi lượt **đang gắn**: `use_id`, `target_id`, `target_kind`, `use_code`, `target_state`, `target_title` (trống được), `chapter_no`, `story_id`, `story_title`, `created_utc_ms`; xếp theo lúc gắn. Lượt đã gỡ không trả. Tên Chương, bản thảo, Truyện đọc ở N2; tên cảnh đọc qua `timeline.v1` (`scene_get`), adapter truyền bên cung cấp như lệnh Wiki. Không đọc được tên cảnh (Timeline tắt, cảnh đã xóa) thì trống, lượt vẫn có. Số câu SQL không tăng theo số lượt, trừ một lần đọc cho mỗi cảnh.
- **`idea_use_attach`** trả `use_id` và `created` (`false` khi đích đang gắn sẵn); màn khi đó đưa focus tới dòng có sẵn, không báo đã gắn.
- **Chọn đích:** hộp hai bước trong một hộp: chọn Truyện (ý thuộc Truyện thì cố định Truyện đó; ý của Thư viện thì chọn), rồi chọn trong danh sách có ô tìm không dấu: Chương (`lib_chapter_list`), bản thảo (`lib_draft_list`), cảnh dự kiến và cảnh (`tl_view_get`, chỉ khi có Timeline). Đích đang gắn hiện mờ kèm «Đã gắn». Danh sách dài không làm nút chính ra ngoài hộp.
- **Trạng thái dùng:** Tham khảo, Dự định dùng, Đã dùng; đổi là ghi ngay.
- **Gỡ** có Hoàn tác bằng `idea_use_restore`; `conflict.state` thì báo «Nơi này đã được gắn lại» và đọc lại danh sách.
- **Mở nơi dùng:** Chương và bản thảo mở Soạn thảo; đích ở Lưu trữ thì hiện «Đang ở Lưu trữ», đích mất thì «Nơi dùng không còn», cả hai không có nút mở nhưng gỡ được. Cảnh chưa có chỗ mở nên không có nút (ghi Chỗ lệch).
- **Thẻ:** «Quản lý thẻ…» liệt kê theo phạm vi. Đổi tên trùng thẻ khác trong cùng phạm vi: báo tại ô, giữ hộp. Bỏ thẻ hỏi xác nhận kèm số ý đang gắn, **không có Hoàn tác** vì lõi xóa hẳn thẻ và liên kết; hộp nói rõ. Số ý lấy từ `total` của `idea_list` lọc theo phạm vi và thẻ, cộng ý ở Lưu trữ.
- **Sau mỗi lượt ghi** đọc lại ý đang mở, và số ở danh sách đổi theo. Chữ đang gõ dở trong nội dung không mất.
- Ý tưởng tắt: `module.off`, nút ghi mờ; nơi dùng vẫn đọc. Ý ở Lưu trữ: chỉ xem.
- Gợi ý tên Wiki trong nội dung vẫn không hiện.

## Miền hỗ trợ

- Trong miền: 200 nơi dùng mỗi ý, Truyện 3.000 Chương, 500 thẻ; cửa sổ từ 840 px; Telex, VNI; MHT-05, MHT-06.
- Ngoài miền: gắn nhiều đích một lượt; gộp hai thẻ; ngữ cảnh nhánh.

## Tiến độ

- [ ] Hàm lệnh, tên nơi dùng, adapter và bộ thử
- [ ] Ca đỏ của giao diện trên cầu mẫu
- [ ] Nơi dùng, quản lý thẻ
- [ ] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu qua IPC và trên màn; mở lại kho, tải lại trang giữa các bước.
- [ ] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter.
- [ ] Ý của Thư viện gắn vào hai Truyện; đích ở Lưu trữ, đích đã xóa vĩnh viễn, cảnh khi Timeline tắt.
- [ ] Gắn lại đích đang gắn; gỡ, gắn lại, rồi Hoàn tác lượt gỡ cũ.
- [ ] Hết hạn chờ khi gắn rồi gửi lại: một nơi dùng.
- [ ] Đổi tên thẻ trùng sau khi chuẩn hóa; bỏ thẻ đang gắn ở ý Lưu trữ: số trong hộp tính cả ý đó.
- [ ] Đang gõ nội dung thì gắn nơi dùng: chữ không mất, lượt tự lưu sau đó không `conflict.stale`.
- [ ] Ý tưởng tắt; kho chỉ đọc. Không có nút nào bấm mà không làm gì.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** gắn một ý vào Chương rồi mở từ nơi dùng trên Windows.

## Không làm

Ghi ý nhanh, ý cạnh bản văn, Duyệt nhanh; chia sẻ và chép ý sang Truyện khác.

## Bàn giao
