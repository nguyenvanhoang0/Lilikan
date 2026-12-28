# P-B49 · Hành trình viết trên kho thật: Phiên và Cột mốc

- **Tạo lúc** 2026-12-25 15:50 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, màn Hành trình viết; phiếu nối Mục tiêu viết, Sản lượng (dự kiến).
- **Bản sửa của** Không có. Phiếu nối của [P-B72](P-B72-hanh-trinh-viet.md). Mười bốn lệnh `jour_*` đã có từ [P-B44](P-B44-lenh-tauri-hanh-trinh-viet.md), chưa màn nào gọi; chủ dự án đồng ý 25/12 15:37. Sửa 25/12 (TL) theo mô phỏng #886, chủ dự án đồng ý 21:22: bấm hàng phiên, cách tìm Doc của Truyện khác, giờ kết thúc, nhiều ghi chú, chỗ để chữ.

- **Làn** B · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #886 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — ([P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md) #911, [P-B72](P-B72-hanh-trinh-viet.md) #831, [P-B44](P-B44-lenh-tauri-hanh-trinh-viet.md), [P-B97](P-B97-xuat-markdown-that.md) #833 đã gộp); **Mở khóa** [P-E07](P-E07-noi-muc-tieu-viet.md)

## Mục lục đọc

**17 mục · khoảng 7.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B49`; không mở cả tệp. Đọc đủ 17/17 mục trước khi sửa, ghi "Đã đọc 17/17" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m08_journey/commands.rs` | dòng 1–165 | 1–165 | 450 |
| 2 | `crates/lilikan-core/src/modules/m08_journey/commands.rs` | dòng 165–345 | 165–345 | 561 |
| 3 | `crates/lilikan-core/src/modules/m08_journey/commands.rs` | dòng 345–520 | 345–520 | 584 |
| 4 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 1–200 | 1–200 | 599 |
| 5 | `app/src/lib/features/journey/journey.ts` | dòng 1–200 | 1–200 | 831 |
| 6 | `app/src/lib/features/journey/SessionList.svelte` | dòng 1–110 | 1–110 | 297 |
| 7 | `app/src/lib/features/journey/MilestoneList.svelte` | dòng 1–150 | 1–150 | 563 |
| 8 | `app/src/lib/features/journey/labels.ts` | dòng 1–93 | 1–93 | 350 |
| 9 | `src-tauri/src/journey.rs` | dòng 1–144 | 1–144 | 341 |
| 10 | `app/src/lib/features/library/StoryPage.svelte` | dòng 76–237 | 76–237 | 631 |
| 11 | `app/src/lib/bridge/app-commands.ts` | dòng 1–37 | 1–37 | 234 |
| 12 | `docs/phieu/P-B72-hanh-trinh-viet.md` | dòng 38–62 | 38–62 | 926 |
| 13 | `crates/lilikan-core/src/modules/m08_journey/mod.rs` | dòng 45–62 | 45–62 | 58 |
| 14 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 200–285 | 200–285 | 187 |
| 15 | `app/src/lib/features/journey/journey.ts` | dòng 200–320 | 200–320 | 500 |
| 16 | `app/src/lib/features/journey/MilestoneList.svelte` | dòng 150–320 | 150–320 | 397 |
| 17 | `app/src/lib/features/library/StoryPage.svelte` | dòng 325–350 | 325–350 | 53 |


## Mục tiêu

Trong app thật, ở trang «Mùa gió chướng», tác giả bấm «Hành trình viết»: thấy các phiên viết bảy ngày qua, mỗi phiên có giờ, Chương đã viết, số phút. Sang Cột mốc, tạo «Xong Quyển 1», ghim, ẩn rồi Hoàn tác. Mở lại app, cột mốc còn nguyên. Truyện chưa có phiên nào vẫn tạo được cột mốc.

## Phạm vi sửa

`app/src/lib/features/journey/` (`register.ts` mới, thành phần nối, `JourneyPage.svelte`, `SessionList.svelte`, `MilestoneList.svelte`, `labels.ts`, `journey.ts`, `vi.json`), `app/src/lib/features/library/StoryPage.svelte` (một nút, địa chỉ qua prop), `app/src/app/App.svelte`, `app/src/lib/bridge/`, cầu mẫu, `app/src/lib/i18n/vi.json` (chỉ khóa của nút ở trang Truyện), `app/tests/`. Không đổi Rust, không lệnh mới.

[P-E02](P-E02-tao-quyen-va-doi-chuong-that.md), [P-E04](P-E04-noi-bo-cong-cu.md) cũng sửa `StoryPage.svelte`, `App.svelte`; bên gộp sau lấy `main`.

## Hợp đồng

- **Mở màn:** nút «Hành trình viết» ở đầu trang Truyện, mở `#/p/journey?story=<ID>`. Quay lại về trang Truyện. Thiếu hoặc sai `story` thì câu không tìm thấy và nút về Thư viện.
- **Chỉ hiện hai mục Phiên và Cột mốc.** Tiến độ (chờ [P-B55](P-B55-lenh-tauri-tien-do.md)) và Sản lượng (lõi chưa trả số tiếng theo ngày) không hiện trong app thật, kèm mọi con số lấy từ hai phần đó. Bản mẫu giữ đủ bốn mục.
- **Phiên:** một lượt `jour_session_list` cho khoảng ngày đang chọn với bộ lọc `All`, rồi lọc trên màn: Truyện này, từng Quyển, Bản thảo độc lập, Tất cả. Ngày là ngày địa phương lúc mở màn; qua nửa đêm khi màn đang mở thì tính lại khi quay lại cửa sổ.
- **Tên tài liệu và Quyển** của Truyện này lấy từ `lib_chapter_list`, `lib_draft_list`; tài liệu của Truyện khác lấy bằng `lib_doc_place_get`, chỉ cho phiên đang hiện, nhớ lại theo Doc. Lệnh này đòi `context_id` mà phiên chỉ có `scope_id`: lấy từ `lib_story_get` (nhớ theo Truyện), bản thảo độc lập lấy `library_context_id` ở `lib_shelf_list`. `lib_draft_list` đọc từng Quyển và phần ngoài Quyển. Không đọc được thì «Tài liệu không còn trong kho». Tên tài liệu là **chữ thường, không bấm được**: lõi chỉ trả phiên bản, app chưa có chỗ mở mốc cũ, mở bản hiện tại thì dễ hiểu nhầm (ghi Chỗ lệch). `available = false` thì hiện câu của P-B72.
- **Số đo:** phút lấy từ `active_ms`; trống thì «Chưa đo», không ghi 0. Giờ phiên ghi `dd/MM · HH:mm–HH:mm`, qua nửa đêm thì kèm ngày kết thúc; `end_estimated` thì giờ kết thúc có dấu `~`. `sessionTime` hiện chỉ in giờ bắt đầu, sửa ở phiếu này. Không hiện số tiếng của phiên. Các khoảng tắt ghi hoạt động chưa có lệnh đọc: không vẽ.
- **Ghi chú phiên:** đọc `jour_note_list` chỉ cho phiên đang hiện có `note_count > 0`. Chỉ xem, như P-B72; nhiều ghi chú thì mỗi ghi chú một dòng.
- **Cột mốc:** `jour_milestone_list` (Cá nhân và Truyện), `jour_pin_list`. Tạo, đổi tên, ẩn, hiện lại, ghim, bỏ ghim theo P-B72; `op_id` mới cho mỗi thao tác, gửi lại vì hết hạn chờ dùng cùng `op_id`. Ẩn, ghim có Hoàn tác. **Tạo không có Hoàn tác** vì lõi chưa có lệnh gỡ: thông báo mời Ẩn (ghi Chỗ lệch). Chờ lõi trả lời rồi mới báo. Bản mẫu P-B72 giữ Hoàn tác khi tạo; khác biệt đi qua prop.
- **Câu «Chưa có phiên được ghi.»** chỉ ở mục Phiên; Cột mốc của Truyện chưa có phiên vẫn có nút «Tạo cột mốc…» (chủ dự án chốt 25/12). Chọn một Quyển vẫn hiện cột mốc của cả Truyện.
- **Hộp Mục tiêu viết** chưa nối: nút mở hộp không hiện.
- **Hành trình viết tắt:** xem được lịch sử đã có, lệnh ghi mờ kèm `loi.module.off` (khóa `jour.goal` ở phạm vi Thư viện, đọc bằng `cfg_scope_get` của [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md); tình huống `off` của bản mẫu đang giấu lịch sử, sửa); không nói lịch sử đã mất. Nhật ký không mở được (nhật ký hỏng không chặn luồng viết): câu lỗi riêng và Thử lại, trang Truyện không ảnh hưởng.
- Màn lấy lệnh qua `appCommands()`; đăng ký `journey` với `place: "page"`; bản mẫu thành `journey-sample`, `journey-goal-sample`, ca của P-B72 chỉ đổi đường dẫn, riêng ca «chưa có phiên» đổi theo Hợp đồng.

## Miền hỗ trợ

- Trong miền: 500 phiên trong một kỳ, 200 cột mốc; cửa sổ từ 840 px; Telex, VNI; MHT-04, MHT-05, MHT-06.
- Ngoài miền: khoảng ngày tự chọn; sửa, xóa phiên; hai cửa sổ cùng sửa cột mốc.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu trên cầu mẫu
- [x] Phiên: đọc, lọc, tên tài liệu
- [x] Cột mốc: đọc, ghi, ghim
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu, kiểm thân yêu cầu gửi đi; tải lại trang giữa các bước.
- [x] Phiên qua nửa đêm; `active_ms` trống; Doc đã xóa; Doc của Truyện khác khi chọn Tất cả.
- [x] 500 phiên: một lượt `jour_session_list`; số lượt `lib_doc_place_get` không vượt số Doc khác nhau đang hiện, số lượt `lib_story_get` không vượt số Truyện khác đang hiện.
- [x] Hết hạn chờ khi tạo cột mốc rồi gửi lại: một cột mốc.
- [x] Ẩn cột mốc đang ghim rồi Hoàn tác: còn ghim, đúng thứ tự.
- [x] Hành trình viết tắt; nhật ký không mở được; kho chỉ đọc; Truyện chưa có phiên.
- [x] Trong app thật không có nút, tab nào bấm mà không làm gì.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
  - Hà duyệt vòng 2 Đạt trên `8d3b43fb`, CI 8/8; gộp #939 ngày 26/12 theo lệnh chủ dự án 22:41.
- [ ] **Người kiểm:** viết vài phút trên Windows, rời Studio, mở Hành trình viết thấy phiên vừa rồi. (chờ người kiểm)

## Không làm

Mục tiêu viết ([P-M75](P-M75-luu-tru-va-ghim-muc-tieu.md), tên lệnh đã có, phiếu nối sau); Sản lượng, Tiến độ; ghi chú phiên từ màn này; tùy chọn nhật ký.

## Bàn giao

- **Đã đọc 6/6 mục bước + 17/17 mục phiếu** trên nhánh PR. Đọc thêm báo cáo và quyết định trên #939, phần ánh xạ lỗi trong bridge/gen/commands.ts và loi.toml để phân biệt lỗi IPC, shell/toast.ts để đóng đúng thông báo, sample.ts để kiểm vòng đời dữ liệu thử và Bàn giao cũ để cập nhật.
- **Đã xong** Trang Truyện mở Phiên và Cột mốc trên kho thật. Giữ 24 phiên mỗi lô theo lib.page_size. Lọc theo ngày đã ghi, hiển thị hai đầu phiên cùng múi giờ. Giữ yêu cầu và op_id khi mất phản hồi, chặn ghi tiếp trong lúc chờ. Rời trang đóng đúng thông báo Hoàn tác của trang.
- **Chỗ lệch bản sao** A26 `1798123671-83e7`. Giữ đầu trang, bộ lọc, hàng ba cột và form P-B72 (464 thay 460 px theo token). Theo phiếu, chỉ hai mục, về Truyện, tên tài liệu không mở mốc, thêm giờ kết thúc và các dòng ghi chú. Không vẽ khoảng tắt, số tiếng hay Hoàn tác tạo. Có danh sách ẩn. [Ảnh](../../app/tests/fixtures/p-b49/) và [nợ hình](../phat-trien/no-hinh/P-B49.md).
- **Kiểm** Từ app, `playwright test live-journey --fully-parallel -g 'lost reply|validation rejection|leaving the journal|display zone|500 sessions'` (máy này thêm `-c /tmp/pw.cjs` để dùng Chromium hệ thống). Tại 6556a9b4 đỏ A thiếu Thử lại, B Hoàn tác không gửi lệnh, C sai ngày. Ba ca kề bên xanh, gồm Doc đã xóa giữa hàng 24–25. Sau sửa đạt 6/6. SQLite, hợp đồng, tools/check_*.py, pnpm check, lint, format:check, 371 ca Node và 39 ca Playwright đạt.
- **Còn mở** Máy thiếu cargo nên ba lệnh Rust không chạy được. Xem CI trên PR. Chờ người kiểm Windows.
- **Tiêu hao** Hai phiên. Không có số liệu hạn mức 5 giờ trước → sau hay đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không có.
