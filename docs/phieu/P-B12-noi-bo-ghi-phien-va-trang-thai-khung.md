# P-B12 · Nối bộ ghi phiên và trạng thái khung qua adapter

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md) · **Mở khóa** —

## Mục tiêu

Bộ ghi phiên (nhật ký) nhận tín hiệu gõ và đổi Doc từ luồng viết thật, kể cả khi tắt Hành trình viết (M8); trạng thái khung (`local_panes`) được ghi để Viết tiếp cấp không gian có đường dự phòng đúng 09; SD-02 phân biệt được điểm lấy từ khung dự phòng. Tách từ P-B10 ngày 07/12 sau duyệt vòng 1 PR #81 (câu hỏi B10-Q1, B10-Q2 và phần dự phòng của B10-Q7), vì cần sửa `src-tauri/` và N3, ngoài làn giao diện của P-B10.

## Quyết định 07/12 sau duyệt vòng 1 (PR #86)

- **Thu hẹp:** quãng viết, cụm gõ và số đếm cần tín hiệu thao tác của editor, chuyển sang [P-B14](P-B14-tin-hieu-thao-tac-editor-cho-nhat-ky.md) (C1, B12-Q2/Q3). P-B12 **không ghi quãng và dòng đếm suy từ sự kiện lưu**; chỉ ghi phiên (sử dụng, viết) và khoảng chưa đo. Nghiệm thu 1 đọc là "phiên và khoảng chưa đo đúng, kể cả khi M8 tắt; không có quãng hay dòng đếm".
- **Mở kho:** gửi `observe_recording_setting` cho mọi phạm vi đang tắt ghi ngay tại mốc mở kho (C2, Bàn giao P-C03; 17 §6.6 bất biến 3).
- **Ranh giới đồng hồ và ngủ máy (C3, C03-1):** adapter gửi `tick` mỗi `[phien] nhip_quan_sat`; giữa hai tick liên tiếp, nếu `|ΔUTC − Δđơn điệu|` vượt `[phien] lech_ranh_gioi` thì gửi tín hiệu ranh giới (chốt phiên ở mốc quan sát hợp lệ cuối, phiên mới từ thao tác sau). Khoảng chưa đo vẫn tính theo đồng hồ đơn điệu như cũ.
- **Doc dự phòng (C4):** khi điểm đã lưu gặp `notfound.archived` hoặc `notfound.object`, N3 tra Doc dự phòng ở khung chính trước khi trả rỗng, giữ mã lý do của điểm (A09-Q2); lỗi khác giữ nguyên.
- **Phạm vi sửa (B12-Q6):** chấp nhận thêm ghi `local_panes` và `Editor::doc_scope` trong N3, `sample-commands.ts`, và khai `chrono` ở workspace.

## Quyết định 07/12 sau duyệt vòng 2 (PR #86)

- **Phiên viết sang P-B14 (B12-Q7):** phiên viết cũng xác định từ thao tác soạn thảo (17 §6.6) và API N6 gắn việc mở phiên viết với ghi dòng đếm, nên chuyển cùng quãng và dòng đếm sang P-B14. Câu "chỉ ghi phiên (sử dụng, viết)" ở khối vòng 1 sửa thành: P-B12 ghi **phiên sử dụng, khoảng chưa đo và ranh giới**; không ghi phiên viết, quãng hay dòng đếm; không sửa N6. Nghiệm thu 1 đọc là "phiên sử dụng và khoảng chưa đo đúng, kể cả khi M8 tắt".
- **C3, thiết kế lại (thay mục Ranh giới ở khối vòng 1):** đồng hồ đơn điệu của Windows (QPC) chạy cả lúc ngủ, nên chỉ so ΔUTC với Δđơn điệu không phát hiện được ngủ máy. Giữa hai tick liên tiếp, adapter gửi tín hiệu ranh giới khi:
  - (a) `|ΔUTC − Δđơn điệu|` > `[phien] lech_ranh_gioi` → lý do `clock_changed`;
  - (b) `Δđơn điệu` > `nhip_quan_sat + lech_ranh_gioi` (luồng tick không chạy: ngủ máy hoặc tiến trình bị treo) → lý do `sleep`.
  Ranh giới chốt phiên ở mốc quan sát hợp lệ cuối, phiên mới mở từ hoạt động sau. Khoảng chưa đo vẫn tính theo đồng hồ đơn điệu. Máy quá tải làm tick trễ quá ngưỡng có thể tạo ranh giới thừa; chấp nhận trong khi tham số ở trạng thái thử. Đây cũng là câu trả lời B12-Q8.
- **C5:** lượt gửi lại cùng `op_id` không phải hoạt động mới; adapter nhớ `op_id` đã báo nhật ký và không báo lại.
- **B12-Q9:** giữ cách adapter ghép các lệnh đọc có sẵn qua N2/N6 để lấy phạm vi tắt ghi (K7); lệnh đọc danh sách ở N6 chỉ làm khi đo thấy mở kho chậm.
- **Vòng 3 là vòng cuối trước Dừng vá**, chỉ xét C3 và C5. Ca bắt buộc: ngủ Windows (ΔUTC = Δđơn điệu = 60.000 ms giữa hai tick → hai phiên sử dụng); chỉnh đồng hồ tới; gửi lại cùng `op_id` (cùng revision, mốc kết phiên không đổi).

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
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không đổi bất biến kết phiên của P-B10, không thêm nút "Trở lại vùng viết" hay phép đo thủ công (B10-Q7).

## Bàn giao

- Commit: `f388895` nhận phiếu; `912287e` adapter nối bộ ghi phiên, N3 ghi `local_panes`, `doc_scope` và `point_source`; `c2a5636` SD-02 dùng `point_source`; `c35caa8` gửi lại cùng `op_id` không thành tín hiệu gõ thứ hai.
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
- CI: PR [#86](https://github.com/nguyenvanhoang0/Lilikan/pull/86), 5 check của [run 47844832595](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47844832595) đang chờ chạy lúc mở PR, chưa có kết quả. Ô nghiệm thu "CI xanh" để trống tới khi có kết quả.
- Ngoài phạm vi sửa, có lý do:
  - `crates/lilikan-core/src/foundation/n3_editor/`: ngoài phần nguồn điểm của `ed_resume_get`, thêm ghi `local_panes` trong `ed_doc_open` và `Editor::doc_scope`. `local_panes` thuộc N3 (`so_chu_so_huu.toml`) và adapter không chạy SQL, nên tiến độ 2 không làm được ở chỗ khác; `doc_scope` cần để đọc cờ theo đích (tiến độ 1).
  - `app/src/lib/bridge/sample-commands.ts`: bộ lệnh mẫu trả thêm `point_source` để cùng kiểu với lõi; không mô phỏng khung chính.
  - `Cargo.toml`, `Cargo.lock`, `src-tauri/Cargo.toml`: thêm `chrono` (lý do ở trên). Không thêm hay đổi lệnh, `lenh_nen_v0.toml` không đổi.
- Phiếu kế: [P-B13](P-B13-huy-dong-vo-hieu-yeu-cau-cho.md) (`san_sang`).
- Hạn mức đã dùng: chưa có số đo.

### Câu hỏi cho chủ dự án

- **B12-Q1 · Tín hiệu gõ theo nhịp lưu.** Chưa có lệnh nào chuyển giao dịch của editor qua IPC, nên mỗi lần lưu tạo revision mới là một lượt `typing`. Dán, hoàn tác, xóa không được phân loại riêng. Cặp viết tích cực (60 giây) đo được vì nhịp lưu tối đa 10 giây; cụm gõ 5 giây gần như không có. Chọn cách hẹp: không thêm lệnh. Có cần phiếu sau thêm lệnh tín hiệu giao dịch từ editor không?
- **B12-Q2 · Số từ bằng 0.** Chưa có quy tắc đếm của N3 (TG-10), nên `added`, `removed` gửi 0 và `act_counts` có dòng 0. Giữ vậy tới khi có quy tắc đếm, hay sửa N6 để không ghi dòng đếm khi chưa đếm?
- **B12-Q3 · Phạm vi dòng đếm.** v0 chưa có lựa chọn "thống kê theo đích", nên mọi dòng dùng `Scope::All` (`NULL`, toàn Thư viện), quãng không giữ ID Doc.
- **B12-Q4 · Khoảng chưa đo lúc mở kho.** Adapter chỉ báo trạng thái cờ khi khung chính mở Doc, không lúc mở kho, nên tác giả ở Thư viện chưa mở Doc thì chưa có khoảng chưa đo. Ứng dụng cũng chưa có lệnh đổi cờ ghi (`cfg_local_set` chưa nối), nên tắt hay bật giữa phiên chưa xảy ra.
- **B12-Q5 · Ngủ máy, đổi đồng hồ.** Adapter chưa nghe sự kiện ngủ hay khóa máy của hệ điều hành, nên chưa gửi `SessionBoundary::Sleep`. Đổi đồng hồ và rảnh quá 15 phút do `tick` của bộ ghi phát hiện ở tín hiệu kế tiếp.
- **B12-Q6 · Phạm vi sửa N3.** Phiếu giới hạn N3 ở phần nguồn điểm của `ed_resume_get`, nhưng ghi `local_panes` và đọc phạm vi của Doc phải ở N3 (xem mục Ngoài phạm vi). Đã làm, đề nghị xác nhận.
- **Miền hỗ trợ.** Phiếu không có mục Miền hỗ trợ. Áp dụng MHT-04 (thời gian; độ lệch múi giờ chỉ ở nhật ký), MHT-05 (một đối tượng kho mỗi đường dẫn; bộ ghi giữ bản `Vault` của đúng lần mở), MHT-06 (gửi lại cùng `op_id` không thành tín hiệu thứ hai).
