# P-A78 · Lưu điều tác giả đã bỏ qua ở cột Kiểm tra

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** cột Kiểm tra của Soạn thảo; sao lưu.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo mô phỏng [#1022](https://github.com/nguyenvanhoang0/Lilikan/pull/1022), vòng 2 [#1033](https://github.com/nguyenvanhoang0/Lilikan/pull/1033). PR #956 (P-A64) đang sửa `reconcile.rs`, `story_copy.rs`: ai gộp sau lấy `main`. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15.

- **Làn** A · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** Schema · **Mô phỏng** #1033 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B98](P-B98-kiem-tra-trong-luc-viet.md) đã gộp); **Mở khóa** [P-E27](P-E27-noi-kiem-tra-khi-viet.md)

## Mục lục đọc

**11 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A78`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/writing-checks/check-book.ts` | dòng 1–60 | 1–60 | 225 |
| 2 | `app/src/lib/features/writing-checks/checks.ts` | dòng 1–60 | 1–60 | 261 |
| 3 | `app/src/lib/features/writing-checks/checks.ts` | dòng 170–310 | 170–310 | 486 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/relocation.rs` | dòng 34–77 | 34–77 | 250 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/records.rs` | dòng 79–130 | 79–130 | 150 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 1200–1219 | 1200–1219 | 63 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/package/reader/identity.rs` | dòng 55–90 | 55–90 | 111 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot/document_records.rs` | dòng 50–74 | 50–74 | 133 |
| 9 | `crates/lilikan-core/src/foundation/n3_editor/rebuild_rows.rs` | dòng 7–25 | 7–25 | 85 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 684–755 | 684–755 | 259 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 452–488 | 452–488 | 164 |

## Mục tiêu

Tác giả bỏ qua «bỗng» ở Chương 12 với phạm vi «Chương này» và một câu dài «Chỗ này». Đóng app, mở lại, sao lưu rồi phục hồi: hai điều đó vẫn được bỏ qua, và báo lại được từng điều.

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/nen/` (một migration mới, chủ `n3`), `cot_json.toml`, `so_chu_so_huu.toml` (sinh bằng `kiem_tra.py --tao-so`), `du_lieu_mau/`, ba số ở `tham_so_mac_dinh.toml` đúng như Hợp đồng (phiếu cho phép); `crates/lilikan-core/src/foundation/n3_editor/`; `n1_vault/package/`, `n1_vault/import/` cho loại bản ghi mới; `src-tauri/src/editor.rs`, `main.rs`; bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Bảng mới một dòng mỗi điều bỏ qua: ID (là `op_id` của lệnh thêm), ngữ cảnh, phạm vi `here`, `doc`, `story`, Doc (có khi và chỉ khi phạm vi không phải `story`), khóa so, các ID đoạn xếp tăng dần, tiêu đề và chi tiết để hiện lại, giờ. **Không có cột mã quy tắc:** tiền tố của khóa đã phân loại. Lõi giữ nguyên chuỗi khóa do giao diện đưa (có thể chứa ID đoạn), không tính lại luật kiểm tra.
- **Cùng một điều** là cùng ngữ cảnh, phạm vi, Doc, khóa **và** tập ID đoạn; bỏ qua lại thì trả dòng đang có. «gió» ở hai chỗ khác nhau với phạm vi `here` là hai dòng. Dòng `story` có Doc trống vẫn phải duy nhất: SQLite coi hai ô trống là khác nhau nên cần chỉ mục duy nhất riêng cho phạm vi này.
- Giới hạn mới ở `[kiem_tra]`: khóa 500 ký tự, 200 ID đoạn, tiêu đề và chi tiết mỗi cái 500 ký tự; quá thì `input.invalid` nêu trường. 5.000 dòng mỗi Truyện là cỡ thử, không chặn; `list` không phân trang.
- Lệnh `ed_check_dismissal_list`, `ed_check_dismissal_add`, `ed_check_dismissal_remove`; add và remove có `op_id`; gửi lại `op_id` của add mà khác nội dung: `conflict.state`. Gỡ điều đã gỡ: thành công, không ghi gì. `list` nhận Doc đang xem, trả dòng của Doc cộng dòng `story` cùng ngữ cảnh. Phạm vi `story` với bản thảo của Thư viện: `input.invalid`.
- Doc hoặc Truyện bị Lưu trữ thì dòng còn. Dời bản thảo sang ngữ cảnh khác thì dòng của Doc đi theo (`move_doc_rows`).
- Gói sao lưu mang theo cả dòng `story` (Doc trống). Sao chép cả Truyện đổi ID của dòng, ngữ cảnh, Doc; giữ nguyên chuỗi khóa và ID đoạn. Luật sao chép tìm cha theo cả ngữ cảnh và Doc, nếu không dòng `story` giữ ID gốc. Nhập gộp gặp điều đã có trong kho thì dùng lại dòng trong kho; Doc ở hai bên khác nhau thì giữ bản kho, không nhận điều mới của gói cho Doc đó (như `doc_notes`).
- Điều bỏ qua đi theo Doc: mọi phiên bản của cùng Doc cùng thấy; Doc khác (bản dịch riêng) thì không.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 5.000 dòng mỗi Truyện.
- **Ngoài miền:** đồng bộ giữa máy; tự dọn điều không còn chỗ; xóa vĩnh viễn Doc hay Truyện (chưa có đường xóa; phiếu xóa lo); tên Wiki chờ gắn (khóa `candidate:`), chờ [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu qua lệnh thật, gồm vòng sao lưu và phục hồi.
- [x] Gửi lại `op_id`, cùng và khác nội dung; gỡ điều đã gỡ. Kho chỉ đọc: thêm và gỡ trả `vault.read_only`, `list` vẫn đọc được.
- [x] Bỏ qua «bỗng» phạm vi `story` hai lần, khác `op_id`: một dòng.
- [x] Hai Truyện không thấy điều bỏ qua của nhau.
- [x] «gió» bỏ qua ở hai chỗ là hai dòng, gỡ một còn một; ID đoạn gửi khác thứ tự vẫn là một dòng.
- [x] Dòng `story` qua sao lưu, phục hồi; Sao chép cả Truyện rồi gỡ ở bản sao thì bản gốc còn.
- [x] Dời bản thảo sang Truyện khác: dòng đi theo. Hai kho cùng Doc như nhau, cùng một điều khác ID, nhập gộp: một dòng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1123 đã duyệt Đạt.

## Không làm

Luật kiểm tra; giao diện ([P-E27](P-E27-noi-kiem-tra-khi-viet.md)).

## Bàn giao

- **Đã đọc:** 11/11. Đọc thêm: `import/records.rs`, `package/snapshot.rs`, `import/items.rs` (nối loại bản ghi mới, xem trước không báo nhầm); `n3_editor/empty_drafts.rs` (chỗ dùng `doc_notes`); báo cáo #1022, #1033.
- **Đã xong:** bảng `check_dismissals` (`0030_n3_dieu_da_bo_qua.sql`), hai chỉ mục duy nhất (có Doc, cả Truyện); ba lệnh `ed_check_dismissal_*`; loại bản ghi `check_dismissal` ở gói, nhập, dựng lại; dời bản thảo mang dòng theo; ba số `bo_qua_*` ở `[kiem_tra]`.
- **Cho P-E27:** `add` và `list` nhận `context_id`, `doc_id` của Doc đang xem, cả khi phạm vi là `story`; dòng trả về có `doc_id: null` khi là `story`. `add` trả dòng đang có nếu trùng, nên dùng `dismissal_id` trong kết quả, không dùng `op_id`. `list` xếp cũ trước.
- **Chọn hẹp:** Doc hoặc ngữ cảnh đã Lưu trữ thì `list`, `add` trả `notfound.archived` như `ed_doc_open`, dòng vẫn còn; khóa trống là `input.invalid`; tiêu đề, chi tiết khác cũng là «khác nội dung» khi gửi lại `op_id`; 200 ID đoạn đếm sau khi bỏ trùng.
- **Dữ liệu mẫu:** không thêm dòng vào `du_lieu_mau/workspace.sql`, vì bộ thử nâng cấp nạp tệp đó vào kho dừng ở migration 0008.
- **Kiểm:** fmt, clippy, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `check_*.py`, `pnpm check`, `lint`, `format:check`, `node --test` xanh. `cargo test`: lõi 2.868 đạt, adapter 346 đạt, bộ thử tích hợp xanh; 3 ca `p_c13_round_*` (chỉ mục chỉ đọc) đỏ vì phiên chạy bằng root, chạy bằng người dùng thường thì cả ba xanh. Playwright và Windows chờ CI.
- **Còn mở:** P-E27. Chạm #1082 ở `import/apply.rs`, `import/reconcile.rs`: bên gộp sau lấy `main`.
- **Tiêu hao:** một phiên; không đo được % hạn mức.

**Câu hỏi cho TL:** gói có loại `check_dismissal` thì bản app cũ hơn báo `io.unreadable`, như mọi loại bản ghi nền thêm trước đây; chưa thêm khóa `vault_capabilities`. Có cần không?

**Đóng phiếu (TL, 29/12):** PR #1123 đã gộp vào `main` qua PR ghép #1177. TL trả lời: không cần thêm khóa `vault_capabilities`, chưa có bản nào phát hành.
