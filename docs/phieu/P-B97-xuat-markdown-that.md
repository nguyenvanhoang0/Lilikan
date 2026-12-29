# P-B97 · Xuất Markdown cả Truyện, Quyển, Chương trên kho thật

- **Tạo lúc** 2026-12-24 21:53 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu; nhập gói thật ([P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) rồi phiếu nối, dự kiến).
- **Bản sửa của** Không có. Nửa sau của phiếu nối [P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md); nửa nhập gói chờ lõi trả đủ dữ liệu. Chủ dự án đồng ý 24/12 21:45. App chưa gọi lệnh nào của Ý tưởng, Wiki, Timeline, Hành trình viết, Đối chiếu bản dịch; đây là một trong các phiếu nối màn đợt 3 với lệnh thật. Sửa 25/12 (TL) theo mô phỏng #794, chủ dự án đồng ý 08:26: chọn thư mục qua `pickVaultFolder()`, gửi lại giữ `op_id`, đổi kho thì xóa trạng thái cũ, đủ tệp trong Phạm vi.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #794 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md) đã gộp, `vault_export` đã có); **Mở khóa** phiếu nối nhập gói (dự kiến)

## Mục lục đọc

**11 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B97`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/transfer/ExportMarkdown.svelte` | dòng 26–120 | 26–120 | 376 |
| 2 | `app/src/lib/features/transfer/transfer.ts` | dòng 50–100 | 50–100 | 194 |
| 3 | `app/src/lib/features/transfer/ExportMarkdownSample.svelte` | dòng 1–96 | 1–96 | 273 |
| 4 | `app/src/lib/shell/registry.ts` | dòng 1–50 | 1–50 | 236 |
| 5 | `app/src/lib/features/settings/backup-text.ts` | dòng 52–140 | 52–140 | 326 |
| 6 | `src-tauri/src/import_export.rs` | dòng 78–154 | 78–154 | 175 |
| 7 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 50–62 | 50–62 | 73 |
| 8 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 203–250 | 203–250 | 259 |
| 9 | `app/src/lib/features/transfer/ExportMarkdown.svelte` | dòng 121–260 | 121–260 | 268 |
| 10 | `app/src/lib/features/settings/backup-text.ts` | dòng 140–198 | 140–198 | 137 |
| 11 | `app/src/lib/bridge/vault.ts` | dòng 1–17 | 1–17 | 71 |


## Mục tiêu

Trong app thật, tác giả vào Cài đặt › Dữ liệu › Kho và sao lưu, khối «Nhập và xuất», bấm «Xuất Markdown…», chọn Truyện «Mùa gió chướng», Quyển 2, thư mục `D:\Xuat`, bấm Xuất. Thẻ việc nền chạy tới «Xong · 25 tệp» và thư mục có 25 tệp. Xuất lại sau khi sửa một Chương: app hỏi trước khi thay tệp.

Hiện chỉ xuất được từng Chương từ menu ⋯ của Soạn thảo.

## Phạm vi sửa

`app/src/lib/features/transfer/` (`register.ts` mới cho `export-markdown`, thành phần nối, `ExportMarkdown.svelte`, `transfer.ts`, `vi.json`; ID mẫu ở `register.sample.ts` đổi thành `export-markdown-sample`), `app/src/lib/features/settings/SettingsPage.svelte` (khối «Nhập và xuất»), `backup-text.ts` (hai mã ở dưới), `app/src/lib/bridge/` (chỗ lấy lệnh cho màn đăng ký), `app/src/app/App.svelte` (đặt chỗ đó), `app/src/lib/i18n/vi.json`, cầu mẫu, `app/tests/`. Không đổi Rust.

## Hợp đồng

- **Màn đăng ký lấy lệnh ở đâu:** `FeatureViewProps` không có lệnh. Thêm ở `app/src/lib/bridge/` một ngữ cảnh Svelte: `provideCommands(commands)` gọi một lần ở `App.svelte`, `appCommands()` cho màn ở `register.ts`. Các phiếu nối sau dùng lại, không truyền lệnh qua `params` và không import cầu trực tiếp trong màn. Không có ngữ cảnh thì ném lỗi rõ tên hàm. Ngữ cảnh mang thêm `pickFolder` (là `pickVaultFolder()` ở `bridge/vault.ts`) và hàm đổi lỗi `backupError`; không thêm hai thứ này vào `WritingCommands`. **Không** gọi thẳng `vaultFolderPick` sinh tự động: lệnh này không nhận `req`.
- **Bản mẫu còn xem được:** `#/p/export-markdown` ở bản dev chạy màn thật trên cầu mẫu; các tình huống `?state=`, `?error=` của P-B85 giữ ở màn mẫu `#/p/export-markdown-sample`; ca của P-B85 đổi đường dẫn.
- **Danh sách:** mọi Truyện từ `lib_shelf_list` (đọc hết các trang, cỡ trang mặc định của lệnh); Quyển từ `lib_story_get` và Chương từ `lib_chapter_list` chỉ đọc khi chọn Truyện, qua prop mới `onstory`. Quyển trống tên hiện «Quyển n», Chương trống tên hiện «Chương n» như Thư viện.
- **Xuất:** `vault_export` với `context_id` của Truyện từ `lib_story_get`; `scope` theo ba lựa chọn; thư mục chọn trước bằng `pickFolder`. Mỗi lần bấm Xuất là một `op_id` mới; gửi lại vì hết hạn chờ thì dùng `op_id` cũ (MHT-06): `ExportMarkdown.svelte` đang gộp «Thử lại» với «Xuất», phải tách.
- **Tiến độ:** hỏi `vault_job_status` theo `[goi] chu_ky_hoi_tien_do` như Soạn thảo; Hủy gọi `vault_job_cancel`.
- **Rời màn khi đang xuất:** việc vẫn chạy. Quay lại trong cùng lần mở app thì thấy lại thẻ đó. Trạng thái gắn với kho đang mở: đổi kho thì ngừng hỏi tiến độ và bỏ thẻ cũ.
- **Kết quả:** lệnh chỉ trả tên tệp khi xuất một Chương. Với Quyển và Truyện, khung kết quả ghi số tệp (`item_count`) và thư mục, không có danh sách tên, không có câu «rút gọn tên».
- **Tệp đã có:** `conflict.state` kèm `exists` thì hỏi, liệt kê tối đa 8 tên và «và n tệp nữa»; đồng ý thì xuất lại với `replace_existing: true`, `op_id` mới.
- **Lỗi** qua `backupError()`; sửa hàm này để `io.legacy_encoding` và `io.unreadable` trả «Chọn tệp khác…» theo bảng lỗi B4, lượt phục hồi giữ như cũ. `io.unreadable` kèm `missing_codec`, `unsupported_table`, `missing_record` vẫn theo `unreadableMessage()` như nay. `lib/features/transfer/` không import `settings/` (RG-06): hàm truyền từ lớp ngoài qua ngữ cảnh hoặc props.
- **Khối «Nhập và xuất»** theo B4: phiếu này chỉ có nút Xuất Markdown…; Nhập gói… thêm khi có phiếu nối.

## Miền hỗ trợ

- Trong miền: 500 Truyện, Truyện 3.000 Chương; cửa sổ từ 840 px; MHT-06.
- Ngoài miền: thẻ việc nền dùng chung cho cả app; «Mở thư mục»; định dạng khác Markdown.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu trên cầu mẫu
- [x] Ngữ cảnh lệnh, khối ở Cài đặt
- [x] Nối danh sách, việc nền, hỏi thay tệp
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu trên cầu mẫu, đúng thân yêu cầu gửi đi cho cả ba phạm vi.
- [x] Đổi Truyện khi danh sách Chương cũ còn đang tải: không hiện Chương của Truyện cũ.
- [x] Hủy giữa chừng; rời màn rồi quay lại khi đang chạy; xong trong lúc ở trang khác.
- [x] Hết hạn chờ rồi Thử lại: cùng `op_id`; đồng ý thay tệp: `op_id` mới. Đổi kho khi đang xuất rồi quay lại màn: không thấy thẻ của kho cũ.
- [x] Xuất một Chương từ menu ⋯ vẫn đúng như trước.
- [x] Kho chưa có Truyện: câu trống, nút Xuất mờ. Kho chỉ đọc: xuất vẫn được nếu lõi cho, không thì hiện lỗi của lõi; người làm kiểm và ghi Bàn giao.
- [x] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh. (PR #833, duyệt vòng 1 Đạt, CI xanh ở `ebb26a5`, gộp `6dbcbd0` 25/12)
- [ ] **Người kiểm:** xuất một Quyển thật trên Windows, mở vài tệp.

## Không làm

Nhập gói ([P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) trước); nhập .docx, .md, .txt; chuyển kho.

## Bàn giao

- **Đã đọc** 11/11. Đọc thêm: `StudioPage.svelte` (cách hỏi tiến độ, hộp thay tệp), `sample-commands.ts` (cầu mẫu), `App.svelte` (đường quay lại), `jobs.rs` và `export/` (gửi lại cùng `op_id`, kho chỉ đọc, tên tệp trong biên nhận).
- **Đã xong:** Cài đặt › Nhập và xuất › Xuất Markdown… mở màn thật `#/p/export-markdown`; bản mẫu ở `#/p/export-markdown-sample`. Lệnh qua `provideCommands()`, `appCommands()` (`bridge/app-commands.ts`); ngữ cảnh mang thêm `vaultFolder()` để màn biết đã đổi kho. Trạng thái việc ở `export-session.ts`, danh sách ở `export-source.ts`.
- **Kiểm:** 17 ca mới ở `export-markdown.spec.js`, đỏ cả 17 trên mã cũ. Cố ý làm hỏng ba chỗ (đọc Chương đua nhau, `op_id` khi hết hạn chờ, đổi kho) thì ca tương ứng đỏ. `check`, `lint`, `format:check`, `build`, Node 336/336, bộ kiểm Python, `fmt`, `clippy` đạt. Playwright 1.110/1.118: 8 ca `scrollbar.spec.js` không mở được trình duyệt ở máy này, CI Ubuntu đạt. `cargo test`: 3 ca `rebuild_faults` đỏ vì chạy bằng root, chạy lại bằng người dùng thường thì đạt.
- **Kho chỉ đọc:** lõi ghi sổ việc nền vào kho trước khi xuất nên từ chối bằng `vault.read_only` (đọc mã, chưa chạy trên kho thật); màn hiện câu lỗi đó, nút Đóng. Cầu mẫu nay từ chối giống vậy.
- **Đổi kèm ở cầu mẫu:** `limit` trống trả 24 Truyện mỗi trang như lõi; việc xuất đếm đúng số Chương trong phạm vi.
- **Chỗ lệch bản sao** (B4): phạm vi ban đầu là Truyện, B4 vẽ Quyển, vì Truyện chưa chia Quyển vẫn xuất được ngay; chỉ có hàng Xuất Markdown trong khối; không có «Mở thư mục». Hộp thay tệp có danh sách tên, B4 không vẽ. Phần hình ở [nợ hình](../phat-trien/no-hinh/P-B97.md).
- **Còn mở:** Người kiểm xuất trên Windows; chưa chạy trong cửa sổ Tauri. Phiếu nối nhập gói thêm hàng «Nhập gói…».
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho chủ dự án:** lệnh hủy bị lỗi thì thẻ vẫn chạy và bấm Hủy lại được, không báo lỗi riêng. Phiếu không nói tới ca này; cần câu báo thì ghi thêm.
