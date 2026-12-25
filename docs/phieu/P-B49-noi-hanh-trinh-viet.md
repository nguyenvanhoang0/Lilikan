# P-B49 · Hành trình viết trên kho thật: Phiên và Cột mốc

- **Tạo lúc** 2026-12-25 15:50 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, màn Hành trình viết; phiếu nối Mục tiêu viết, Sản lượng (dự kiến).
- **Bản sửa của** Không có. Phiếu nối của [P-B72](P-B72-hanh-trinh-viet.md). Mười bốn lệnh `jour_*` đã có từ [P-B44](P-B44-lenh-tauri-hanh-trinh-viet.md), chưa màn nào gọi; chủ dự án đồng ý 25/12 15:37.

- **Làn** B · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B72](P-B72-hanh-trinh-viet.md) #831, [P-B44](P-B44-lenh-tauri-hanh-trinh-viet.md), [P-B97](P-B97-xuat-markdown-that.md) #833 đã gộp); **Mở khóa** phiếu nối Mục tiêu viết (dự kiến)

## Mục lục đọc

**12 mục · khoảng 6.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B49`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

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
| 10 | `app/src/lib/features/library/StoryPage.svelte` | dòng 63–190 | 63–190 | 527 |
| 11 | `app/src/lib/bridge/app-commands.ts` | dòng 1–32 | 1–32 | 189 |
| 12 | `docs/phieu/P-B72-hanh-trinh-viet.md` | dòng 38–62 | 38–62 | 926 |


## Mục tiêu

Trong app thật, ở trang «Mùa gió chướng», tác giả bấm «Hành trình viết»: thấy các phiên viết bảy ngày qua, mỗi phiên có giờ, Chương đã viết, số phút. Sang Cột mốc, tạo «Xong Quyển 1», ghim, ẩn rồi Hoàn tác. Mở lại app, cột mốc còn nguyên. Truyện chưa có phiên nào vẫn tạo được cột mốc.

## Phạm vi sửa

`app/src/lib/features/journey/` (`register.ts` mới, thành phần nối, `JourneyPage.svelte`), `app/src/lib/features/library/StoryPage.svelte` (một nút, địa chỉ qua prop), `app/src/app/App.svelte`, `app/src/lib/bridge/`, cầu mẫu, `app/src/lib/i18n/vi.json`, `app/tests/`. Không đổi Rust, không lệnh mới.

[P-E02](P-E02-tao-quyen-va-doi-chuong-that.md), [P-E04](P-E04-noi-bo-cong-cu.md) cũng sửa `StoryPage.svelte`, `App.svelte`; bên gộp sau lấy `main`.

## Hợp đồng

- **Mở màn:** nút «Hành trình viết» ở đầu trang Truyện, mở `#/p/journey?story=<ID>`. Quay lại về trang Truyện. Thiếu hoặc sai `story` thì câu không tìm thấy và nút về Thư viện.
- **Chỉ hiện hai mục Phiên và Cột mốc.** Tiến độ (chờ [P-B55](P-B55-lenh-tauri-tien-do.md)) và Sản lượng (lõi chưa trả số tiếng theo ngày) không hiện trong app thật, kèm mọi con số lấy từ hai phần đó. Bản mẫu giữ đủ bốn mục.
- **Phiên:** một lượt `jour_session_list` cho khoảng ngày đang chọn với bộ lọc `All`, rồi lọc trên màn: Truyện này, từng Quyển, Bản thảo độc lập, Tất cả. Ngày là ngày địa phương lúc mở màn; qua nửa đêm khi màn đang mở thì tính lại khi quay lại cửa sổ.
- **Tên tài liệu và Quyển** của Truyện này lấy từ `lib_chapter_list`, `lib_draft_list`; tài liệu của Truyện khác lấy bằng `lib_doc_place_get`, chỉ cho phiên đang hiện, nhớ lại theo Doc. Không đọc được thì «Tài liệu không còn trong kho». `available = false` thì hiện câu của P-B72, không có nút mở.
- **Số đo:** phút lấy từ `active_ms`; trống thì «Chưa đo», không ghi 0. Khi `end_estimated` thì giờ kết thúc có dấu ước chừng. Không hiện số tiếng của phiên. Các khoảng tắt ghi hoạt động chưa có lệnh đọc: không vẽ.
- **Ghi chú phiên:** đọc `jour_note_list` chỉ cho phiên đang hiện có `note_count > 0`. Chỉ xem, như P-B72.
- **Cột mốc:** `jour_milestone_list` (Cá nhân và Truyện), `jour_pin_list`. Tạo, đổi tên, ẩn, hiện lại, ghim, bỏ ghim theo P-B72; `op_id` mới cho mỗi thao tác, gửi lại vì hết hạn chờ dùng cùng `op_id`. Ẩn, ghim có Hoàn tác. **Tạo không có Hoàn tác** vì lõi chưa có lệnh gỡ: thông báo mời Ẩn (ghi Chỗ lệch).
- **Câu «Chưa có phiên được ghi.»** chỉ ở mục Phiên; Cột mốc của Truyện chưa có phiên vẫn có nút «Tạo cột mốc…» (chủ dự án chốt 25/12). Chọn một Quyển vẫn hiện cột mốc của cả Truyện.
- **Hộp Mục tiêu viết** chưa nối: nút mở hộp không hiện.
- **Hành trình viết tắt:** xem được lịch sử đã có, lệnh ghi mờ kèm `loi.module.off`; không nói lịch sử đã mất. Nhật ký không mở được (nhật ký hỏng không chặn luồng viết): câu lỗi riêng và Thử lại, trang Truyện không ảnh hưởng.
- Màn lấy lệnh qua `appCommands()`; bản mẫu thành `journey-sample`, `journey-goal-sample`, ca của P-B72 chỉ đổi đường dẫn, riêng ca «chưa có phiên» đổi theo Hợp đồng.

## Miền hỗ trợ

- Trong miền: 500 phiên trong một kỳ, 200 cột mốc; cửa sổ từ 840 px; Telex, VNI; MHT-04, MHT-05, MHT-06.
- Ngoài miền: khoảng ngày tự chọn; sửa, xóa phiên; hai cửa sổ cùng sửa cột mốc.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu trên cầu mẫu
- [ ] Phiên: đọc, lọc, tên tài liệu
- [ ] Cột mốc: đọc, ghi, ghim
- [ ] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu, kiểm thân yêu cầu gửi đi; tải lại trang giữa các bước.
- [ ] Phiên qua nửa đêm; `active_ms` trống; Doc đã xóa; Doc của Truyện khác khi chọn Tất cả.
- [ ] 500 phiên: một lượt `jour_session_list`; số lượt `lib_doc_place_get` không vượt số Doc khác nhau đang hiện.
- [ ] Hết hạn chờ khi tạo cột mốc rồi gửi lại: một cột mốc.
- [ ] Ẩn cột mốc đang ghim rồi Hoàn tác: còn ghim, đúng thứ tự.
- [ ] Hành trình viết tắt; nhật ký không mở được; kho chỉ đọc; Truyện chưa có phiên.
- [ ] Trong app thật không có nút, tab nào bấm mà không làm gì.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** viết vài phút trên Windows, rời Studio, mở Hành trình viết thấy phiên vừa rồi.

## Không làm

Mục tiêu viết ([P-M75](P-M75-luu-tru-va-ghim-muc-tieu.md), tên lệnh đã có, phiếu nối sau); Sản lượng, Tiến độ; ghi chú phiên từ màn này; tùy chọn nhật ký.

## Bàn giao
