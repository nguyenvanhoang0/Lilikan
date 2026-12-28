# P-E10 · Màn Cần xử lý trên kho thật

- **Tạo lúc** 2026-12-26 18:32 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện; mọi mô-đun gửi việc về Cần xử lý.
- **Bản sửa của** Không có. Phiếu nối của [P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md). Lõi đang ghi việc thật (hồ sơ đã xóa còn chỗ trỏ, cảnh mất chỗ gắn, tham chiếu thiếu sau khi nhập gói, dời mốc) nhưng app thật chưa có chỗ xem. Chủ dự án đồng ý viết 26/12 18:24. Sửa 28/12 (TL) theo mô phỏng #951, chủ dự án đồng ý 28/12 07:37: cột «Ẩn khi tắt», lượt đọc thêm khi có công cụ tắt, `doc_id` của Chương, lúc hiện Hoàn tác.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #951 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A73](P-A73-danh-dau-viec-cua-truyen-luu-tru.md) #934, [P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md), [P-A72](P-A72-can-xu-ly-doc-va-danh-dau.md), [P-B97](P-B97-xuat-markdown-that.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**14 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E10`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/review-queue/queue.ts` | dòng 1–109 | 1–109 | 397 |
| 2 | `app/src/lib/features/review-queue/queue-state.ts` | dòng 1–12 | 1–12 | 70 |
| 3 | `app/src/lib/features/review-queue/ReviewQueue.svelte` | dòng 26–175 | 26–175 | 558 |
| 4 | `app/src/lib/features/review-queue/ReviewQueue.svelte` | dòng 175–325 | 175–325 | 475 |
| 5 | `app/src/lib/features/review-queue/ReviewRow.svelte` | dòng 1–109 | 1–109 | 249 |
| 6 | `app/src/lib/features/review-queue/vi.json` | dòng 1–74 | 1–74 | 408 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 18–90 | 18–90 | 246 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 192–264 | 192–264 | 213 |
| 9 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 176–195 | 176–195 | 354 |
| 10 | `app/src/lib/bridge/app-commands.ts` | dòng 1–37 | 1–37 | 234 |
| 11 | `app/src/lib/features/transfer/register.ts` | dòng 1–13 | 1–13 | 40 |
| 12 | `app/src/app/App.svelte` | dòng 1195–1236 | 1195–1236 | 106 |
| 13 | `app/src/lib/features/library/StoryPage.svelte` | dòng 33–125 | 33–125 | 369 |
| 14 | `docs/phieu/P-E09-noi-trang-tien-do.md` | dòng 77–83 | 77–83 | 103 |

## Mục tiêu

Tác giả vừa nhập một gói thiếu hai hồ sơ Dùng chung, và trước đó đã xóa một đoạn có gắn cảnh. Ở trang Truyện, mở «Cần xử lý»: ba việc đang mở, mỗi việc nói bằng câu thường việc gì, ở đâu, từ bao giờ. Chọn nguồn «Gắn lại» còn một. Bấm Bỏ qua, có Hoàn tác; đóng mở app, việc vẫn ở nhóm Đã bỏ qua.

## Phạm vi sửa

`app/src/lib/features/review-queue/` (`register.ts` mới, thành phần nối, bảng ánh xạ, `vi.json`), `app/src/lib/features/library/StoryPage.svelte` (chỗ đặt liên kết), `app/src/app/App.svelte`, `app/src/lib/shell/registry.ts`, `app/src/lib/bridge/`, cầu mẫu, `app/src/lib/i18n/vi.json`, `app/tests/`. Không đổi Rust, không đổi danh mục.

## Thiết kế

`docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html`, mục Cần xử lý. Khung tạm: phần hình đã dựng ở [P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md), chỗ khác ghi Chỗ lệch.

## Hợp đồng

- **Đọc** `lib_review_list` với `scope_id` là Truyện, theo tình trạng và nguồn đang chọn. Lõi nhận **một** tình trạng mỗi lượt: app thật bỏ lựa chọn «Mọi tình trạng», mặc định «Đang mở».
- **Phân trang** 24 việc. Tổng số lấy từ `counts` của trang đầu, cộng theo các loại của nguồn đang chọn. Lõi đọc theo con trỏ: nhảy tới trang xa thì đọc nối tiếp các lượt 200 việc, giữ phần đã đọc. Đổi bộ lọc, ghi xong hay bấm Thử lại thì đọc lại từ đầu, giữ trang đang xem; trang đó hết việc thì về trang cuối còn việc.
- **Nguồn theo `item_kind`**, một bảng ở một chỗ:

| Nguồn | `item_kind` | Ẩn khi tắt |
|---|---|---|
| Kiểm tra (`kt`) | `rule_hit`, `wiki_duplicate` | `rule_hit` luôn hiện; `wiki_duplicate` theo `wiki.prof` |
| Wiki × Timeline (`wt`) | `moc_shift_impact`, `moc_unresolved` | `wiki.time` |
| Gắn lại (`gl`) | `anchor_relink`, `turn_orphaned`, `idea_target_relink`, `route_merge_broken` | lần lượt `tl.lin`, `wiki.prop`, `idea.quick`; `route_merge_broken` luôn hiện |
| Timeline (`tl`) | `scene_missing_time`, `calendar_link_hidden` | Chỉ ẩn `scene_missing_time` khi cả `tl.world` và `tl.cal` cùng tắt. `calendar_link_hidden` theo `tl.cal` (chủ dự án 28/12). |
| Xóa hồ sơ (`xh`) | `wiki_ref_purged` | `wiki.prof` |
| Nhập gói (`ng`, mới) | `wiki_ref_outside_package`, `shared_ref_missing`, `asset_missing` | `wiki_ref_outside_package` theo `wiki.prof`; hai loại kia luôn hiện |
| Gợi ý Wiki (`gy`, mới) | `wiki_candidate`, `wiki_chapter_review` | `wiki.prof` |
| Bản dịch (`bd`, mới) | `tr_review_needed` | `lang.pair` |
| Ghi chú (`gc`, mới) | `note_open` | luôn hiện |

- Dropdown Nguồn chỉ liệt kê nguồn có việc ở tình trạng đang xem, cùng «Mọi nguồn» và nguồn đang chọn. Ba nguồn mẫu `lq`, `xc`, `gh` chưa có mã nên không có trong app thật. Một ca thử so bảng này với `[review_item]` của `danh_muc_ma.toml`: thêm mã mà quên ánh xạ thì đỏ.
- **Loại app chưa biết:** vẫn hiện ở «Mọi nguồn», tiêu đề «Việc cần xem lại» kèm tên đích, có đủ Bỏ qua, Đánh dấu xong.
- **Chữ của hàng** qua khóa dịch theo `item_kind`, điền `target_title`, số chỗ trong `payload` nếu có. Tên trống thì dùng câu không có tên, không hiện «» rỗng, không hiện mã. `target_presence` là `archived` hay `missing` thì hàng ghi rõ. Người làm đọc `payload` ở nơi ghi từng loại, liệt kê ở Bàn giao; trường lạ hay thiếu thì bỏ qua.
- **Nút làm tiếp** chỉ hiện khi có nơi đến thật: đích là Chương hay bản thảo đang dùng thì mở Doc ở Studio (Chương không kèm `doc_id`: đọc `lib_chapter_list` của Truyện khi bấm, nhớ trong lần mở màn; không thấy thì báo và bỏ nút), Quyển thì mở trang Quyển. Còn lại không có nút và không có phần hướng dẫn «Quay lại»; hộp «Gắn lại đoạn» không mở trong app thật vì chưa có lệnh gắn lại. Màn Wiki, Timeline thật có sau thì thêm một dòng ở bảng nơi đến.
- **Ghi** `lib_review_resolve` với `expected_state` là tình trạng đang thấy. Hiện ngay, gửi ngay; thông báo kèm Hoàn tác chỉ hiện **sau khi lõi trả thành công**. Hoàn tác là một lượt đổi về tình trạng cũ, `op_id` mới. Hàng biến khỏi danh sách thì focus sang hàng kế tiếp. Trong lúc gửi thì nút của hàng đó mờ. Hết hạn chờ: gửi lại cùng `op_id`.
- **Lỗi:** `conflict.stale`: đọc lại, báo «Việc này vừa đổi ở nơi khác». `notfound.archived` ([P-A73](P-A73-danh-dau-viec-cua-truyen-luu-tru.md)): báo Truyện đang ở Lưu trữ, nút về Thư viện. `notfound.object`: bỏ hàng, đọc lại. Lỗi khác: hàng về như cũ, có câu lỗi.
- **Công cụ tắt:** loại của Wiki, Timeline và mô-đun khác ẩn theo cột «Ẩn khi tắt», đọc qua `features` của ngữ cảnh; câu «còn N việc của công cụ đang tắt» tính từ `counts`. Lọc bằng `item_kinds` gửi cho lõi, không lọc sau khi đã phân trang. Loại chưa biết thì luôn hiện. Lõi chỉ nhận danh sách **lấy**, không nhận danh sách bỏ: không có loại nào cần ẩn thì gửi `item_kinds` trống; có thì đọc trước một lượt `limit: 1` để lấy `counts`, rồi gửi mọi loại có trong `counts` trừ loại cần ẩn. Câu «còn N việc…» chỉ hiện ở «Đang mở».
- **Lối vào:** `id: "review-queue"`, `place: "story"`, tuyến `#/p/review-queue?story=<story_id>`, liên kết ở trang Truyện qua cơ chế của [P-E09](P-E09-noi-trang-tien-do.md) (chưa có thì phiếu này tạo đúng như Hợp đồng ở đó, bên gộp sau lấy `main`). Không gắn khóa tính năng: việc nền vẫn có khi mọi công cụ tắt. Liên kết chưa ghi số việc.
- Bộ lọc nhớ trong phiên như P-B81, nhưng **theo từng Truyện**; đổi kho thì quên.
- Màn `review-source` không đăng ký ở app thật. Bản mẫu còn xem được với ID `review-queue-sample`; ca của P-B81 chỉ đổi đường dẫn.
- **Kho chỉ đọc:** xem được, mọi lệnh mờ.

## Miền hỗ trợ

- Trong miền: 5.000 việc; cửa sổ từ 840 px; MHT-05, MHT-06.
- Ngoài miền: danh sách của cả Thư viện; xử lý nhiều việc một lượt; cập nhật khi việc mới phát sinh lúc màn đang mở (mở lại màn mới thấy).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu trên cầu mẫu
- [x] Đọc, phân trang, ánh xạ nguồn và chữ
- [x] Ghi, Hoàn tác, lỗi, lối vào
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu, kiểm cả thân yêu cầu gửi đi; tải lại trang giữa các bước.
- [x] Mỗi `item_kind` của danh mục có một hàng đọc được bằng tiếng Việt; thêm một loại bịa và một loại có `payload` trống.
- [x] 60 việc: trang 3 đúng việc, không lặp; bỏ qua việc cuối cùng của trang 3 thì về trang 2.
- [x] 450 việc: nhảy thẳng trang cuối gọi đúng ba lượt đọc; có công cụ tắt thì bốn.
- [x] Bỏ qua, Hoàn tác, Đánh dấu xong, Mở lại; việc «Nguồn đã đổi» chỉ đóng được.
- [x] Bốn nhánh lỗi ở Hợp đồng; hết hạn chờ khi lõi đã ghi.
- [x] Tắt Lịch, bật Timeline: chỉ việc của Lịch ẩn; loại bịa vẫn hiện.
- [x] Tắt Wiki: việc Wiki ẩn, trang vẫn đủ 24, câu báo đúng số.
- [x] Hai Truyện: bộ lọc của Truyện này không áp sang Truyện kia.
- [ ] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #971 đã duyệt Đạt, PR ghép #1072 CI xanh cả tám job.
- [ ] **Người kiểm:** nhập một gói thiếu hồ sơ Dùng chung trên app Windows, mở Cần xử lý, bỏ qua một việc. (chờ người kiểm)
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Gắn lại đoạn, điền giờ cho cảnh, các màn đích của Wiki và Timeline; mục Cần xử lý ở thanh trạng thái ([P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md)); màn đưa việc về.

## Bàn giao

- **Đã đọc 6/6 mục bước + 14/14 mục phiếu**. Xem thêm báo cáo và quyết định trên #971, LiveQueue, QueuePanel, Toast, bảng loại, phần đọc và vẽ hàng, App, hai màn mẫu và ca thử để lần theo tiêu điểm, thứ tự phản hồi và lối mở. Đối chiếu A26 và mẫu nợ hình để bổ sung ảnh.
- **Đã xong** Từ Truyện mở Cần xử lý, lọc trước phân trang, 18 loại và loại lạ, mở đích, ghi và Hoàn tác. Giữ tiêu điểm Nguồn, về tiêu đề khi Thử lại, tìm hàng khôi phục theo ID. Giữ trang đang yêu cầu khi ghi xong, chờ đọc trước khi báo rỗng. Kho bận hiện đủ hai câu. Việc thiếu giờ chỉ ẩn khi cả hai công cụ Timeline tắt. Hai màn mẫu mở thẳng `review-queue-sample`.
- **Payload** Đối chiếu nơi ghi và đọc đích ở N2, M4 và Tauri. Chỉ đếm chỗ gắn nhận diện được trong mảng neo cảnh. Wiki có thuộc tính và hồ sơ, mốc có dữ kiện, thuộc tính và lý do, lượt có mã và lý do mất cảnh. Dùng chung có mã và loại. Dịch loại đã biết, dùng câu chung cho loại lạ. Đích mất tên trống hiện «Đích không còn».
- **Chỗ lệch bản sao** A26. Theo phiếu, liên kết không số, bỏ lọc Quyển, Mọi tình trạng, hướng dẫn và hộp gắn lại. Cột cuối 144/192 thay 150/190 px theo token P-B81. [Ảnh](../../app/tests/screenshots/P-E10/) và [nợ hình](../phat-trien/no-hinh/P-E10.md).
- **Kiểm** `pnpm exec playwright test live-review -g 'keyboard source|busy retry|pending last|pending page|keyboard undo|missing targets|scene time'` trên Chromium hệ thống. Trước sửa 7 đỏ, ca tắt cả hai đạt. Sau sửa Playwright 72/72, Node 414/414. Đạt pnpm check, lint, format:check, build, Rust fmt, clippy, test (3.215 đạt, 7 bỏ qua), SQLite 2.428, hợp đồng 558 và mọi tools/check_*.py.
- **Còn mở** Người kiểm Windows, duyệt hình và CI trên #971.
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau hay đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn. Theo TL, nếu cần phân biệt hai đối tượng thiếu cùng loại thì tách phiếu lưu tên.

**Đóng phiếu (TL, 29/12):** PR #971 đã gộp vào `main` qua PR ghép #1072. Ô Người kiểm trên app Windows chuyển vào danh sách thử tay của chủ dự án; hình ở [nợ hình](../phat-trien/no-hinh/P-E10.md).
