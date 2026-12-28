# P-B46 · Trang Ý tưởng trên kho thật: ghi, sửa, thẻ, vòng đời, Lưu trữ

- **Tạo lúc** 2026-12-25 15:50 (UTC+07:00)
- **Ảnh hưởng đến** tab Ý tưởng của Thư viện; phiếu nối nơi dùng, Ghi ý nhanh và Duyệt nhanh (dự kiến).
- **Bản sửa của** Không có. Phiếu nối của [P-B68](P-B68-trang-y-tuong.md). Mười lệnh `idea_*` đã có từ [P-B41](P-B41-lenh-tauri-y-tuong.md), chưa màn nào gọi; chủ dự án đồng ý 25/12 15:37. Sửa 25/12 (TL) theo mô phỏng #885, chủ dự án đồng ý 21:22: cờ tính năng và kho chỉ đọc lấy từ P-C26, tìm trên mọi phạm vi, tên thẻ gộp ở trang đầu, ý cũ không có Doc.

- **Làn** B · **Bước** Đợt 3 (7A) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #885 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md) #911, [P-B68](P-B68-trang-y-tuong.md) #774, [P-B41](P-B41-lenh-tauri-y-tuong.md), [P-B97](P-B97-xuat-markdown-that.md) #833 đã gộp); **Mở khóa** phiếu nối nơi dùng của ý tưởng (dự kiến)

## Mục lục đọc

**16 mục · khoảng 7.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B46`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 86–275 | 86–275 | 636 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 37–383 | 37–383 | 1.300 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/tags.rs` | dòng 1–80 | 1–80 | 331 |
| 4 | `app/src/lib/features/ideas/IdeasPage.svelte` | dòng 1–130 | 1–130 | 438 |
| 5 | `app/src/lib/features/ideas/ideas.ts` | dòng 1–172 | 1–172 | 639 |
| 6 | `app/src/lib/features/ideas/actions.ts` | dòng 1–27 | 1–27 | 186 |
| 7 | `app/src/lib/features/ideas/IdeaDetail.svelte` | dòng 1–150 | 1–150 | 496 |
| 8 | `src-tauri/src/idea.rs` | dòng 1–92 | 1–92 | 218 |
| 9 | `app/src/lib/bridge/app-commands.ts` | dòng 1–37 | 1–37 | 234 |
| 10 | `docs/phieu/P-B68-trang-y-tuong.md` | dòng 34–52 | 34–52 | 487 |
| 11 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 15–84 | 15–84 | 229 |
| 12 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 276–420 | 276–420 | 394 |
| 13 | `crates/lilikan-core/src/modules/m01_idea/search.rs` | dòng 170–273 | 170–273 | 376 |
| 14 | `crates/lilikan-core/src/modules/m01_idea/tags.rs` | dòng 115–200 | 115–200 | 275 |
| 15 | `app/src/lib/features/ideas/IdeasPage.svelte` | dòng 131–328 | 131–328 | 372 |
| 16 | `app/src/lib/features/ideas/IdeaDetail.svelte` | dòng 157–340 | 157–340 | 345 |


## Mục tiêu

Trong app thật, tác giả mở Thư viện › Ý tưởng, bấm «Ghi ý», gõ «Hạnh giấu lá thư trong mái chèo», chọn «Mùa gió chướng». Ý hiện đầu danh sách. Gắn thẻ «Lá thư», sửa thêm một câu và chữ tự lưu. Khi `idea.review` tắt, ô vòng đời mờ kèm câu giải thích. Lưu trữ rồi Hoàn tác. Đóng mở app: mọi thứ còn nguyên.

## Phạm vi sửa

`app/src/lib/features/ideas/` (`register.ts` mới, thành phần nối), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `crates/lilikan-core/src/modules/m01_idea/` (`commands.rs`, `ideas.rs`, `search.rs`, `tags.rs`: danh sách ở Hợp đồng) và bộ thử, bộ thử adapter, kiểu TS sinh lại. Không migration, không lệnh mới.

## Hợp đồng

- **Lõi, `idea_list`:** `scope_id` trống được (mọi Truyện đang dùng và Thư viện, mỗi ý một dòng); thêm lọc `lifecycle_code?`, `use_code?` (có giá trị `none` là chưa dùng), `tag_name?` (so bằng `normalized_name`, giữ dấu tiếng Việt; dùng ở mọi phạm vi, kể cả ý Dùng chung; gửi cả `tag_id` lẫn `tag_name` thì `input.invalid`). Mỗi dòng thêm `scope_id`, `story_title` (trống khi thuộc Thư viện), `lifecycle_code`, `tags`, `use_summary`, `excerpt` (200 ký tự đầu của nội dung, cắt theo ký tự người đọc thấy). `Res` thêm `next` và, ở trang đầu, `total`, `library_id` (trống khi kho chưa có Thư viện), `tag_names` (tên thẻ gộp của phạm vi đang hỏi). Số câu SQL không tăng theo số ý, trừ đọc nội dung cho các dòng của trang. Hỏi như cũ thì tập và thứ tự như cũ.
- **Lõi, tìm khi `scope_id` trống:** phạm vi tìm của N5 chỉ nhận một ngữ cảnh. Thêm một nhánh đọc chỉ mục ngay trong `m01_idea/search.rs`, cùng khuôn `search_hidden_metadata`, lọc theo mọi ngữ cảnh đang dùng; không gọi lặp theo từng Truyện. Truyện tắt Ý tưởng vẫn được tìm, như danh sách vẫn đọc.
- **Danh sách** đọc theo trang 24, nút «Hiện thêm» thay số trang của bản mẫu (ghi Chỗ lệch), vì lọc và tìm chạy ở lõi. Đổi bộ lọc thì đọc lại từ đầu; gõ ở ô tìm chờ 200 ms sau khi ghép chữ xong; kết quả về trễ của bộ lọc cũ bị bỏ.
- **Bộ lọc Phạm vi:** Mọi nơi, Thư viện, từng Truyện (lấy từ `lib_shelf_list`). «Gắn với bản thảo này» không hiện. Lọc thẻ lấy từ `tag_names` ở trang đầu, **không** gọi `idea_tag_list` cho từng Truyện; dropdown gộp tên cùng chuẩn `normalized_name`. Đang xem Lưu trữ thì ô tìm mờ kèm câu giải thích, vì chỉ mục không chứa ý ở Lưu trữ.
- **Ghi ý:** nút «Ghi ý» mở hộp có nội dung và nơi chứa (mặc định theo bộ lọc Phạm vi, Mọi nơi thì Thư viện). `idea_create`; tạo xong mở ý đó ở cột chi tiết. Nội dung trống thì nút mờ.
- **Sửa nội dung:** gộp nhịp, lưu 800 ms sau lần gõ cuối, khi rời ô, khi đổi ý và khi rời màn; đang ghép chữ thì chờ. `idea_update` gửi `expected_rev`, `expected_title` của bản đang mở. `conflict.stale` hay `conflict.state` (tiêu đề đã đổi) thì giữ chữ đang gõ, báo «Ý này đã đổi ở nơi khác» và nút «Xem bản mới»; không tự ghi đè. Lưu lỗi thì chữ còn nguyên, có Thử lại. Ý cũ không có Doc (`revision_id` trống) chỉ xem, kèm một câu ngắn.
- **Thẻ:** gắn, gỡ, tạo thẻ. Hộp gắn thẻ đọc `idea_tag_list` theo phạm vi sở hữu của ý đang mở. Đổi tên và bỏ thẻ **chưa có lệnh**: «Quản lý thẻ…» không hiện.
- **Nơi dùng:** chưa có lệnh liệt kê, gắn, gỡ. Cột chi tiết chỉ ghi số lượt dùng theo loại từ `use_summary`; các nút gắn, mở, gỡ không hiện. Gợi ý tên Wiki, «Duyệt nhanh» không hiện.
- **Cờ tính năng và kho chỉ đọc** đọc bằng `cfg_scope_get` của [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md) (`idea.quick`, `idea.review`) và `readOnly` ở `appCommands()`.
- **Vòng đời:** `idea_lifecycle_set`; `idea.review` tắt thì ô vòng đời mờ kèm câu giải thích. Ô này, Lưu trữ, Khôi phục chưa có ở `IdeaDetail.svelte`, phiếu này thêm.
- **Lưu trữ, khôi phục:** `idea_archive` có Hoàn tác bằng `idea_restore`; ý ở Lưu trữ chỉ xem và Khôi phục được.
- **Gửi lại vì hết hạn chờ** dùng cùng `op_id` (MHT-06). Kho chỉ đọc: xem được, mọi nút ghi mờ.
- **Ý tưởng tắt:** danh sách vẫn đọc; lệnh ghi trả `module.off`, hiện `loi.module.off`, chữ đang gõ không mất.
- Màn lấy lệnh qua `appCommands()`; đăng ký `ideas` (`library`), bản mẫu thành `ideas-sample`, ca của P-B68 chỉ đổi đường dẫn.
- Sao lưu tự động và cổng kết phiên của Studio không áp cho ý tưởng; rời màn khi lượt lưu cuối lỗi thì hỏi ở lại hay bỏ.

## Miền hỗ trợ

- Trong miền: 5.000 ý, 500 Truyện, ý tới 20.000 chữ; cửa sổ từ 840 px; Telex, VNI; MHT-05, MHT-06.
- Ngoài miền: hai cửa sổ cùng sửa một ý; chia sẻ, chép ý sang Truyện khác.

## Tiến độ

- [x] Danh sách ở lõi và bộ thử
- [x] Ca đỏ của giao diện trên cầu mẫu
- [x] Danh sách, chi tiết, tự lưu, thẻ, Lưu trữ
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu, kiểm thân yêu cầu gửi đi, tải lại trang giữa các bước.
- [x] Bật `idea.review`, chuyển sang Giữ, tải lại vẫn thấy Giữ.
- [x] Lọc «Lá thư» trong Truyện ra cả ý riêng và ý Dùng chung mang thẻ cùng tên.
- [x] Lõi: lọc từng loại và kết hợp; ý Dùng chung chỉ một dòng; 5.000 ý, đếm câu SQL như khi có 50 ý.
- [x] Gõ rồi đổi ngay sang ý khác, rồi rời màn: không mất chữ, không ghi nhầm ý.
- [x] Hai lượt lưu nối nhau: lượt sau dùng `revision_id` của lượt trước. `conflict.stale`: chữ còn, không ghi đè.
- [x] Hết hạn chờ khi Ghi ý rồi gửi lại: một ý.
- [x] Đang ghép Telex: không lưu nửa chữ, Enter không gửi hộp.
- [x] Ý tưởng tắt; kho chỉ đọc; kho chưa có ý; Truyện ở Lưu trữ.
- [x] Trong app thật không có nút nào bấm mà không làm gì.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp 28/12 17:37: PR #936 đã duyệt, CI xanh, bằng chứng ở Bàn giao và báo cáo duyệt.
- [ ] **Người kiểm:** ghi, sửa, lưu trữ một ý trên Windows bằng Unikey. (chờ người kiểm)
- [ ] **Người kiểm:** tìm «mai cheo» trong app thật sau khi P-B87 gộp. (chờ người kiểm)

## Không làm

Nơi dùng, đổi tên và bỏ thẻ (tên lệnh đã có, phiếu nối sau); Ghi ý nhanh trong Soạn thảo, Duyệt nhanh ([P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md)).

## Bàn giao

- **Đã đọc** 6/6 mục bước + 16/16 mục phiếu. Đọc thêm báo cáo và quyết định trên PR #936 để xác định phạm vi, phần danh sách và Người kiểm của phiếu để giữ trang 24 ý và hai ca thủ công. Tra mã luồng thật, cầu mẫu, EmptyState, khóa dịch và bộ thử để đối chiếu A26 và thứ tự gửi.
- **Đã xong** Trang Ý tưởng dùng lệnh kho thật. Chữ hợp lệ sau lỗi tự lưu lại, gửi lại đúng thứ tự theo MHT-06, giữ bản nháp khi xung đột. Tách lỗi theo đích, bỏ con trỏ cũ khi lọc lại, giữ các trang đã mở sau tự lưu. Hiện Hoàn tác sau khi tải lại. Bổ sung gợi ý và nút cho hai trạng thái rỗng, rút ngắn nhãn nơi dùng và bỏ hai khóa thừa.
- **Kiểm** Trên mã cũ, `pnpm exec playwright test ideas-live.spec.js -g B1` với cấu hình Chromium cục bộ có 3 ca đỏ (tải lại thấy chữ cũ, thiếu lượt sau db.busy và op.timeout), ca xung đột xanh. Sau sửa đạt 48/48 ca Playwright Ý tưởng. Rust fmt, Clippy, test (3.061 đạt, 7 bỏ qua), SQLite, hợp đồng, mọi `check_*.py`, pnpm check, lint, format:check đạt. Node 410/410 khi chạy tuần tự riêng, ca tốc độ 20.000 từ vượt 100 ms khi chạy cùng Rust. Ảnh sáng, tối, hẹp, rỗng, không khớp, Ghi ý và lỗi ở `app/tests/screenshots/P-B46/`.
- **Còn mở** Hai ca Người kiểm phía trên và [nợ hình](../phat-trien/no-hinh/P-B46.md). Chưa tự mở canvas gốc. CI theo dõi trên PR.
- **Tiêu hao** Hai phiên gồm một phiên sửa vòng 1. Không có số đo hạn mức 5 giờ trước → sau hay ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không có câu hỏi mới.

### Chỗ lệch bản sao

A26 `1798123671-83e7` dùng số trang, bản nối dùng «Hiện thêm» theo con trỏ. Cột chi tiết ngang 360 px theo P-B68. Chỉ hiện số nơi dùng, bỏ lệnh chưa nối, thêm vòng đời và Lưu trữ theo hợp đồng.

**Đóng phiếu (TL, 28/12):** PR #936 đã gộp vào `main`, chủ dự án cho gộp 28/12 17:37. Duyệt vòng 2 xác nhận lỗi vòng 1 đã sửa, chỉ còn chờ CI Windows; CI sau đó xanh. Còn hai ô Người kiểm trên Windows, ô tìm chờ P-B87.
