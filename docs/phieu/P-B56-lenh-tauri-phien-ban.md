# P-B56 · Năm lệnh Tauri của phiên bản, khôi phục mốc giữ được neo cảnh

- **Tạo lúc** 2026-12-25 15:50 (UTC+07:00)
- **Ảnh hưởng đến** adapter Studio; cột Phiên bản của [P-B82](P-B82-cot-phien-ban-va-so-sanh.md) khi nối (dự kiến).
- **Bản sửa của** Không có. Năm lệnh `ver_*` có trong danh mục, lõi có từ [P-A05](P-A05-phien-ban-va-lich-su.md), chưa nối. Quyết định TL ở #524: khôi phục mốc phải dò neo Timeline. Chủ dự án đồng ý 25/12 15:37. Sửa 25/12 (TL) theo mô phỏng #868, chủ dự án đồng ý 21:22: phân biệt lượt khôi phục gửi lại, neo đã mất không tự gắn lại, ca sao lưu cho cả ba lệnh ghi.

- **Làn** B · **Bước** Đợt 3 (7) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N4) · **Mô phỏng** #868 đã duyệt 25/12 · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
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

- [ ] Kế hoạch: bất biến → ca đỏ
- [ ] Ca đỏ theo Bảng ca
- [ ] Năm lệnh, điểm nối neo, quyền sửa
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười ca của Bảng ca đạt; ca 2 đỏ khi giữ `Editor::new`.
- [ ] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Cột Phiên bản và trang so sánh thật; đổi `ver_compare`; ghi chú của phiên bản.

## Bàn giao
