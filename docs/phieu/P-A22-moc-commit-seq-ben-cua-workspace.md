# P-A22 · Mốc `commit_seq` bền của Workspace

- **Làn** A · **Bước** Đợt 2 (2b) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A21](P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md) (đã xong); **Mở khóa** [P-A16](P-A16-sao-luu-cuoi-phien-va-tao-bu.md), [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md) (ca 5 nghiệm thu đường nhập). Chạy song song với [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md); không sửa mã của P-A15, việc nối hai bên ở P-A16 (xem **Đã chốt**).

## Mục lục đọc

**3 mục · khoảng 3.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A22`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.3. Tự sao lưu, nhất quán và dung lượng đỉnh | 588–601 | 624 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | N1 · Nhiều bản sao dữ liệu | 624–667 | 2.398 |
| 3 | `docs/phieu/P-A15-chup-bo-tep-va-hop-dong-bo-tep.md` | Bất biến | 26–39 | 563 |

Ngoài bảng: `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` (`Vault::write`, `with_connection`, `configure_connection`) và `writer.rs`; `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` (`scope_heads`, `backup_publications`, `event_consumers`, `op_*`); `docs/phat-trien/sqlite/README.md` (khoảng số migration của N1: 0009–0019); `docs/phat-trien/sqlite/so_chu_so_huu.toml`; `docs/quy-trinh/mien-ho-tro.md` MHT-02, MHT-05. Sau khi P-A15 gộp, đọc **Bàn giao** của P-A15 (hàm `read_workspace_mark` và giới hạn của nguồn tạm).

## Mục tiêu

Workspace có **một số bền, chỉ tăng**, đổi cùng giao dịch với dữ liệu mà nó đo: mọi giao dịch ghi làm đổi dữ liệu thuộc hợp đồng sao lưu thì tăng số đúng một lần, trong chính giao dịch đó. Nhờ vậy gói chụp ở mốc 41 luôn chứa đúng dữ liệu của 41, và sao lưu biết chắc kho đã đi xa hơn gói hay chưa. Kiểm bằng: mốc 41, một lượt ghi chèn 3 revision và sửa 2 hàng → mốc 42 (không phải 46); lượt ghi lỗi giữa chừng → mốc vẫn 41 và không còn hàng nào của lượt đó.

## Đã chốt (12/12, quyết định TL ở PR #171, chủ dự án giao TL trả lời)

- **Vì sao cần.** Người duyệt P-A15 tái hiện gói chứa revision 42 mà manifest ghi mốc 41. Hai nguồn thay thế đều không đủ: `MAX(scope_heads.commit_seq)` không có ai ghi (không mã nào cập nhật `scope_heads`), và `sqlite_sequence(core_events)` không đổi khi `prune_history` đổi tập revision mà không phát sự kiện.
- **Một số cho cả Workspace**, không theo phạm vi. Hệ quả chấp nhận ở v0: sửa Truyện B cũng làm mốc cao hơn mốc gói của Truyện A, nên A có thể bị coi là «chưa phủ mốc mới» và tạo bù dư một lượt. Dư an toàn, không bao giờ thiếu. Mốc theo phạm vi là phiếu sau nếu số lượt dư gây phiền; **không làm ở đây**. Phiếu dùng `scope_heads` để gieo số ở bất biến 5 và đọc mốc tương thích của kho cũ chỉ đọc.
- **Chỗ tăng duy nhất là `Vault::write` cho `DbFile::Workspace`** (34 điểm gọi ngoài bộ thử đều đi qua đó, nên không phải sửa điểm gọi nào). Closure thành công và đã làm đổi dữ liệu thuộc hợp đồng thì `UPDATE` số ngay trước `commit`; closure lỗi hoặc panic thì hoàn tác cả số.
- **Đổi hay không đổi dữ liệu** do SQLite đếm, không do người viết nghiệp vụ khai: `Connection::total_changes()` trước và sau closure. Đã chạy thử (SQLite 3.53.1): `INSERT` 5 hàng đếm 5; `DELETE FROM t` không `WHERE` (đường cắt bảng) vẫn đếm 5; `INSERT OR REPLACE` đếm 1; `UPDATE` không đổi giá trị vẫn đếm 1. Nên bản thân `total_changes` không bỏ sót; sai thì sai về phía tăng thừa. **Sửa 12/12 (người duyệt kế hoạch ở PR #183):** một câu SQL bị hoàn tác (ví dụ chèn hai hàng vào `event_consumers`, hàng thứ hai trùng khóa, closure bắt lỗi rồi sửa một Truyện) bắn hook cho hàng đầu nhưng `total_changes` không đếm câu đó; phép trừ thuần "tổng trừ số lần hook" cho 0 và che thay đổi dữ liệu thật. Nên không dùng phép trừ thuần (xem quy tắc tăng ở dưới).
- **Bảng không tính** (chỉ biên nhận và vận hành, không phải dữ liệu trong gói): `workspace_marks`, `schema_migrations`, `scope_heads`, `backup_publications`, `op_jobs`, `op_attempts`, `op_item_results`, `import_receipts`, `event_consumers`, `core_events`. Giao dịch mà **mọi** hàng đổi đều thuộc tập này thì không tăng; chỉ cần **một** hàng ngoài tập là tăng. **Quy tắc tăng:** tăng mốc nếu (a) `update_hook` báo một hàng đổi ở bảng **ngoài** tập, hoặc (b) `total_changes` tăng nhiều hơn số lần hook bắn ở bảng **trong** tập. Vế (b) giữ cho `DELETE FROM` không `WHERE` vẫn tính, vì SQLite có thể dùng tối ưu cắt bảng mà không bắn hook (TL chưa kiểm; người làm xác nhận bằng ca 15 và ca 23). Hook dùng `update_hook` của `rusqlite` (feature `hooks`, thêm vào `Cargo.toml` gốc; người làm xác nhận bản dựng Windows và `bundled` vẫn dựng được, không thì **dừng và hỏi**). Hook bắn cho một câu về sau bị hoàn tác ở bảng ngoài tập chỉ làm tăng thừa, nên an toàn; ở bảng trong tập thì vế (b) xử lý. Còn đường nào làm thiếu thì dừng và hỏi. `prune_core_events` và `prune_history` thuộc hai phía khác nhau: dọn `core_events` không tăng, dọn revision tăng.
- **Bổ sung cho ca 23 (chủ dự án xác nhận 12/12).** Tăng cả khi `total_changes` dương và SQLite authorizer đã nhận diện `DELETE` trên bảng ngoài tập không tính. Ví dụ: một callback vận hành từ câu `ABORT`, sau đó `Clear` xóa một hàng dữ liệu mà không bắn hook. Delta 1 vẫn cấp mốc 42 → 43. [Kế hoạch cập nhật](https://github.com/nguyenvanhoang0/Lilikan/pull/183#issuecomment-7654640396)
- **Gieo số khi nâng cấp** (migration `workspace/nen/0009_n1_moc_workspace.sql`): bảng `workspace_marks` một hàng; số khởi đầu là lớn nhất của `scope_heads.commit_seq` và `backup_publications.snapshot_commit_seq` đang có (0 nếu rỗng), để số kế tiếp không trùng mốc nào đã dùng. Không dùng trigger.
- **Kho cũ chỉ đọc (duyệt vòng 1 #183).** Kho chưa ghi sổ `nen/0009` đọc mốc từ công thức gieo trong cùng giao dịch đọc. Có sổ `0009` thì đọc mốc đã lưu. Ví dụ: kho cũ chỉ đọc có phạm vi 41 và thế hệ 43 → đọc 43 với lược đồ và sổ nguyên vẹn.
- **Phục hồi nguyên Workspace từ bản cũ** (số có thể lùi) nằm ngoài phiếu này. P-A16 đối chiếu thế hệ bằng bảng `backup_publications` của chính kho, không bằng số đọc từ thư mục gói.
- **Nối với P-A15 ở P-A16.** P-A15 gộp trước với nguồn tạm qua đúng một hàm `read_workspace_mark(tx)`. Bước đầu của P-A16 đổi thân hàm đó sang `workspace_commit_seq` của phiếu này và xóa nguồn tạm, kèm ca kiểm nguồn tạm không còn. Phiếu này không chạm `package/`.

## Bất biến

1. **Tăng đúng một lần mỗi giao dịch có đổi dữ liệu.** Ví dụ: mốc 41; một lượt chèn 3 revision và sửa 2 hàng → 42. Một lượt xóa 40 hàng ảnh nháp → 42 → 43.
2. **Không đổi dữ liệu thì không tăng.** Ví dụ: mốc 42; ghi thế hệ sao lưu 41 vào `backup_publications`, thêm 2 hàng `op_attempts`, chạy `prune_core_events` → vẫn 42. Lượt không ghi gì → 42. Lô nhập chỉ ghi biên nhận `keep_local` ở mốc 1 → vẫn 1. Lượt vừa sửa một revision vừa ghi biên nhận → 43.
3. **Hoàn tác không để lại dấu.** Ví dụ: mốc 41; closure ghi 2 hàng rồi trả `input.invalid` (hoặc panic) → 41, không hàng nào; lượt thành công kế tiếp → 42, không nhảy số.
4. **Số và dữ liệu cùng bền hoặc cùng mất.** Ví dụ: ngắt sau commit → mở lại thấy mốc 42 và đủ hàng; ngắt trước commit → mốc 41 và không có hàng của lượt đó. Không bao giờ thấy dữ liệu của 42 mà mốc 41.
5. **Chỉ tăng, không dùng lại số.** Ví dụ: kho `0008` có `scope_heads` lớn nhất 41 và `snapshot_commit_seq` lớn nhất 43 → sau nâng cấp mốc 43, lượt ghi đầu → 44. Kho rỗng → 0, lượt ghi đầu → 1.
6. **Đọc nhất quán với dữ liệu.** `workspace_commit_seq(tx)` đọc trong giao dịch đọc cho đúng số của dữ liệu cùng giao dịch. Ví dụ: giao dịch đọc mở ở 42, lượt ghi khác commit 43 xen giữa → giao dịch đọc vẫn thấy 42 và dữ liệu của 42.
7. **Chỉ Workspace.** Ví dụ: ghi `journal.sqlite3` hoặc `index.sqlite3` không đổi mốc Workspace.
8. **Mọi đường ghi Workspace đều đi qua chỗ tăng.** Ví dụ: ghi qua N2 (tạo phạm vi), N3 (lưu Doc), N4 (`prune_history` thật, không phát sự kiện) đều làm mốc tăng đúng 1; đường nhập gói thật nghiệm thu ở [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md) ca 5 (luồng N9 chưa có ở `main`), ở đây kiểm bằng ca 21. Bộ chạy migration chạy giao dịch riêng của nó và **không** tăng mốc (ngoài phép gieo ở `0009`).
9. **Đường cắt bảng và thay thế vẫn tính.** Ví dụ: `DELETE FROM` bảng dữ liệu không có `WHERE`, và `INSERT OR REPLACE` đè một hàng → mỗi lượt tăng 1.
10. **Tăng thừa chấp nhận, thiếu không.** Ví dụ: `UPDATE` đặt lại đúng giá trị cũ ở một hàng dữ liệu → tăng; không có ca nào đổi một hàng dữ liệu mà mốc đứng yên, kể cả khi trước đó trong cùng giao dịch có câu ghi bảng không tính bị hoàn tác. Ví dụ: closure chèn hai hàng vào `event_consumers` (hàng hai trùng khóa, bắt lỗi), rồi sửa một Truyện → 42 lên 43.
11. **Bản cũ mở kho mới thì từ chối.** Kho ở `0009` mở bằng bản chỉ biết `0008` → `vault.format_newer`, không ghi. Kho nâng cấp và kho mới cùng lược đồ.

## Bảng ca

| # | Ca | Kết quả bắt buộc |
|---|---|---|
| 1 | Mốc 41; một lượt chèn 3 revision, sửa 2 hàng | Mốc 42; đủ 5 thay đổi |
| 2 | Mốc 42; ghi `backup_publications`, `op_jobs`, `op_attempts`, `event_consumers` trong một lượt | Mốc 42 |
| 3 | Mốc 42; chạy `prune_core_events` xóa các sự kiện cũ | Mốc 42 |
| 4 | Mốc 42; lượt chỉ đọc, và lượt ghi mà closure không đổi hàng nào | Mốc 42 |
| 5 | Mốc 42; một lượt sửa revision và ghi biên nhận sao lưu | Mốc 43 |
| 6 | Mốc 41; closure ghi 2 hàng rồi trả lỗi | Mốc 41; không hàng nào |
| 7 | Mốc 41; closure ghi rồi panic | Mốc 41; kết nối trả về hàng ghi, lượt kế tiếp thành công → 42 |
| 8 | Ngắt sau commit (điểm ngắt P-A14), mở lại | Mốc và hàng của lượt đó đều có |
| 9 | Ngắt trước commit, mở lại | Mốc cũ; không hàng của lượt đó |
| 10 | Nâng kho `0008` có `scope_heads` 41 và `snapshot_commit_seq` 43 | Mốc 43; lượt ghi đầu → 44 |
| 11 | Nâng kho `0008` rỗng; dựng kho mới thẳng `0009` | Mốc 0 rồi 1; lược đồ hai đường giống nhau |
| 12 | Giao dịch đọc mở ở 42, commit 43 xen giữa | Đọc vẫn 42 và dữ liệu 42 |
| 13 | Ghi `journal.sqlite3` và `index.sqlite3` | Mốc Workspace không đổi |
| 14 | `prune_history` thật xóa 1 revision, không phát sự kiện | Mốc +1 |
| 15 | `DELETE FROM` không `WHERE` một bảng dữ liệu; `INSERT OR REPLACE` đè một hàng | Mỗi lượt +1 |
| 16 | `UPDATE` đặt lại đúng giá trị cũ ở một hàng dữ liệu | +1 (tăng thừa chấp nhận) |
| 17 | Ghi qua N2 và N3 | Mỗi lượt +1 |
| 18 | Mở kho `0009` bằng bản chỉ biết `0008` | `vault.format_newer`; không ghi |
| 19 | Ngắt giữa migration `0009` (lỗi giả sau khi tạo bảng, trước khi gieo số) | Kho còn ở `0008`; mở lại nâng được |
| 20 | Kho `0008` chỉ đọc có mốc phạm vi 41 và mốc thế hệ 43; kho `0009` chỉ đọc | `0008` đọc được 43 trong cùng giao dịch đọc, byte tệp và sổ giữ nguyên. `0009` đọc mốc đã lưu; thiếu bảng hoặc hàng mốc trả `db.integrity`. |
| 21 | Một `Vault::write` ghi ba bảng dữ liệu qua nhiều lô (khuôn của lượt nhập); rồi một lượt chạy lại không đổi dữ liệu | Lượt đầu +1; lượt lặp giữ nguyên |
| 22 | Closure chèn hai hàng `event_consumers` (hàng hai trùng khóa, `ABORT`, closure bắt lỗi), rồi sửa một Truyện | Mốc 42 → 43 (người duyệt kế hoạch #183) |
| 23 | Giống ca 22 nhưng bước sau là `DELETE FROM` không `WHERE` một bảng dữ liệu | +1 (tối ưu cắt bảng không làm hụt mốc) |

Ca 7 và 8 đến 9 dùng điểm ngắt và đồng hồ thử của P-A14; ca 19 dùng lỗi giả của bộ chạy hoặc điểm ngắt.

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/nen/0009_n1_moc_workspace.sql` (mới); `docs/phat-trien/sqlite/so_chu_so_huu.toml` (khai `workspace_marks`, chủ `n1`); `Cargo.toml` gốc (chỉ thêm feature `hooks` cho `rusqlite`); `crates/lilikan-core/src/foundation/n1_vault/storage/` (`Vault::write`, hook, hàm đọc `workspace_commit_seq`, bộ thử). Không chạm `package/` (P-A15), `modules/`, `app/`, `src-tauri/`, và không sửa `0001` đến `0008`. [P-C11](P-C11-cap-nhat-fts5-sau-khi-ghi.md) có ngoại lệ hẹp ở cùng tệp `storage/mod.rs` (struct `VaultStorage`, chỗ gắn trạng thái N5); hai bên khác vùng, PR gộp sau gộp `main` vào nhánh trước.

## Hợp đồng

Không đổi. `workspace_commit_seq(tx)` là hàm nội bộ của lõi; không lên IPC.

## Dữ liệu

Bảng mới `workspace_marks` (một hàng cố định, `commit_seq INTEGER NOT NULL` không âm), migration `0009`. Phục hồi khi lỗi: bất biến 4 và ca 19.

## Miền hỗ trợ

- Trong miền: kho do chính app tạo (MHT-02); một tiến trình giữ một đối tượng kho cho mỗi đường dẫn nên có một hàng ghi Workspace (MHT-05).
- **Ngoài miền:** hai tiến trình cùng ghi một Workspace; sửa `workspace.sqlite3` bằng công cụ ngoài; phục hồi nguyên Workspace từ bản cũ (số lùi); mốc theo phạm vi; migration của mô-đun đổi dữ liệu người dùng.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế N1: ca đỏ cho 23 ô; liệt kê mọi đường ghi Workspace hiện có và chỉ ra chúng đều qua `Vault::write` hoặc bộ chạy migration; nếu `hooks` không dựng được trên Windows thì dừng và hỏi)
- [x] Migration `0009` và ca 10, 11, 18, 19
- [x] Tăng trong `Vault::write`, bảng không tính: ca 1 đến 9, 12 đến 17, 20
- [x] Ghi Bàn giao (nêu hàm đọc `workspace_commit_seq`, bảng không tính, điều kiện P-A16 phải nối)

## Nghiệm thu

- [x] 23 ca có bộ thử, đỏ trước khi sửa
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt, `kiem_tra.py` đạt, CI xanh (cả Windows)
- [x] Bàn giao nêu rõ P-A16 phải đổi thân `read_workspace_mark` và xóa nguồn tạm

## Không làm

Mốc theo phạm vi và cập nhật `scope_heads`; trigger; đổi `package/` hay hàm `read_workspace_mark` của P-A15; phục hồi nguyên Workspace; bù mốc cho gói đã công bố từ trước (chưa có thế hệ nào ngoài dữ liệu mẫu).

## Bàn giao

- **Đã đọc** 6/6 mục sửa góp ý. Trước đó đã đọc 12/12 mục bắt đầu, 3/3 mục phiếu, 1/1 mục Rust và 5/5 mục tiếp tục. Đối chiếu quyết định #171, #183, #184, duyệt vòng 1 và rà soát TL. Tra P-A18 ca 4, 20, sổ chủ sở hữu và DDL 0009 để kiểm B1, B2.
- **Đã xong** `Vault::write` cấp mốc trước commit. Biên nhận nhập `keep_local` giữ mốc. `workspace_commit_seq(tx)` đọc mốc theo sổ `nen/0009` trong giao dịch của bên gọi. Kho cũ chỉ đọc dùng công thức gieo của 0009, còn kho đã ghi sổ 0009 thiếu dấu trả `db.integrity`.
- **Bảng không tính** `workspace_marks`, `schema_migrations`, `scope_heads`, `backup_publications`, `op_jobs`, `op_attempts`, `op_item_results`, `import_receipts`, `event_consumers`, `core_events`.
- **Kiểm** `cargo test --locked -p lilikan-core --lib workspace_marks` trên `12bfb1f` với bộ thử mới đỏ B1 (2 thay vì 1) và B2 (`db.integrity` thay vì 43). Sau sửa, 28 bộ thử đạt. Ca kề kiểm lô có dữ liệu, kho chỉ đọc rỗng hai nguồn và kho đã ghi sổ 0009 thiếu dấu. Fmt, Clippy lõi, DDL, hợp đồng và tools đạt. Bộ workspace trên CI Linux và Windows của PR.
- **Còn mở** P-A16 đổi thân `read_workspace_mark(tx)` sang `workspace_commit_seq(tx)` và xóa nguồn tạm. P-A26 đã nghiệm thu luồng nhập N9 thật ở ca 5 (PR #266, `c60aa19`; chuyển từ P-A18 ca 20 khi P-A18 tách thành A18, A25, A26).
- **Tiêu hao** Chưa có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất. 3 phiên.

**Đường ghi Workspace trên `2e6bf55`**

- N1 `initialize_info`, `enqueue_job`, `run_job` (3), `register_event_consumer`, `prune_core_events`.
- N2 `lib_story_create`, `lib_volume_create`, `lib_volume_delete`, `lib_chapter_create`, `lib_chapter_move`.
- N3 `ed_doc_create`, `ed_doc_open`, `ed_doc_save`, `with_restore`, `ed_resume_set`.
- N4 `ver_create`, `ver_set_main`, `prune_history`. N5 `update_batch`.
- N6 `cfg_kit_apply` (2), `cfg_local_set`, `cfg_module_set`.

25 điểm gọi `Vault::write`. `open_file` gọi `migration::apply` với giao dịch riêng.

**Câu hỏi cho chủ dự án**

Không có.
