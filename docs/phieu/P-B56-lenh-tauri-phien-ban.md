# P-B56 · Năm lệnh Tauri của phiên bản, khôi phục mốc giữ được neo cảnh

- **Tạo lúc** 2026-12-25 15:50 (UTC+07:00)
- **Ảnh hưởng đến** adapter Studio; cột Phiên bản của [P-B82](P-B82-cot-phien-ban-va-so-sanh.md) khi nối (dự kiến).
- **Bản sửa của** Không có. Năm lệnh `ver_*` có trong danh mục, lõi có từ [P-A05](P-A05-phien-ban-va-lich-su.md), chưa nối. Quyết định TL ở #524: khôi phục mốc phải dò neo Timeline. Chủ dự án đồng ý 25/12 15:37. Sửa 25/12 (TL) theo mô phỏng #868, chủ dự án đồng ý 21:22: phân biệt lượt khôi phục gửi lại, neo đã mất không tự gắn lại, ca sao lưu cho cả ba lệnh ghi.

- **Làn** B · **Bước** Đợt 3 (7) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N4) · **Mô phỏng** #868 đã duyệt 25/12 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A05](P-A05-phien-ban-va-lich-su.md), [P-A08](P-A08-don-lich-su-va-so-sanh.md), [P-A61](P-A61-viet-tiep-mo-ban-dang-viet.md) đã gộp); **Mở khóa** phiếu nối cột Phiên bản (dự kiến)

## Mục lục đọc

**13 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B56`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/list.rs` | dòng 95–150 | 95–150 | 193 |
| 2 | `crates/lilikan-core/src/foundation/n4_versions/create.rs` | dòng 26–130 | 26–130 | 340 |
| 3 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 26–140 | 26–140 | 485 |
| 4 | `crates/lilikan-core/src/foundation/n4_versions/restore.rs` | dòng 22–139 | 22–139 | 441 |
| 5 | `crates/lilikan-core/src/foundation/n4_versions/compare.rs` | dòng 22–70 | 22–70 | 221 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 209–226 | 209–226 | 66 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 409–445 | 409–445 | 123 |
| 8 | `src-tauri/src/state.rs` | dòng 36–75 | 36–75 | 228 |
| 9 | `src-tauri/src/state.rs` | dòng 205–240 | 205–240 | 115 |
| 10 | `src-tauri/src/editor.rs` | dòng 67–242 | 67–242 | 723 |
| 11 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 388–408 | 388–408 | 102 |
| 12 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 53–71 | 53–71 | 66 |
| 13 | `crates/lilikan-core/src/modules/m04_tl/parts/anchor_save.rs` | dòng 26–105 | 26–105 | 244 |


## Mục tiêu

Chương 12 có cảnh «Đêm trước khi đi» gắn vào đoạn 3. Tác giả lưu phiên bản v2, viết tiếp, rồi khôi phục một mốc cũ mà đoạn 3 nằm ở chỗ khác. Bản viết trở về nội dung cũ, cảnh vẫn gắn đúng đoạn đó; đoạn không còn thì cảnh vào Cần xử lý. Mọi việc đi qua lệnh thật, và lượt lưu kế tiếp không bị từ chối.

## Bất biến

1. **Adapter không có nghiệp vụ.** Năm lệnh gọi thẳng ca dùng N4, lỗi đi nguyên mã.
2. **Khôi phục dò neo như lưu.** `Editor` của phiên đăng ký `TimelineAnchorSave`; khôi phục làm dời hoặc mất neo cho cùng kết quả như lưu đúng nội dung đó. Lượt **lưu** không dò hai lần: nó dùng danh sách điểm nối truyền vào, không dùng danh sách đăng ký.
3. **Quyền sửa không lệch.** Khôi phục thành công thì N3 thu quyền cũ của Doc đó; adapter bỏ quyền đang giữ cùng lúc, để lượt mở lại nhận quyền mới. Lỗi, và gửi lại một lần đã thành công, giữ nguyên quyền. Lõi không cho biết lượt nào là gửi lại, nên adapter giữ khóa quyền sửa, đọc `ver_list` trước: `working_revision_id` bằng `expected_rev` mới là lượt mới. Không dùng `with_released_rights`.
4. **Lượt sau không ghi trên bản cũ.** Sau tạo phiên bản, đặt bản chính, khôi phục, lượt `ed_doc_save` với `expected_rev` cũ trả `conflict.stale`.
5. **Sao lưu tự động biết.** Lượt làm đổi bản đang viết hay bản chính được nhớ như một lần đã ghi, để rời Studio thì sao lưu.
6. **Kho chỉ đọc:** đọc danh sách, so sánh được; ba lệnh ghi trả lỗi chỉ đọc sẵn có.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu qua lệnh thật, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Khôi phục mốc không còn đoạn có neo | neo mất, một việc `anchor_relink`; khôi phục về mốc mới thì neo **vẫn mất** (`scan_saved_doc` bỏ qua neo đã mất), việc còn đó |
| 3 | Lưu một Chương có neo | mỗi neo dò một lần, một `binding` mới nhiều nhất (hồi quy) |
| 4 | Đang giữ quyền ở khung chính, khôi phục, mở lại, lưu | lưu được; không mở lại mà lưu thì `conflict.edit_rights` |
| 5 | Khôi phục với `expected_rev` cũ | `conflict.stale`, quyền còn, không ghi |
| 6 | Gửi lại cùng `op_id` cho khôi phục, tạo phiên bản | cùng kết quả, không ghi thêm; mở lại Doc nhận quyền mới rồi mới gửi lại khôi phục: quyền mới vẫn lưu được |
| 7 | Tạo v2 từ bản đang viết; đặt v1 làm bản chính; trả về tự động | `ver_list` đúng từng bước |
| 8 | So sánh hai mốc, một mốc đã bị dọn | kết quả; `notfound.*` |
| 9 | Khôi phục; tạo phiên bản; đặt bản chính; mỗi lần rồi rời Studio | có lượt sao lưu tự động |
| 10 | Kho chỉ đọc; Doc ở Lưu trữ | theo Bất biến 6; `notfound.archived` |

## Phạm vi sửa

`src-tauri/src/` (tệp mới `version.rs`, `state.rs` chỗ dựng `Editor`, `editor.rs` phần giữ quyền, `main.rs`) và bộ thử adapter; kiểu và chữ ký TS sinh lại. Không đổi lõi: thấy phải sửa thì dừng, nêu ở kế hoạch. Không đổi danh mục.

## Hợp đồng

- Kiểu Req, Res là kiểu sẵn có của N4. `ver_restore` nhận `Editor` của phiên; bốn lệnh kia nhận kho của phiên. Sau mỗi lượt `ver_create`, `ver_set_main`, `ver_restore` thành công thì `note_saved`; dư một lượt sao lưu khi không có gì đổi là chấp nhận được. Mười kiểu `Ver*.ts` và năm hàm TS đã sinh sẵn.
- `Editor::new_with_anchor_hooks(vault, vec![Box::new(TimelineAnchorSave)])` thay `Editor::new` ở `state.rs`.
- Nhật ký phiên: sau khôi phục, giao diện mở lại Doc nên `doc_opened` ghi nhận bản mới; adapter không gửi tín hiệu riêng.
- `ver_compare` hiện nêu cả đoạn chỉ khác vì được cấp ID; phiếu nối màn xử lý, không thuộc phiếu này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Chương 200 neo.
- Ngoài miền: nhánh phụ; khung phụ đang mở cùng Doc (phiếu nối màn đọc lại).

## Tiến độ

- [x] Kế hoạch: bất biến → ca đỏ
- [x] Ca đỏ theo Bảng ca
- [x] Năm lệnh, điểm nối neo, quyền sửa
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười ca của Bảng ca đạt; ca 2 đỏ khi giữ `Editor::new`.
- [ ] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Cột Phiên bản và trang so sánh thật; đổi `ver_compare`; ghi chú của phiên bản.

## Bàn giao

- Đã đọc: 5/5 (bước `tiep-tuc`), 13/13 (P-B56). Đọc thêm: `src-tauri/src/{main,backup/automatic}.rs`, `n4_versions/{mod,storage,retention}.rs`, `n3_editor/{mod,anchor/scan}.rs`, `n1_vault/backup/runner.rs`, `docs/phieu/P-A61-*.md`, và bộ thử mẫu (`timeline.rs`, `rename.rs`, `automatic.rs`, `anchor_save.rs`) để kiểm tra khả năng quay về `expected_rev`, lý do `ed_doc_save` nhận tip phiên bản, cơ chế `note_saved`/`is_covered` và helper thử.
- Đã xong: thêm `src-tauri/src/version.rs` (`ver_list`, `ver_create`, `ver_set_main`, `ver_restore`, `ver_compare`), đăng ký ở `main.rs`, đổi `state.rs` sang `Editor::new_with_anchor_hooks(..., vec![Box::new(TimelineAnchorSave)])`, không sửa `editor.rs` hay lõi, thêm 10 ca thử IPC ở `src-tauri/src/tests/version.rs`.
  - **Điều kiện kế hoạch 1:** `ver_create`, `ver_set_main`, `ver_restore` đều giữ `session.lock_grant()` để tuần tự hóa đổi đầu làm việc quanh tiền kiểm `ver_list`. Ca 6 thử `ver_set_main` qua `v2`, `v1`, `None` sau khôi phục tươi: `working_revision_id` không thể quay về `expected_rev` cũ vì `advance_revision` luôn chuyển tip sang `op_id.0` mới và `ver_create` cấp UUID mới; gửi lại `ver_restore` giữ nguyên quyền mới. Hạn chế lõi còn lại: N4 chưa trả cờ gửi lại riêng (`ed_doc_save` nhả `session.lock_grant()` trước khi ghi nhưng cũng chỉ tiến tip sang UUID mới hoặc làm `ver_restore` lỗi `conflict.stale`).
  - **Điều kiện kế hoạch 2:** gọi `session.automatic.note_saved(target)` cho mọi `Ok` của `ver_create`, `ver_set_main`, và `ver_restore` (kể cả gửi lại), tách riêng khỏi điều kiện xóa quyền (`is_fresh && held.target == target`). Ca 9 kiểm độc lập cả 4 trường hợp trong phiên mở lại.
  - Kho chỉ đọc chuyển nguyên `vault.read_only`; lỗi `ver_restore` giữ nguyên quyền.
- Kiểm:
  - Đỏ trước khi thêm lệnh: `tests::version` 0/10 (`Command ver_* not found`, ca 3 chưa dịch offset). Đỏ riêng khi giữ `Editor::new`: ca 1 (`binding_no` 2 thay vì 3) và ca 2 (`Exact` thay vì `Lost`).
  - Xanh: `cargo test -p lilikan tests::version` 10/10; `ulimit -n 4096 && cargo test -p lilikan` 315 passed, 0 failed, 2 ignored (`error_catalog` 1/1; mặc định `ulimit -n 1024` lỗi `Too many open files`); `cargo test -p lilikan-core --lib` các nhóm liên quan (`n4_versions` 62/62, `n3_editor` 61/61, `m04_tl::tests::anchor_save` 21/21). Toàn bộ `lilikan-core` bị quá giờ 10 phút trong VM, chờ CI chạy đủ.
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `kiem_tra.py` (2410/0), `kiem_hop_dong.py` (556/0), `check_boundaries.py` (367/0), `check_generated_ts.py` đều đạt. `git status` không đổi tệp TS sinh ra.
- Còn mở: chờ duyệt vòng 1 và CI trên PR #907; chưa có ca Windows (không chạm mã riêng Windows).
- Tiêu hao: không đo được (% hạn mức) · phiên 2 · ngữ cảnh không đo được.

**Câu hỏi cho chủ dự án:**
1. **Bất biến 4 (P-B56) vs Bất biến 7 (P-A61):** `ed_doc_save` hiện dùng `read_expected_tip` (P-A61) nên vẫn chấp nhận `expected_rev` là tip của phiên bản khác sau `ver_create`/`ver_set_main` (chỉ revision không phải tip mới trả `conflict.stale`; sau `ver_restore` thì `expected_rev` cũ trả `conflict.stale`). Giữ nguyên lõi (ca 6, 7 thử đúng hành vi P-A61); xin TL xác nhận có cập nhật lời Bất biến 4 của P-B56 cho khớp P-A61 hay không.
2. **Câu hỏi từ xác nhận kế hoạch:** chưa gặp đường lệnh thật nào đưa `working_revision_id` quay về `expected_rev` sau khôi phục; xin xác nhận giữ nguyên lõi hay vẫn muốn N4 báo cờ gửi lại.
