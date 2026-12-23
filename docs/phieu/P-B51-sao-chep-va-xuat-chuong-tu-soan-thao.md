# P-B51 · Sao chép toàn Chương và xuất Markdown từ Soạn thảo

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** menu ⋯ của Chương trong Soạn thảo, cầu `app/src/lib/bridge/`; dùng lõi xuất của [P-A19](P-A19-xuat-chuong-markdown.md) qua lệnh `vault_export` của [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md).
- **Bản sửa của** Không có. Tách từ dự kiến P-B25 (18/12), phần ED-07. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`. Sửa 20/12 theo mô phỏng [#448](https://github.com/nguyenvanhoang0/Lilikan/pull/448), chủ dự án đồng ý 10:55 (mục Chốt 20/12). Sửa 20/12 theo báo cáo định kì 09:30–16:30 (#409), chủ dự án đồng ý 19:26. Sửa 21/12 theo mô phỏng #507 (nhóm 2): thêm `writing-session.ts` vào Phạm vi sửa. Sửa 21/12 theo mô phỏng #507 (nhóm 4): mục Chốt 21/12 ở Hợp đồng.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) đã gộp 21/12 #279; [P-A39](P-A39-xuat-markdown-hoi-truoc-khi-thay-tep.md), [P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md) đã gộp, thẻ việc nền dùng chung); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B51`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | 2. Danh mục yêu cầu Writing Studio › dòng ED-07 | 32–32 | 90 |
| 2 | `docs/phieu/P-A19-xuat-chuong-markdown.md` | Cách biểu diễn (đã chốt 12/12, TL; chủ dự án có thể đổi trước khi giao) | 25–42 | 378 |
| 3 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 204–230 | 204–230 | 143 |
| 4 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | Thẻ việc nền | 231–254 | 164 |

## Mục tiêu

Từ Chương đang mở, tác giả sao chép cả Chương ra clipboard (Markdown theo cách biểu diễn của P-A19, hoặc văn bản thuần) trong 2 thao tác, và xuất Chương ra tệp `.md` UTF-8 trong 3 thao tác; mở tệp xuất bằng trình soạn thảo khác thấy đúng chữ, dấu phân cảnh và chữ nghiêng.

## Phạm vi sửa

`app/src/app/` (menu ⋯ của Soạn thảo), `app/src/lib/bridge/`, `app/src/lib/workspace/writing-session.ts` (chỉ thêm `flush()` lưu mà không đóng phiên và getter `revisionId`; sửa 21/12, mô phỏng #507), `app/src/lib/i18n/vi.json`, `app/src/lib/ui/basic/BackgroundJob.svelte` (1 dòng `overflow-wrap: anywhere` ở `p` để tên tệp dài không tràn thẻ ở `390×720`), `src-tauri/src/` (đăng ký lệnh `vault_chapter_markdown_get`). Ngoại lệ lõi có tên (TL 18/12, mở rộng TL 22/12): trong `crates/lilikan-core/src/foundation/n1_vault/export/` chỉ được (a) thêm một hàm đọc công khai theo Doc ở một revision, trả chuỗi Markdown, tiêu đề, Chương và cờ `include_archived` mà Doc là Doc chính, gọi lại `markdown::to_markdown` của P-A19; (b) với việc xuất một Chương chạy tới `Done`, ghi `receipt` là `{ "file_name": "<tên tệp>.md" }` lấy nguyên từ `Item::file_name` (phạm vi Quyển/Truyện, hủy, lỗi giữ `null`). Không đổi cách đặt tên, kiểm trùng, ghi tệp, tiến độ và vòng đời việc; bộ thử P-A19, P-A39 phải đạt trước và sau.

## Điểm nối

- [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) (#279) → `vault_export` ở `src-tauri/src/import_export.rs` (`VaultExportReq` có `replace_existing`, mặc định `false`; gửi lại sau xác nhận dùng `job_id` mới), tiến độ và hủy qua `vault_job_status`, `vault_job_cancel` (`src-tauri/src/jobs.rs`); đăng ký thêm `vault_chapter_markdown_get` ở `register_commands` (`src-tauri/src/main.rs`). Bộ thử adapter làm khuôn: `src-tauri/src/tests/package_jobs.rs`.
- [P-A39](P-A39-xuat-markdown-hoi-truoc-khi-thay-tep.md), P-A19 → bộ chuyển `markdown::to_markdown` và truy vấn chọn Doc chính ở `crates/lilikan-core/src/foundation/n1_vault/export/` (`snapshot.rs`).
- [P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md) → thẻ việc nền và cầu ở `app/src/lib/features/settings/`, `app/src/lib/bridge/backup-commands.ts`.

## Hợp đồng

- Xuất gọi `vault_export` với phạm vi một Chương; tiến độ và lỗi dùng thẻ việc nền của P-B26.
- Sao chép Markdown (sửa 18/12, TL): chuỗi do lõi dựng bằng cùng bộ chuyển của P-A19, lấy qua lệnh query `vault_chapter_markdown_get` (đã thêm vào `lenh_nen_v0.toml`); giao diện chỉ chép vào clipboard, không có bộ chuyển Markdown thứ hai bằng TS. Lý do: hai bộ phải khớp từng byte (thoát ký tự, `<br>`, `&#9;`, nhấn sát biên) và sẽ lệch dần khi editor thêm nút.
- Sao chép văn bản thuần dựng ở giao diện từ nội dung đã lưu. Có thay đổi chưa lưu thì chờ lượt lưu xong rồi mới sao chép (cả hai cách).

**Chốt 20/12** (mô phỏng [#448](https://github.com/nguyenvanhoang0/Lilikan/pull/448), chủ dự án đồng ý 10:55):

- `replace_existing` trong Req của `vault_export` là việc của P-B24 (Quyết định TL trên #279). Gửi lại sau khi hỏi «Thay tệp cũ?» dùng `job_id` mới (#402), không cần trường tham chiếu.
- `vault_chapter_markdown_get`: Req `{ context_id, doc_id, revision_id }`; Res `{ markdown, revision_id, title, story_id?, chapter_id? }` (đã ghi `lenh_nen_v0.toml`). Nút Xuất lấy `story_id`, `chapter_id` từ Res này. **Sửa 20/12 19:26:** `story_id`, `chapter_id` chỉ có khi Doc là Doc chính (`role_code = 'main'`) của Chương, vì `vault_export` luôn xuất Doc chính (`export/snapshot.rs`); Doc khác của Chương (bản dịch, ghi chú) hoặc không gắn Chương thì không có hai trường này và giao diện ẩn Xuất, vẫn Sao chép được (ghi vào `lenh_nen_v0.toml`).
- Có thay đổi chưa lưu: chờ lượt lưu xong rồi mới sao chép (lấy revision mới nhất). Xuất ghi rõ là «Bản chính hiện tại của Chương» (B4).
- Clipboard qua `navigator.clipboard.writeText`, xử lý lỗi từ chối; ô Người kiểm thử trên WebView2 Windows. Không thêm plugin.
- Chỉ gắn menu `⋯` của Soạn thảo; Bảng lệnh dùng chung (T16) tách phiếu sau.

**Chốt 21/12** (mô phỏng #507, chủ dự án đồng ý 09:03):

- **Doc chính:** dùng đúng truy vấn chọn Doc chính của `export/snapshot.rs` (`ORDER BY position, doc_id LIMIT 1`); chỉ Doc được chọn như vậy mới trả `story_id`, `chapter_id`.
- **Tiêu đề:** Doc chính dùng `chapters.title` (trùng byte với `vault_export`); Doc khác dùng `docs.title`. Doc hoặc Chương đã Lưu trữ đang mở chỉ đọc vẫn sao chép được; nút Xuất gửi `include_archived` theo trạng thái Chương.
- **Revision:** kiểm revision thuộc đúng (`context_id`, `doc_id`), sai trả `notfound.object` (`find_revision` không tự lọc).
- **Thiết kế:** đọc thêm `docs/thiet-ke/bang/B4-Cai-dat.dc.html` (hộp xuất, thẻ việc nền), `A21-Cau-truc-Truyen.dc.html` (§3 bản thảo, chọn đích; thay bảng T10 đã gộp 22/12), `A0-Trang-tong.dc.html` (menu ⋯); `StudioPage.svelte` chưa có menu ⋯ thì đặt nút trên `header.bar`.

**Chốt 22/12** (quyết định TL 10:00 trên PR #548, chủ dự án đồng ý 09:18):

- **Tên tệp trên thẻ việc nền (B1):** việc xuất một Chương chạy tới `Done` ghi `receipt` là `{ "file_name": "<tên tệp>.md" }` lấy nguyên từ `Item::file_name` (đã làm sạch và rút gọn, không kèm đường dẫn). Giao diện hiện nguyên văn kèm thư mục đích; việc cũ có `receipt: null` giữ hiển thị thư mục. Phạm vi Quyển/Truyện, hủy hoặc lỗi giữ `receipt: null`. Không migration.
- **Lưu trữ:** `vault_chapter_markdown_get` trả thêm trường tùy chọn `include_archived` (chỉ có cùng `story_id`, `chapter_id` khi Doc là Doc chính), phản ánh việc Chương, Quyển chứa hoặc Doc chính đang Lưu trữ. Thay thế lượt gọi phụ `lib_chapter_list`; `vault_export` vẫn kiểm cuối cùng nếu vòng đời đổi giữa hai lệnh.
- **Mở thư mục & hộp chọn thư mục:** chưa thêm nút «Mở thư mục» (chờ phiếu màn xuất đầy đủ); giữ mở thẳng hộp chọn thư mục từ menu `⋯` với nhãn «Bản chính hiện tại của Chương».

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-06).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Sao chép Markdown và văn bản thuần
- [x] Xuất qua `vault_export`
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Chương mẫu của P-A19 (tiêu đề, dấu phân cảnh, ngắt dòng cứng, chữ NFD): chuỗi `vault_chapter_markdown_get` trả và chuỗi trong clipboard trùng byte với tệp lõi P-A19 xuất cho cùng revision (trùng byte kiểm ở lõi & IPC; Playwright kiểm UI chép nguyên văn).
- [x] Sao chép văn bản thuần theo cách Ctrl+C của editor (P-B25): mỗi đoạn một dòng, đoạn rỗng là dòng trống, không còn ký hiệu Markdown. Chép thuần rồi dán thuần vào Chương trống ra cùng số đoạn.
- [x] Đang có thay đổi chưa lưu: lệnh sao chép chờ lượt lưu và chép bản vừa lưu.
- [x] Xuất: hộp chọn thư mục (không phải «Lưu thành…»); tên tệp theo Bất biến 3 của P-A19; thẻ việc nền hiện tiến độ và tên tệp đã tạo (`receipt.file_name` nguyên văn kèm thư mục, rơi về thư mục nếu `receipt: null`); hủy hộp chọn thì không gọi lệnh.
- [x] Tệp cùng tên đã có (P-A39 trả `conflict.state` kèm tên tệp): hỏi «Thay tệp cũ?»; đồng ý thì gửi lại với cờ thay, không thì không ghi.
- [x] Mở Doc bản dịch EN của Chương: Sao chép ra đúng bản EN, menu không có Xuất (Res không có `chapter_id`).
- [ ] **Người kiểm:** trên Windows, xuất một Chương thật và mở tệp bằng Notepad, dán bản sao chép vào Word.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #548, Hà Đạt vòng 2 ở `662c470`; sau khi gộp `main` CI 5/5 ở `300f043`, gộp `2e2b1d7` 22/12).

## Không làm

Xuất Word, EPUB, PDF; xuất nhiều Chương (màn xuất của B4); gõ và dán (P-B25).

## Bàn giao

**Đã đọc 4/4** mục (`--print P-B51`) và tra bản sao `A0-Trang-tong.dc.html`, `B4-Cai-dat.dc.html`, `T10-Chon-dich-xem-truoc.dc.html` (chế độ khung tạm).

**Ca đỏ trước sửa (B1 & sửa vòng 1):**
- Rust `export::tests::single_chapter_receipt_*`: 3 đỏ (`left: None`, `right: Some({"file_name": ...})`); `cancelled_export_and_volume_export_leave_receipt_null`: hồi quy xanh.
- Playwright `chapter-export.spec.js`: `9 passed, 3 failed` (`B51-4`, `B51-11` thiếu tên tệp `.md`; `B51-12` gửi `include_archived: false` cho Doc chính Lưu trữ). Sau khi thêm hiển thị tên tệp, `B51-11` đỏ lần nữa do tràn ngang ở `390×720` (`904px > 307px`) ở `<p>` của `BackgroundJob.svelte`.
- Trước đó (đợt đầu & vòng 1 B2): `writing-session.test.js` `37/1`, `chapter-export.spec.js` `6/6` và `7/3` (`B51-7`, `B51-8`, `B51-9`), `chapter_markdown_ipc` chưa có lệnh.

**Đã sửa:**
- Lõi (`export/mod.rs`, `export/tests.rs`): `ChapterMarkdown` + `Vault::chapter_markdown` trả thêm `include_archived` (Chương, Quyển chứa hoặc Doc chính Lưu trữ; `None` cho Doc không phải Doc chính); `run_markdown_export` trả `receipt: { "file_name": item.file_name }` khi việc xuất một Chương tới `Done` (kể cả nhánh khôi phục `index == item_count == 1`), giữ `None` cho Quyển/Truyện/hủy/lỗi. Không đổi đặt tên, kiểm trùng, ghi tệp, tiến độ hay vòng đời.
- Hợp đồng & Tauri (`lenh_nen_v0.toml`, `import_export.rs`, `main.rs`, `tests/package_jobs.rs`): cập nhật `mo_ta` tại dòng cho `vault_export` và `vault_chapter_markdown_get`; thêm `include_archived` tùy chọn cho `VaultChapterMarkdownGetRes`; sinh lại `commands.ts` và `VaultChapterMarkdownGetRes.ts`.
- App: `StudioPage.svelte` hiện `receipt.file_name` nguyên văn kèm thư mục (`studio.export.job_file`, rơi về `studio.export.job_directory` khi `receipt` rỗng) và bỏ `lib_chapter_list` phụ (dùng `meta.include_archived ?? false`); `sample-commands.ts` đồng bộ `receipt.file_name`, `include_archived` và hỗ trợ `SampleFault.receipt`; `BackgroundJob.svelte` thêm 1 dòng `overflow-wrap: anywhere` ở `p` để tên tệp dài không tràn ở `390×720`; `app/tests/chapter-export.spec.js` thêm `B51-11`, `B51-12` và khẳng định tên tệp ở `B51-4`. Đã gộp `origin/main` (`6ea2685`).

**Kiểm đã chạy:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` đạt; `export::` `45/0` (đủ P-A19, P-A39, B1, `include_archived`); `lilikan --locked -- tests::package_jobs` `19/0`, `error_catalog` `1/1`; `kiem_tra.py` `2366/0`, `kiem_hop_dong.py` `347/0`, `check_boundaries.py` `315/0`, `check_generated_ts.py` khớp, `check_phieu_doc.py` `193/0`. `app/`: `check` (`0/0`), `lint`, `format:check` đạt; `writing-session.test.js` `38/38`; `chapter-export.spec.js` `12/12`; `backup-settings.spec.js` `44/44`. Ô **Người kiểm** Windows để trống.

**Nợ hình / lệch bản sao:** Menu `⋯` gắn ở `header.bar`; thẻ `BackgroundJob` nằm trong `StudioPage` (rời trang dừng hỏi); chưa có nút «Mở thư mục» và hộp trung gian B4 màn 6 (chốt 22/12).

**Câu hỏi cho TL:** Không còn câu hỏi mở (4 câu đã chốt ở bình luận 09:18 và quyết định TL 22/12 10:00).

