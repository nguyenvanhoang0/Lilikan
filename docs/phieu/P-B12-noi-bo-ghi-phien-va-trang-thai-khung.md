# P-B12 · Nối bộ ghi phiên và trạng thái khung qua adapter

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md) · **Mở khóa** —

## Mục tiêu

Bộ ghi phiên (nhật ký) nhận tín hiệu gõ và đổi Doc từ luồng viết thật, kể cả khi tắt Hành trình viết (M8); trạng thái khung (`local_panes`) được ghi để Viết tiếp cấp không gian có đường dự phòng đúng 09; SD-02 phân biệt được điểm lấy từ khung dự phòng. Tách từ P-B10 ngày 07/12 sau duyệt vòng 1 PR #81 (câu hỏi B10-Q1, B10-Q2 và phần dự phòng của B10-Q7), vì cần sửa `src-tauri/` và N3, ngoài làn giao diện của P-B10.

## Quyết định 07/12 sau duyệt vòng 1 (PR #86)

- **Thu hẹp:** quãng viết, cụm gõ và số đếm cần tín hiệu thao tác của editor, chuyển sang [P-B14](P-B14-tin-hieu-thao-tac-editor-cho-nhat-ky.md) (C1, B12-Q2/Q3). P-B12 **không ghi quãng và dòng đếm suy từ sự kiện lưu**; chỉ ghi phiên (sử dụng, viết) và khoảng chưa đo. Nghiệm thu 1 đọc là "phiên và khoảng chưa đo đúng, kể cả khi M8 tắt; không có quãng hay dòng đếm".
- **Mở kho:** gửi `observe_recording_setting` cho mọi phạm vi đang tắt ghi ngay tại mốc mở kho (C2, Bàn giao P-C03; 17 §6.6 bất biến 3).
- **Ranh giới đồng hồ và ngủ máy (C3, C03-1):** adapter gửi `tick` mỗi `[phien] nhip_quan_sat`; giữa hai tick liên tiếp, nếu `|ΔUTC − Δđơn điệu|` vượt `[phien] lech_ranh_gioi` thì gửi tín hiệu ranh giới (khép phiên tại mốc hoạt động cuối đã biết, phiên mới từ hoạt động sau; mục này đã được thay ở khối vòng 2). Khoảng chưa đo vẫn tính theo đồng hồ đơn điệu như cũ.
- **Doc dự phòng (C4):** khi điểm đã lưu gặp `notfound.archived` hoặc `notfound.object`, N3 tra Doc dự phòng ở khung chính trước khi trả rỗng, giữ mã lý do của điểm (A09-Q2); lỗi khác giữ nguyên.
- **Phạm vi sửa (B12-Q6):** chấp nhận thêm ghi `local_panes` và `Editor::doc_scope` trong N3, `sample-commands.ts`, và khai `chrono` ở workspace.

## Quyết định 07/12 sau duyệt vòng 2 (PR #86)

- **Phiên viết sang P-B14 (B12-Q7):** phiên viết cũng xác định từ thao tác soạn thảo (17 §6.6) và API N6 gắn việc mở phiên viết với ghi dòng đếm, nên chuyển cùng quãng và dòng đếm sang P-B14. Câu "chỉ ghi phiên (sử dụng, viết)" ở khối vòng 1 sửa thành: P-B12 ghi **phiên sử dụng, khoảng chưa đo và ranh giới**; không ghi phiên viết, quãng hay dòng đếm; không sửa N6. Nghiệm thu 1 đọc là "phiên sử dụng và khoảng chưa đo đúng, kể cả khi M8 tắt".
- **C3, thiết kế lại (thay mục Ranh giới ở khối vòng 1):** đồng hồ đơn điệu của Windows (QPC) chạy cả lúc ngủ, nên chỉ so ΔUTC với Δđơn điệu không phát hiện được ngủ máy. Giữa hai tick liên tiếp, adapter gửi tín hiệu ranh giới khi:
  - (a) `|ΔUTC − Δđơn điệu|` > `[phien] lech_ranh_gioi` → lý do `clock_changed`;
  - (b) `Δđơn điệu` > `nhip_quan_sat + lech_ranh_gioi` (luồng tick không chạy: ngủ máy hoặc tiến trình bị treo) → lý do `sleep`.
  Ranh giới khép phiên tại **mốc hoạt động cuối đã biết** (17 §6.6), phiên mới mở từ hoạt động sau; tick chỉ dùng để phát hiện ranh giới, không phải mốc hoạt động (sửa câu chữ 07/12 sau duyệt vòng 3: bản trước ghi nhầm "mốc quan sát hợp lệ cuối"). Khoảng chưa đo vẫn tính theo đồng hồ đơn điệu. Máy quá tải làm tick trễ quá ngưỡng có thể tạo ranh giới thừa; chấp nhận trong khi tham số ở trạng thái thử. Đây cũng là câu trả lời B12-Q8.
- **C5:** lượt gửi lại cùng `op_id` không phải hoạt động mới; adapter nhớ `op_id` đã báo nhật ký và không báo lại.
- **B12-Q9:** giữ cách adapter ghép các lệnh đọc có sẵn qua N2/N6 để lấy phạm vi tắt ghi (K7); lệnh đọc danh sách ở N6 chỉ làm khi đo thấy mở kho chậm.
- **Vòng 3 là vòng cuối trước Dừng vá**, chỉ xét C3 và C5. Ca bắt buộc: ngủ Windows (ΔUTC = Δđơn điệu = 60.000 ms giữa hai tick → hai phiên sử dụng); chỉnh đồng hồ tới; có tick hợp lệ sau hoạt động cuối rồi ngủ → phiên cũ khép tại hoạt động cuối; gửi lại cùng `op_id` (cùng revision, mốc kết phiên không đổi).

## Đọc

- P-B10 Bàn giao; P-C03 Nghiệm thu, Bàn giao; P-A09 Bàn giao (A09-Q2, A09-Q3)
- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.5 (SD-02), §6.6 (bộ ghi phiên)
- [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) "Mở tài liệu và Viết tiếp" (Viết tiếp ở cấp không gian, quyết định 06/12)
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2; DDL và sổ chủ sở hữu của `local_panes`

## Phạm vi sửa

`src-tauri/src/`, `crates/lilikan-core/src/foundation/n3_*/` (chỉ phần tín hiệu nguồn điểm của `ed_resume_get`), `app/src/lib/workspace/`, `app/src/app/`, `app/tests/`, kiểu TS sinh lại. Thêm hay đổi lệnh: qua `lenh_nen_v0.toml` trong cùng PR, ghi lý do.

## Tiến độ

- [x] Nối bộ ghi phiên: tín hiệu gõ và đổi Doc; cờ ghi là giá trị hiệu lực theo từng đích do N6 trả; vòng đời theo mở, đóng kho; ca tắt M8 vẫn ghi (17 §6.6)
- [x] Ghi trạng thái khung `local_panes` khi mở, đổi Doc ở khung chính (theo A09-Q2)
- [x] `ed_resume_get(space)` trả tín hiệu nguồn của điểm (điểm đã lưu hay Doc dự phòng từ khung); giao diện dùng tín hiệu này cho cờ dự phòng của SD-02 thay `reason !== null`

## Nghiệm thu

- [x] Gõ ở hai Doc rồi đóng kho: nhật ký có phiên và quãng đúng, kể cả khi M8 tắt
- [x] Xóa điểm Viết tiếp cấp không gian, khởi động: mở Doc ở khung chính theo `local_panes`, SD-02 ghi lượt dự phòng
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không đổi bất biến kết phiên của P-B10, không thêm nút "Trở lại vùng viết" hay phép đo thủ công (B10-Q7).

## Bàn giao

- Commit (sau rebase lên `main` có #89): `50dea10` nhận phiếu; `db8e81b` adapter nối bộ ghi phiên, N3 ghi `local_panes`, `doc_scope` và `point_source`; `afb0bc0` SD-02 dùng `point_source`; `9dd9330` gửi lại cùng `op_id`. Sửa sau duyệt vòng 1: `a36303f` (C4), `b57f011` (C1–C3). Sửa sau duyệt vòng 2: `fc6d49d` (C3, C5). Phần mô tả tín hiệu gõ, quãng và số đếm dưới đây đã được thay bằng mục "Sửa sau duyệt vòng 1".
- Đã xong:
  - **Bộ ghi phiên** (`src-tauri/src/journal.rs`). Mỗi lần mở kho có một bộ ghi N6 chạy ở luồng riêng (bộ ghi mượn `Vault` suốt vòng đời); lệnh chỉ gửi tín hiệu, không chờ ghi. Tín hiệu:
    - `ed_doc_open` ở khung chính thành công → đổi Doc (`observe_doc_change`), kèm `observe_recording_setting` cho phạm vi đang cấp cờ (Quyển, Truyện hoặc Thư viện theo `source` của N6).
    - `ed_doc_save` tạo revision mới → một lượt gõ (`record_edit`). Lưu trả lại `expected_rev` và gửi lại cùng `op_id` (MHT-06) không tính.
    - Thay kho khác hoặc tiến trình thoát (`RunEvent::Exit`) → `tick` tại mốc đóng, `close(Closed)`, `flush` (thứ tự theo Bàn giao P-C03), chờ luồng dừng.
  - **Cờ ghi** là `journal.enabled` hiệu lực tại Doc, đọc qua `cfg_local_get` của N6 với đích hẹp nhất chứa Doc (`Editor::doc_scope`: Quyển của Chương trong nhánh, Truyện của nhánh, Thư viện). M8 không được đọc, nên tắt M8 vẫn ghi.
  - **Đồng hồ** (MHT-04): mốc UTC, độ lệch múi giờ lúc ghi (crate `chrono`, tính năng `clock`) và đồng hồ đơn điệu một gốc mỗi tiến trình.
  - **Nhật ký không chặn luồng viết**: lỗi đọc cờ, mở hay ghi nhật ký bị bỏ qua; lô lỗi do bộ ghi giữ để thử lại. Kho chỉ đọc không mở bộ ghi.
  - **`local_panes`**: `ed_doc_open` ở khung chính có `workspace_key` ghi khung (`pane_role = main`, `target_kind = doc`, `tab_no` rỗng, nhánh, phiên bản, revision) trong cùng giao dịch với `local_doc_opens`; mở lại cùng khung ghi đè.
  - **`point_source`** của `EdResumeGetRes`: `saved_point` (điểm đã lưu, hoặc chính Doc ở phạm vi Doc), `main_pane` (Doc dự phòng từ khung chính), rỗng khi không có điểm. Giao diện tính `fallback_doc` khi `point_source === "main_pane"`, thay `reason !== null`.
- Bộ thử:
  - Adapter (`src-tauri/src/tests/journal.rs`): "records_sessions_and_spans_in_two_docs_while_journey_is_off" (nghiệm thu 1: M8 tắt ở Truyện, gõ hai Doc, đóng kho → 1 phiên sử dụng, 1 phiên viết, mọi phiên khép `closed`, 2 quãng, mỗi Doc một quãng); "a_story_with_recording_off_leaves_an_unmeasured_gap_only" (Truyện tắt ghi → không phiên, một khoảng chưa đo của Truyện, khép khi đóng); "startup_without_a_space_point_falls_back_to_the_main_pane" (nghiệm thu 2: xóa điểm cấp không gian, mở lại → Doc khung chính, `point_source = main_pane`); "resending_a_save_is_not_a_second_edit" (MHT-06, đỏ trước khi sửa: 1 quãng thay vì 0).
  - N3 (`tests/resume.rs`): "main_pane_opens_feed_the_space_fallback_with_its_source", "doc_scope_names_the_library_of_a_library_doc".
  - Node (`writing-session.test.js`): "a point taken from the main pane is a fallback resume" (mẫu SD-02 gửi `fallback_doc`).
  - Nghiệm thu 1 và 2 kiểm trên adapter thật với SQLite thật qua IPC giả của Tauri và trên giao diện bằng ca Node; container không chạy cửa sổ Tauri nên chưa kiểm qua cửa sổ thật.
- Kiểm đã chạy (cục bộ, Linux):
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: lõi 315 ca, adapter 30 ca, danh mục lỗi 1 ca; kiểu TS sinh lại (`EdResumeGetRes.ts`, `ResumeSource.ts`) đã commit.
  - `kiem_tra.py` đạt 1869/0, `kiem_hop_dong.py` đạt 211/0, `check_boundaries.py` đạt 158/0, `check_generated_ts.py` đạt, `test_generated_ts.py` và `test_bundled_sqlite.py` đạt, `rustfmt --check tools/test_bundled_sqlite.rs` đạt.
  - `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `pnpm run build`, `node --test` (30 ca của `workspace/` và `app/`), Playwright cả bộ 121 ca (Chromium cài sẵn của máy).
- CI vòng 1: PR [#86](https://github.com/nguyenvanhoang0/Lilikan/pull/86) đạt 5/5 trên Linux và Windows tại `681a25c` (mã trước rebase): [run 47844917187](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47844917187). CI vòng 2: xem mục Sửa sau duyệt vòng 1 (đạt).
- Ngoài phạm vi sửa, có lý do:
  - `crates/lilikan-core/src/foundation/n3_editor/`: ngoài phần nguồn điểm của `ed_resume_get`, thêm ghi `local_panes` trong `ed_doc_open` và `Editor::doc_scope`. `local_panes` thuộc N3 (`so_chu_so_huu.toml`) và adapter không chạy SQL, nên tiến độ 2 không làm được ở chỗ khác; `doc_scope` cần để đọc cờ theo đích (tiến độ 1).
  - `app/src/lib/bridge/sample-commands.ts`: bộ lệnh mẫu trả thêm `point_source` để cùng kiểu với lõi; không mô phỏng khung chính.
  - `Cargo.toml`, `Cargo.lock`, `src-tauri/Cargo.toml`: thêm `chrono` (lý do ở trên). Không thêm hay đổi lệnh, `lenh_nen_v0.toml` không đổi.
- Phiếu kế: [P-B13](P-B13-huy-dong-vo-hieu-yeu-cau-cho.md) (`san_sang`).
- Hạn mức đã dùng: chưa có số đo.

### Sửa sau duyệt vòng 1 (07/12)

Rebase lên `main` có #88 (thu hẹp P-B12, tách P-B14, thêm `[phien] nhip_quan_sat`, `lech_ranh_gioi`); xung đột chỉ ở bảng phiếu, giữ câu chữ của `main` và áp lại trạng thái của P-B12. Theo quyết định của chủ dự án trên PR #86.

- **Bất biến** (mỗi bất biến một bộ thử; adapter ở `src-tauri/src/tests/journal.rs`, N3 ở `tests/resume.rs`):
  1. Nhật ký không ghi quãng hay dòng đếm suy từ lần lưu; lần lưu tạo revision mới chỉ là hoạt động của phiên sử dụng (C1). Ca "records_sessions_without_spans_or_counts_in_two_docs_while_journey_is_off" (nghiệm thu 1 theo câu chữ mới).
  2. Mỗi lần mở kho, mọi phạm vi đang tắt `journal.enabled` có khoảng chưa đo mở tại mốc mở kho, kể cả khi chưa mở Doc nào (C2; 17 §6.6 bất biến 3). Ca "reopening_with_recording_off_starts_a_new_gap_before_any_doc_opens" (mở, đóng, mở lại ở Thư viện rồi đóng → 2 khoảng, `gap_id` khác nhau, đều đã khép).
  3. Giữa hai mốc quan sát liên tiếp, `|ΔUTC − Δđơn điệu|` vượt `lech_ranh_gioi` thì phiên đang mở được chốt ở mốc quan sát hợp lệ cuối, thao tác sau mở phiên mới; khoảng chưa đo vẫn do N6 đo theo đồng hồ đơn điệu (C3). Ca "a_forward_clock_change_between_two_signals_splits_the_session" (ΔUTC = 3.601.000 ms, Δđơn điệu = 1.000 ms → 2 phiên) và "a_sleep_seen_by_the_observation_tick_splits_the_session" (nhịp quan sát thấy UTC tiến 2 giờ khi đơn điệu tiến 5 giây → 2 phiên; vòng 2 đổi tên thành "a_utc_jump_over_a_paused_monotonic_clock_splits_the_session"). Bất biến này được thiết kế lại ở vòng 2.
  4. Điểm cấp không gian mất hiệu lực (`notfound.archived`, `notfound.object`) không che Doc dự phòng ở khung chính; lý do của điểm được giữ; lỗi khác giữ nguyên (C4). Ca "review_an_archived_space_point_falls_back_to_the_main_pane".
- **Cách làm:**
  - C2: lúc mở kho adapter đọc qua N6 (`cfg_local_get`) giá trị Thư viện và lựa chọn riêng của từng Truyện, Quyển (duyệt Kệ bằng `lib_shelf_list`, Quyển bằng `lib_story_get`), rồi gửi `observe_recording_setting` cho từng phạm vi tắt. Phạm vi chỉ kế thừa giá trị tắt nằm trong khoảng của Thư viện. N3 thêm `Editor::library_scope` để có ID Thư viện.
  - C3: luồng nhật ký tự tạo `tick` khi không có tín hiệu trong `nhip_quan_sat`; so lệch giữa mọi hai mốc liên tiếp (nhịp và tín hiệu), vì ca hai tín hiệu cách 1 giây không có nhịp xen giữa. Tham số đọc từ `tham_so_mac_dinh.toml` nhúng lúc biên dịch (cùng cách với hàng đợi chẩn đoán).
  - Nên sửa, đóng nhật ký: `close()` luôn đóng kênh trước khi chờ luồng, kể cả khi không lấy được mốc đóng, nên luồng không kẹt.
- **Đỏ trước khi sửa:**
  - `cargo test -q -p lilikan journal` trên mã vòng 1 với bộ thử C1, C2 mới: 2 hỏng (C1: 1 phiên viết, cần 0; C2: 1 khoảng, cần 2).
  - Hai ca C3 trên luồng nhật ký mới khi chưa có bước so lệch: 2 hỏng (1 phiên, cần 2).
  - `cargo test -q -p lilikan-core review_an_archived_space_point`: hỏng, `point` rỗng.
  - Sau khi sửa: adapter 32/32, lõi 316/316.
- **Không làm trong vòng này, đưa sang phiếu dọn TL:** bản mẫu giữ Doc khung chính cùng ca Playwright từ khởi động tới `fallback_doc`; khoảng trắng cuối dòng do ts-rs ở `EdResumeGetRes.ts`.
- **Kiểm đã chạy (vòng 2, cục bộ, Linux):** `cargo fmt --check`, Clippy, `cargo test -q` (lõi 316, adapter 32, danh mục lỗi 1); `kiem_tra.py` 1871/0, `kiem_hop_dong.py` 211/0, `check_boundaries.py` 158/0, `check_generated_ts.py`, `test_generated_ts.py`, `test_bundled_sqlite.py`; `pnpm run check`, `lint`, `format:check`; Node 33/33; Playwright 123/123.
- **CI vòng 2:** đạt 5/5 trên Linux và Windows tại `12a4602`: [run 47856035097](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47856035097). Commit sau đó chỉ sửa tệp phiếu.

### Sửa sau duyệt vòng 2 (07/12)

Rebase lên `main` có #89 (khối quyết định vòng 2: C3 thiết kế lại, C5, B12-Q7/Q8/Q9), không xung đột. Vòng 3 chỉ xét C3 và C5.

- **Bất biến của ranh giới phiên (C3)**, mỗi bất biến một bộ thử ở `src-tauri/src/tests/journal.rs`; các ca gửi thẳng mốc cho luồng nhật ký, luồng chờ rất lâu trước khi tự tạo tick nên không có tick trung gian (như luồng tick bị dừng lúc ngủ), ngưỡng vẫn theo tham số sinh:
  - B1. Hai mốc liên tiếp có `|ΔUTC − Δđơn điệu|` ≤ `lech_ranh_gioi` và `Δđơn điệu` ≤ `nhip_quan_sat + lech_ranh_gioi` thì không tách phiên. Ca "observations_within_both_thresholds_keep_one_session" (đúng bằng cả hai ngưỡng → 1 phiên, khép `closed`).
  - B2. (a) `|ΔUTC − Δđơn điệu|` > `lech_ranh_gioi` → chốt ở mốc hợp lệ cuối, lý do `clock_changed`. Ca "a_forward_clock_change_between_two_signals_splits_the_session" (ΔUTC = 3.601.000 ms, Δđơn điệu = 1.000 ms → 2 phiên) và "a_utc_jump_over_a_paused_monotonic_clock_splits_the_session" (nền tảng có đồng hồ đơn điệu dừng khi ngủ).
  - B3. (b) `Δđơn điệu` > `nhip_quan_sat + lech_ranh_gioi` → chốt ở mốc hợp lệ cuối, lý do `sleep`. Ca của người duyệt "a_windows_sleep_without_intermediate_ticks_splits_the_session" (`Activity(0)`, `Tick(60.000)` với ΔUTC = Δđơn điệu, `Activity(61.000)`, `Closed(62.000)` → 2 phiên sử dụng, phiên đầu khép `sleep` tại mốc 0).
  - B4. Ranh giới không cắt khoảng chưa đo; khoảng tính theo đồng hồ đơn điệu tới mốc đóng. Ca "a_sleep_boundary_keeps_the_unmeasured_gap_on_the_monotonic_clock" (một khoảng, dài 62.000 ms).
- **Cách làm C3:** luồng nhật ký tạo một mốc quan sát ít nhất mỗi `nhip_quan_sat` (tick khi không có tín hiệu), nên hai điều kiện được so giữa mọi hai mốc liên tiếp, nhịp hay tín hiệu: ca bắt buộc có `Activity(0)` rồi `Tick(60.000)` mà không có tick nào trước đó, và ca chỉnh đồng hồ có hai tín hiệu không có nhịp xen giữa. Cả (a) và (b) cùng đúng thì ghi `sleep` (khoảng trống của luồng tick là dấu hiệu trực tiếp; đồng hồ đồng bộ lại khi thức thuộc cùng ranh giới); quyết định chưa nói ca này nên chọn cách này, đổi được nếu chủ dự án muốn. `Timing` thêm trường `wait` (thời gian chờ trước khi tự tạo tick, bằng `nhip_quan_sat`) để bộ thử chặn tick thật mà không đổi ngưỡng.
- **C5 (MHT-06):** bộ ghi nhớ `op_id` của lần lưu cuối đã báo hoạt động theo từng Doc; lượt gửi lại cùng `op_id` không gửi `Activity`. Kiểm và ghi trong một lần giữ khóa, nên hai lượt đồng thời cùng `op_id` chỉ báo một lần. Gửi lại chỉ đến trước mọi mutation khác lên cùng đích (MHT-06), nên một mã mỗi đích là đủ. Ca bắt buộc "resending_the_same_save_keeps_the_usage_session_end": lưu, chờ `[luu] cho_ket_qua_toi_da` (đọc từ tham số sinh), gửi lại nguyên yêu cầu → cùng revision, mốc kết phiên sử dụng không muộn hơn lúc lượt đầu trả.
- **Đỏ trước khi sửa** (`cargo test -p lilikan journal` trên mã vòng 2 với bộ thử mới): 2 hỏng, 8 đạt.
  - `a_windows_sleep_without_intermediate_ticks_splits_the_session`: 1 phiên, cần 2.
  - `resending_the_same_save_keeps_the_usage_session_end`: phiên sử dụng khép 15.014 ms sau khi lượt đầu trả.
  - Sau khi sửa: 10/10.
- **B12-Q7 theo quyết định:** phiên viết chuyển sang P-B14; P-B12 không sửa N6, 0 phiên viết là đúng (bộ thử nghiệm thu 1 giữ khẳng định 0 phiên viết).
- **Kiểm đã chạy (vòng 3, cục bộ, Linux):** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (lõi 316, adapter 36, danh mục lỗi 1); `kiem_tra.py` 1871/0, `kiem_hop_dong.py` 211/0, `check_boundaries.py` 158/0, `check_generated_ts.py`, `test_generated_ts.py`, `test_bundled_sqlite.py`; `git diff --check` sạch. Vòng này không sửa `app/` nên không chạy lại bộ kiểm giao diện.
- **CI vòng 3:** đạt 5/5 trên Linux và Windows tại `9822180`: [run 47867204946](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47867204946). Commit sau đó chỉ sửa tệp phiếu.

### Câu hỏi cho chủ dự án

Đã trả lời 07/12 (PR #86): B12-Q1, Q2, Q3 chuyển sang P-B14 (PR này không ghi quãng và dòng đếm); B12-Q4 sửa theo C2; B12-Q5 sửa theo C3; B12-Q6 chấp nhận. Sau duyệt vòng 2: B12-Q7 chuyển phiên viết sang P-B14; B12-Q8 theo hai điều kiện của C3 (`clock_changed`, `sleep`); B12-Q9 giữ cách adapter ghép các lệnh đọc có sẵn. Ba mục dưới giữ để tra lại.

- **B12-Q7 · Phiên viết.** Quyết định 07/12 ghi "chỉ ghi phiên (sử dụng, viết)", nhưng N6 chỉ mở phiên viết qua `record_edit`, mà ca này luôn ghi một dòng `act_counts`. Không sửa N6 (ngoài phạm vi), nên PR này chỉ ghi phiên sử dụng và khoảng chưa đo; phiên viết đến cùng tín hiệu thao tác ở P-B14. Nếu cần phiên viết ngay, N6 cần một ca mở phiên viết không ghi dòng đếm.
- **B12-Q8 · Lý do chốt khi ngủ máy.** Lệch giữa ΔUTC và Δđơn điệu không cho biết là ngủ máy hay chỉnh đồng hồ, nên mọi ranh giới phát hiện được ghi `clock_changed`. Đề nghị giữ vậy, hoặc nghe sự kiện ngủ của hệ điều hành ở phiếu sau để ghi `sleep`.
- **B12-Q9 · Đọc các phạm vi tắt ghi.** N6 chưa có ca đọc danh sách phạm vi có lựa chọn riêng, nên adapter ghép từ `lib_shelf_list`, `lib_story_get` và `cfg_local_get` (số lần đọc tăng theo số Truyện, Quyển), và N3 thêm `Editor::library_scope` (đọc `scopes`). Có muốn chuyển việc này thành một ca đọc của N6 không?
- **Miền hỗ trợ.** Phiếu không có mục Miền hỗ trợ. Áp dụng MHT-04 (thời gian; độ lệch múi giờ chỉ ở nhật ký), MHT-05 (một đối tượng kho mỗi đường dẫn; bộ ghi giữ bản `Vault` của đúng lần mở), MHT-06 (gửi lại cùng `op_id` không thành tín hiệu thứ hai).
