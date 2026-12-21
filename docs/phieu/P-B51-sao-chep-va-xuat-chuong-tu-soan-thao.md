# P-B51 · Sao chép toàn Chương và xuất Markdown từ Soạn thảo

- **Tạo lúc** 2026-12-18 10:40 (UTC+07:00)
- **Ảnh hưởng đến** menu ⋯ của Chương trong Soạn thảo, cầu `app/src/lib/bridge/`; dùng lõi xuất của [P-A19](P-A19-xuat-chuong-markdown.md) qua lệnh `vault_export` của [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md).
- **Bản sửa của** Không có. Tách từ dự kiến P-B25 (18/12), phần ED-07. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`. Sửa 20/12 theo mô phỏng [#448](https://github.com/nguyenvanhoang0/Lilikan/pull/448), chủ dự án đồng ý 10:55 (mục Chốt 20/12). Sửa 20/12 theo báo cáo định kì 09:30–16:30 (#409), chủ dự án đồng ý 19:26. Sửa 21/12 theo mô phỏng #507 (nhóm 2): thêm `writing-session.ts` vào Phạm vi sửa. Sửa 21/12 theo mô phỏng #507 (nhóm 4): mục Chốt 21/12 ở Hợp đồng.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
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

`app/src/app/` (menu ⋯ của Soạn thảo), `app/src/lib/bridge/`, `app/src/lib/workspace/writing-session.ts` (chỉ thêm `flush()` lưu mà không đóng phiên và getter `revisionId`; sửa 21/12, mô phỏng #507), `app/src/lib/i18n/vi.json`, `src-tauri/src/` (đăng ký lệnh `vault_chapter_markdown_get`). Ngoại lệ lõi có tên (TL 18/12): trong `crates/lilikan-core/src/foundation/n1_vault/export/` chỉ được thêm một hàm đọc công khai theo Doc ở một revision, trả chuỗi Markdown, tiêu đề và Chương mà Doc là Doc chính, gọi lại `markdown::to_markdown` của P-A19; không đổi hành vi xuất tệp, bộ thử P-A19 phải đạt trước và sau.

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
- **Thiết kế:** đọc thêm `docs/thiet-ke/bang/B4-Cai-dat.dc.html` (hộp xuất, thẻ việc nền), `T10-Chon-dich-xem-truoc.dc.html`, `A0-Trang-tong.dc.html` (menu ⋯); `StudioPage.svelte` chưa có menu ⋯ thì đặt nút trên `header.bar`.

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
- [ ] Xuất: hộp chọn thư mục (không phải «Lưu thành…»); tên tệp theo Bất biến 3 của P-A19; thẻ việc nền hiện tiến độ và tên tệp đã tạo; hủy hộp chọn thì không gọi lệnh. (Còn thiếu **tên tệp đã tạo** trên thẻ khi xong vì `run_markdown_export` trả `receipt: None` — xem Câu hỏi cho TL #1.)
- [x] Tệp cùng tên đã có (P-A39 trả `conflict.state` kèm tên tệp): hỏi «Thay tệp cũ?»; đồng ý thì gửi lại với cờ thay, không thì không ghi.
- [x] Mở Doc bản dịch EN của Chương: Sao chép ra đúng bản EN, menu không có Xuất (Res không có `chapter_id`).
- [ ] **Người kiểm:** trên Windows, xuất một Chương thật và mở tệp bằng Notepad, dán bản sao chép vào Word.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (Kiểm cục bộ đạt; `cargo test -p lilikan-core --locked` quá hạn 10 phút trên VM ở `m02_wiki::package_tests`, chưa đỏ — chờ CI 5/5.)

## Không làm

Xuất Word, EPUB, PDF; xuất nhiều Chương (màn xuất của B4); gõ và dán (P-B25).

## Bàn giao

**Đã đọc 4/4** mục (`--print P-B51`) và tra bản sao `A0-Trang-tong.dc.html`, `B4-Cai-dat.dc.html`, `T10-Chon-dich-xem-truoc.dc.html` (chế độ khung tạm).

**Ca đỏ trước sửa:** `writing-session.test.js` `37/1` (`revisionId` là `undefined`); `chapter-export.spec.js` `6/6` đỏ (chưa có nút `Thao tác Chương`); `cargo test -p lilikan chapter_markdown_ipc_...` đỏ (`Command vault_chapter_markdown_get not found`).

**Đã sửa:**
- Lõi (`export/mod.rs`, ngoại lệ TL 18/12): thêm `ChapterMarkdown` và `Vault::chapter_markdown` (lọc revision theo `context_id`/`doc_id`, `presence = 'present'`, chọn Doc chính `ORDER BY position, doc_id LIMIT 1`, dùng `chapters.title` cho Doc chính và `docs.title` cho Doc khác, không đổi xuất tệp). Thêm ca `export/tests.rs`.
- Tauri (`import_export.rs`, `main.rs`, `tests/package_jobs.rs`): thêm và đăng ký `vault_chapter_markdown_get`; sinh kiểu `VaultChapterMarkdownGetReq/Res` và `gen/commands.ts`.
- App: `writing-session.ts` thêm `revisionId`, `flush("manual")`; `commands.ts`, `sample-commands.ts` nối 4 lệnh, `pickExportFolder`, `?export-conflict=1`; `StudioPage.svelte`, `App.svelte`, `main.ts`, `vi.json` thêm menu `⋯` (Sao chép Markdown từ lõi, Sao chép thuần qua `getText` + `blockSeparator: "\n"` từ bản đã lưu, Xuất Markdown… ẩn khi thiếu `story_id`/`chapter_id`), chờ `flush()`, xử lý lỗi clipboard, hộp **Thay tệp cũ?** (`op_id` mới, `replace_existing: true`) và thẻ `BackgroundJob` thu gọn được; thêm `tests/chapter-export.spec.js`.

**Kiểm đã chạy:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` đạt; `export::` `40/0`; `lilikan --locked` `196/0` (`2` bỏ qua, `error_catalog` `1/1`); `lilikan-core --locked` quá hạn 10 phút trên VM ở `m02_wiki::package_tests` (chưa đỏ, chờ CI); `kiem_tra.py` `2361/0`, `kiem_hop_dong.py` `338/0`, `check_boundaries.py` `315/0`, `check_generated_ts.py` khớp, `check_phieu_doc.py` `183/0`. `app/`: `check` (`0/0`), `lint`, `format:check` đạt; `writing-session.test.js` `38/38`; `writing-flow` + `editor` `78/78`; `chapter-export.spec.js` `6/6`. Ô **Người kiểm** Windows để trống.

**Nợ hình / lệch bản sao:** Menu `⋯` gắn ở `header.bar`; thẻ `BackgroundJob` nằm trong `StudioPage` (rời trang dừng hỏi); chưa có nút «Mở thư mục» và hộp trung gian B4 màn 6.

**Câu hỏi cho TL:**
1. `run_markdown_export` trả `receipt: None` nên thẻ xong chưa hiện tên tệp/rút gọn tên Windows; nhờ chốt định dạng `receipt` (ngoại lệ P-B51 không đổi xuất tệp).
2. `VaultChapterMarkdownGetRes` chưa có cờ Lưu trữ; UI tạm gọi `lib_chapter_list` suy `include_archived` (chưa phủ ca Chương active nhưng riêng Doc Lưu trữ).
3. `vault_folder_show` chỉ mở `last_attempt` kho nên chưa có nút «Mở thư mục» xuất.
4. Giữ luồng mở thẳng hộp chọn thư mục (3 thao tác, ghi «Bản chính hiện tại của Chương» ở thẻ và hộp thay) hay thêm hộp trung gian B4 màn 6.
