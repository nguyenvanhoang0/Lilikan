# P-E09 · Trang Tiến độ và Ghi lần đăng trên kho thật

- **Tạo lúc** 2026-12-26 18:32 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, đóng cửa sổ; Tiến độ của Truyện đang đăng.
- **Bản sửa của** Không có. Phiếu nối của [P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md). Màn mẫu và mười lệnh `pub_*` đã có, app thật chưa có lối vào. Chủ dự án đồng ý viết 26/12 18:24.

- **Làn** B · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md), [P-B55](P-B55-lenh-tauri-tien-do.md), [P-M62](P-M62-thu-hoi-moc-khong-dich.md), [P-M80](P-M80-lan-dang-ghi-sau-la-moi-nhat.md), [P-B97](P-B97-xuat-markdown-that.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**15 mục · khoảng 5.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E09`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/progress/progress.ts` | dòng 1–150 | 1–150 | 640 |
| 2 | `app/src/lib/features/progress/progress.ts` | dòng 208–300 | 208–300 | 384 |
| 3 | `app/src/lib/features/progress/ProgressPage.svelte` | dòng 56–140 | 56–140 | 317 |
| 4 | `app/src/lib/features/progress/ProgressPage.svelte` | dòng 434–520 | 434–520 | 379 |
| 5 | `app/src/lib/features/progress/RecordDialog.svelte` | dòng 18–140 | 18–140 | 420 |
| 6 | `app/src/lib/features/progress/sample.ts` | dòng 1–60 | 1–60 | 232 |
| 7 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 39–118 | 39–118 | 494 |
| 8 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 177–283 | 177–283 | 584 |
| 9 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 150–242 | 150–242 | 349 |
| 10 | `crates/lilikan-core/src/foundation/n2_library/chapter_stages.rs` | dòng 42–109 | 42–109 | 256 |
| 11 | `app/src/lib/bridge/app-commands.ts` | dòng 1–37 | 1–37 | 234 |
| 12 | `app/src/lib/features/transfer/register.ts` | dòng 1–13 | 1–13 | 40 |
| 13 | `app/src/lib/workspace/writing-session.ts` | dòng 95–163 | 95–163 | 390 |
| 14 | `app/src/app/App.svelte` | dòng 1195–1231 | 1195–1231 | 94 |
| 15 | `app/src/lib/features/library/StoryPage.svelte` | dòng 33–123 | 33–123 | 366 |

## Mục tiêu

Truyện đăng kỳ «Mùa gió chướng» chưa ghi nơi đăng nào. Tác giả mở Tiến độ từ trang Truyện, thêm nơi đăng «Blog cá nhân», ghi Chương 1 đã đăng hôm qua kèm liên kết, xác nhận Chương 2 sẵn sàng đăng, rồi đóng app ngay khi thông báo còn hiện. Mở lại: Chương 1 «Đã đăng» đúng ngày, Chương 2 nằm ở Kho sẵn sàng.

## Phạm vi sửa

`app/src/lib/features/progress/` (`register.ts` mới, thành phần nối, kiểu và hộp), `app/src/lib/features/library/StoryPage.svelte` (chỗ đặt liên kết), `app/src/app/App.svelte`, `app/src/lib/shell/registry.ts` (một trường tùy chọn), `app/src/lib/workspace/` (cổng đóng), `app/src/lib/bridge/`, cầu mẫu, `app/src/lib/i18n/vi.json`, `app/tests/`; `crates/lilikan-core/src/modules/m09_pub/` (một ca dùng đọc, một lệnh) và bộ thử; `crates/lilikan-core/src/foundation/n2_library/`, `crates/lilikan-core/src/foundation/n4_versions/`, `crates/lilikan-core/src/foundation/n3_editor/`: chỉ nới phạm vi hàm đọc có sẵn hoặc thêm hàm đọc; `src-tauri/src/` cho lệnh đó và bộ thử; kiểu TS; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: **chỉ** dòng lệnh ghi ở Hợp đồng (phiếu cho phép). Không migration.

## Thiết kế

`docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html`, mục 1. Khung tạm: phần hình đã dựng ở [P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md); liên kết ở trang Truyện và hộp thêm nơi đăng không có trong bản sao, ghi Chỗ lệch.

## Bất biến

1. **Không mất lần ghi.** Việc đã hiện trên màn hoặc tới được lõi, hoặc tác giả được báo là chưa ghi. Rời màn, đổi kho, đóng cửa sổ đều gửi việc đang chờ trước.
2. **Không ghi hai lần.** Mỗi việc một `op_id` tạo lúc bấm; gửi lại dùng đúng `op_id` đó (MHT-06).
3. **Nhãn trên màn khớp lõi.** Đọc lại sau khi ghi không được đổi nhãn vừa hiện. Hai lần đăng cùng ngày thì lần **ghi sau** là mới nhất ([P-M80](P-M80-lan-dang-ghi-sau-la-moi-nhat.md)).
4. **Chỉ ghi điều lõi nhận.** Không có nút nào chắc chắn bị từ chối.

## Hợp đồng

**Lệnh đọc mới** `pub_story_progress_get`, `query`, bước 7, mô tả «Mọi dữ liệu của trang Tiến độ một Truyện trong một lượt đọc; Đăng kỳ tắt vẫn đọc được, kèm enabled = false (dùng: E09, TL 26/12)». `Req { context_id }`, ngữ cảnh chính.

- `Res { enabled, story_title, language_tag, volumes, chapters, targets, readiness, untargeted, records }`, một giao dịch, số câu SQL không theo số Chương.
- `language_tag`: ngôn ngữ mặc định của Truyện như lúc tạo Chương (`default_doc_language`).
- `chapters` theo thứ tự kể, cùng tập với `lib_chapter_list`: `{ chapter_id, chapter_no, title, volume_id, doc_id, stage, revisions }`. `stage` là mốc cao nhất trong `planned`, `writing`, `draft_done`, `edited`; chưa xác nhận mốc nào thì trống.
- `revisions: [{ revision_id, version_no, pickable }]` của Doc chính, khi Doc đó thuộc `language_tag`. `pickable = true`: bản ghi nội dung mới nhất của từng phiên bản đang dùng, xếp theo số phiên bản, **bản mới nhất của phiên bản chính đứng cuối**. `pickable = false`: bản mà lần đăng hay mốc đang trỏ tới, đứng trước, để màn ghi được «Bản v1» dù đã viết tiếp. Doc chưa viết gì: danh sách trống.
- `targets: [{ target_id, name, is_default }]` theo lúc tạo.
- `readiness`: mốc Sẵn sàng đăng hiện hành có đích, **chỉ khi** Chương đang nằm ở `backlog` hoặc `pending_updates` của đích đó. Dùng chung câu lệnh với `summarize_progress`, có một ca so hai kết quả.
- `untargeted`: mốc `ready`, `published` hiện hành không có đích; `published` chỉ trả khi Chương chưa có lần đăng nào ở ngôn ngữ này.
- `records`: mọi loại lần đăng, mọi ngôn ngữ, cũ trước mới sau theo **cùng thứ tự** `ORDERED_PUBLICATIONS`, thêm `local_day` (số ngày theo múi giờ của lần ghi). Lần đăng nhiều bản thì `revision_id` là bản của Doc chính.

**Màn**

- `newestFirst` xếp theo `local_day`, rồi thứ tự trong mảng (sau đứng trước). Lần vừa ghi được thêm cuối mảng với `local_day` tính tại máy. Bản mẫu và ca của P-B73 cập nhật theo luật này.
- `stage` trống được: hiện «Chưa có nhãn» theo câu có sẵn. Chưa có thiết lập bật nhãn, nên app thật truyền đủ sáu nhãn.
- Ô chọn bản chỉ liệt kê bản `pickable`; `versionNo` tra trên cả danh sách.
- **Đích khi ghi lần đăng:** lõi chỉ nhận đích mặc định. Hộp Ghi lần đăng chỉ cho chọn đích mặc định; mốc Sẵn sàng ở đích khác thì nút Ghi mờ, kèm câu nêu tên đích mặc định. Xác nhận Sẵn sàng cũng chỉ cho chọn nơi mặc định. Vẫn thu hồi được mốc cũ ở mọi nơi (quyết định TL 28/12).
- **Đăng lại sau khi gỡ:** app chưa có lệnh ghi gỡ, dữ liệu gỡ chỉ có từ gói. Màn thật luôn ghi `publish`, không hiện trước là «Đăng lại».
- **Chưa có nơi đăng:** thay cho nút mờ, trang có dải «Truyện chưa có nơi đăng» và nút «Thêm nơi đăng» mở hộp một ô tên, gọi `pub_target_create`; nơi đầu tiên tự thành mặc định. Lưu lỗi thì hộp ở lại, giữ tên và `op_id`. Khi chưa rõ kết quả, khóa ô tên và Thử lại bằng đúng `op_id` đó.
- **Ánh xạ việc ghi:** `record` → `pub_record_add` (kèm `tz_offset_min` của ngày được chọn, `doc_id` của Chương), `bind` → `pub_record_bind`, `confirm` → `pub_readiness_confirm`, `revoke` → `pub_readiness_revoke`, `revoke_untargeted` → `lib_progress_revoke`. ID của `record`, `confirm` là `op_id`.
- **Hàng gửi:** các việc gửi nối nhau theo thứ tự bấm. Hết hạn chờ hoặc lỗi có `retry`: gửi lại một lần cùng `op_id`; vẫn lỗi thì bỏ việc khỏi màn, đọc lại, hiện câu lỗi kèm nút Thử lại giữ `op_id`. Lỗi không thử lại được thì báo và đọc lại. Xong mỗi việc thì đọc lại tại chỗ, giữ trang, bộ lọc, chỗ cuộn.
- **Đóng cửa sổ:** `workspace/` có thêm một chỗ đăng ký việc phải chờ trước khi đóng, gọi cùng chỗ với `sendPendingMarks`. Màn đăng ký hàm gửi hết việc đang chờ. Gửi lỗi thì **không** đóng, về Tiến độ và hiện lỗi; lần đóng kế tiếp thì cho đóng. `pagehide` giữ làm dự phòng.
- Đổi kho khi việc còn chờ: gửi vào kho **cũ** rồi mới đổi; không bao giờ gửi vào kho mới.

**Lối vào**

- `register.ts` đăng ký `id: "progress"`, `place: "story"`; tuyến `#/p/progress?story=<story_id>`. Thiếu hay sai `story` thì về Thư viện.
- `App.svelte` truyền cho `StoryPage` các liên kết từ `realFeatureViews("story")`. `FeatureView` có thêm `feature?`: khóa tính năng, tắt ở Truyện đó thì không có liên kết; Tiến độ dùng `lib.pub`. [P-E10](P-E10-noi-man-can-xu-ly.md) dùng cùng cơ chế, bên gộp sau lấy `main`.
- Mở thẳng tuyến khi `lib.pub` tắt: trang ở tình huống `off` của P-B73. Lỗi `module.off` lúc ghi (tắt riêng ở một Quyển) hiện câu có sẵn.
- Bản mẫu còn xem được với ID `progress-sample`; ca của P-B73 chỉ đổi đường dẫn.

## Miền hỗ trợ

- Trong miền: 3.000 Chương, 5.000 lần đăng; cửa sổ từ 840 px; Telex, VNI; MHT-04, MHT-05, MHT-06.
- Ngoài miền: nhánh phụ; ghi lần gỡ, sửa hay xóa lần đăng; app bị tắt cứng khi thông báo còn hiện (mất nhiều nhất việc cuối).

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch: luồng gửi, đóng cửa sổ, đổi kho)
- [x] Lệnh đọc và bộ thử
- [x] Ca đỏ của giao diện trên cầu mẫu
- [x] Nối màn, hàng gửi, cổng đóng, lối vào
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu, kiểm cả thân yêu cầu gửi đi; tải lại trang giữa các bước.
- [x] Lõi: Chương không có Doc, Doc trống, Doc chính khác ngôn ngữ, Chương ở Lưu trữ; hai lần đăng cùng ngày; đăng rồi viết tiếp thì bản cũ vẫn có số; `readiness` khớp `summarize_progress`.
- [x] Ghi hai lần đăng cùng ngày: hàng trên cùng trước và sau khi đọc lại là một.
- [x] Hoàn tác khi thông báo còn hiện: không có lệnh nào được gửi.
- [x] Hết hạn chờ khi lõi **đã** ghi, gửi lại: một lần đăng.
- [x] Đóng cửa sổ khi còn hai việc: cả hai tới lõi, đúng thứ tự, rồi mới đóng. Gửi lỗi: cửa sổ ở lại.
- [x] Rời màn, đổi Truyện, đổi kho khi còn việc chờ: ghi vào đúng Truyện, đúng kho.
- [x] Hai nơi đăng (dữ liệu nhập từ gói): không ghi lần đăng hay xác nhận Sẵn sàng ở nơi không mặc định từ giao diện. Vẫn thu hồi được mốc cũ ở đó.
- [x] Kho chỉ đọc: xem được, mọi nút ghi mờ, kể cả «Thêm nơi đăng».
- [x] 3.000 Chương: ghi số đo lượt đọc ở Bàn giao; số câu SQL như khi có 5 Chương.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py`, `pnpm` (lint, check, build), Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** trên app Windows, ghi một lần đăng rồi đóng app ngay, mở lại. (chờ người kiểm)

## Không làm

Lịch đăng; đổi tên, đổi mặc định, xóa nơi đăng; nhãn Chương ở trang Truyện và trang Quyển (phiếu nối Gom và nhãn, dự kiến); mở hộp Ghi lần đăng từ Soạn thảo.

## Bàn giao

**Đã đọc 6/6 mục bước + 15/15 mục phiếu**. Các bước trước đã đọc 12/12 mục bắt đầu, 5/5 tiếp tục, Rust và TypeScript mỗi phần 1/1. Đọc thêm A26 mục 1 và README thiết kế để so bố cục, mẫu nợ hình, latest.rs và relocation.rs để giữ quy tắc bản lưu, bộ thử N2 để đếm SQL và rename.spec.js để kiểm hàng Chương.

**Đã xong** Truyện mở Tiến độ theo lib.pub, đọc trong một giao dịch. Chỉ ghi và xác nhận ở đích mặc định. Bản đang đăng ở đó không thể xác nhận lại. Vẫn thu hồi được mốc cũ. Không gắn bản khác ngôn ngữ.

1. Hộp đang lưu giữ tên và ID. Chưa rõ kết quả thì khóa tên. Chỉ đọc lại khi việc ghi đã thành công mà tải lỗi.
2. Chưa rõ A thì giữ ID A, nêu B chưa gửi, chặn đổi Truyện và kho. Đối chiếu đúng mốc hoặc lần đăng sau xung đột. Đọc lại có hạn chờ. Ghi lỗi thì đóng lần đầu ở lại, lần hai cho đóng.

**Nối `main` sau #1072 (Quyết định TL 28/12 22:45 UTC)** Bỏ cách tính liên kết riêng ở `StoryPage.svelte` và `App.svelte`, dùng `storyLinks` của P-E10; `registry.ts` giữ một trường `feature`. Cần xử lý `order` 30, Tiến độ 40. Ba ca `TL ·` trong `story-progress.spec.js`: thứ tự liên kết, `lib.pub` tắt, đọc công cụ lỗi. Cả ba đỏ khi trả `order` về 30 hoặc bỏ điều kiện lọc ở `App.svelte`. Sửa thêm một dòng ở `App.svelte`: tải lại tại trang Truyện từng đọc công cụ trước khi kho mở, kho chưa có nơi lưu thì mất liên kết Tiến độ; ca «tải lại ở trang Truyện» đỏ trên mã cũ.

**Kiểm** Trong app, `pnpm exec playwright test tests/story-progress.spec.js -g 'R1 ·|R2 ·'` trên mã cũ mất hộp khi Escape và ×, hai ca giữ đọc quá 18 giây chưa đóng. Sau sửa, 54/54 ca hai màn đạt qua các lượt. Rust fmt, Clippy, cargo test, SQLite, hợp đồng, tools/check_*.py, pnpm check, lint, format:check, build và Node đạt qua các lượt. Debug 5 và 3.000 Chương cùng 84 SELECT, 24 ms và 5,49 s.

**Chỗ lệch bản sao** A26 mục 1. Thêm lối vào cạnh Hành trình, hộp thêm nơi đăng và tên việc chờ theo phiếu. Hai dải dưới tab, nút sát phải. [Nợ hình](../phat-trien/no-hinh/P-E09.md).

**Còn mở** Người kiểm Windows, hai kho vật lý và đối chiếu các chủ đề còn lại.

**Tiêu hao** 4 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án** Không có thêm.
