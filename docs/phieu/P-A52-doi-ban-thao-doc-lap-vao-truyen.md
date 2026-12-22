# P-A52 · Dời bản thảo độc lập vào Truyện, giữ ID và lịch sử (lõi)

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** [P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md), chỉ mục Tìm kiếm, sao lưu theo Truyện, thống kê phiên viết.
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-02 của PR #532 (rà soát app 21/12 20:44, #521). Ở v0 chưa có thao tác nào dời Doc giữa hai phạm vi (ghi nhận ở P-C12, P-C15). Sửa 22/12 (TL) theo mô phỏng #575, chủ dự án đồng ý 20:03: cách đọc lịch sử sau khi dời, mã lỗi quyền sửa, dữ liệu mô-đun, nhập lại gói cũ, cách ghi lượt dời.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N4) · **Mô phỏng** #575 đã duyệt 22/12 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** — ([P-A51](P-A51-danh-sach-ban-thao-va-tao-chuong.md) đã gộp 22/12 #582); **Mở khóa** [P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md)

## Mục lục đọc

**10 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A52`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql` | dòng 28–100 | 28–100 | 424 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` | dòng 23–170 | 23–170 | 741 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 105–165 | 105–165 | 233 |
| 4 | `crates/lilikan-core/src/foundation/n4_versions/storage.rs` | dòng 118–128 | 118–128 | 36 |
| 5 | `crates/lilikan-core/src/foundation/n4_versions/list.rs` | dòng 120–187 | 120–187 | 202 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 518–538 | 518–538 | 82 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 169–205 | 169–205 | 142 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/draft_placement.rs` | dòng 13–76 | 13–76 | 172 |
| 9 | `crates/lilikan-core/src/foundation/n2_library/structure.rs` | dòng 24–124 | 24–124 | 269 |
| 10 | `crates/lilikan-core/src/foundation/n5_search/doc.rs` | dòng 26–52 | 26–52 | 61 |

## Mục tiêu

Bản thảo độc lập «Cảnh đoàn tụ» có 8 revision, một mốc ghim và điểm Viết tiếp ở đoạn 5. Dời vào Quyển 2 của «Mùa gió chướng»: bản thảo rời danh sách của Thư viện, có trong danh sách của Quyển 2, cùng `doc_id`, đủ 8 revision và mốc ghim, mở lại đúng đoạn 5. Chưa thành Chương.

## Bất biến

1. **Một Doc, một chỗ.** Sau khi dời, đầu Doc (`doc_heads`, `doc_version_tips`) và vị trí chỉ còn ở ngữ cảnh chính của Truyện đích. Không có trạng thái Doc mở được ở cả hai nơi.
2. **Lịch sử không bị sửa.** `doc_revisions` có trigger cấm sửa và giữ `context_id` cũ: revision trước khi dời vẫn ghi ngữ cảnh Thư viện, đọc được từ ngữ cảnh mới. Mốc, ghim, phiên bản và bản chính giữ nguyên. **Quy tắc đọc** (một hàm N4 dùng chung cho danh sách lịch sử, so sánh, khôi phục và Viết tiếp: `read_source`, `query_history`, `can_resume_at`): từ ngữ cảnh chính của Truyện đang sở hữu Doc, nhận thêm revision của **đúng Doc đó** ở ngữ cảnh Thư viện khi Doc không còn đầu ở Thư viện. Ngữ cảnh Thư viện tra qua `library_aliases` khi kho được phục hồi. Không mở lẫn giữa các nhánh, không áp cho Doc khác. Không migration.
3. **Đổi chủ phạm vi.** `objects.owner_scope_id` của Doc chuyển sang Truyện qua ca dùng của N1, cùng giao dịch. Bản sao lưu Truyện sau đó mang đủ Doc và lịch sử; gói «mục Thư viện» cũ của Doc vẫn đọc được.
4. **Dữ liệu trỏ theo ngữ cảnh đi theo.** Neo, ghi chú, điểm Viết tiếp và mọi bảng có `context_id` gắn với Doc chuyển hoặc đọc đúng ở ngữ cảnh mới. Kế hoạch liệt kê đủ từng bảng (nền và mô-đun) và cách xử lý từng bảng; bảng của mô-đun: v0 **không chuyển**. Còn dòng mô-đun gắn với Doc hoặc neo của Doc ở ngữ cảnh Thư viện thì từ chối `conflict.state`, nêu mô-đun trong lỗi, không ghi gì. Chuyển dữ liệu mô-đun để phiếu sau.
5. **Không dời khi đang có quyền sửa chưa chốt.** Ca dùng đi qua `Editor` và giữ khóa quyền sửa suốt giao dịch. Còn khung nào giữ quyền sửa Doc thì `conflict.edit_rights`. Không ai giữ quyền nhưng còn bản cứu chưa xử lý (`local_rescue_buffers`) thì `conflict.state`. Cả hai không ghi gì.
6. **Hoặc xong hết, hoặc không gì.** Một giao dịch; ngắt giữa chừng thì mở lại vẫn ở Thư viện, đủ dữ liệu.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu, sau khi mở lại kho |
| 2 | Ngắt trước commit | bản thảo còn nguyên ở Thư viện |
| 3 | Gửi lại cùng `op_id` | một lần dời, một sự kiện |
| 4 | Khung khác còn quyền sửa | `conflict.edit_rights`, không ghi |
| 5 | Quyển của Truyện khác; Truyện đã Lưu trữ | `input.invalid` (`volume_id`); `notfound.archived` |
| 6 | Khôi phục mốc có từ trước khi dời | mở được, tạo revision mới ở ngữ cảnh Truyện |
| 7 | So sánh revision trước và sau khi dời | so được |
| 8 | Sao lưu Truyện rồi phục hồi vào kho trống | đủ Doc, 8 revision, mốc ghim |
| 9 | Cập nhật chỉ mục sau khi dời | tìm trong Truyện ra; tìm ở phạm vi Thư viện không ra bản cũ |
| 10 | Dời rồi Tạo Chương từ bản thảo | Chương dùng cùng Doc, đủ lịch sử |
| 11 | Nhập lại gói «mục Thư viện» cũ của Doc sau khi dời | Giữ bản kho: Doc vẫn ở Truyện. Sao chép: Doc mới, ID mới. Lấy bản gói: `conflict.state`, không ghi (đó là dời ngược, ngoài phiếu) |
| 12 | Điểm Viết tiếp trỏ một revision không phải bản mới nhất | dời xong vẫn mở đúng chỗ đó |
| 13 | Gửi lại cùng `op_id` với Truyện hoặc Quyển khác | `conflict.state`, không ghi |
| 14 | Còn bản cứu chưa xử lý, không ai giữ quyền sửa | `conflict.state`, không ghi |
| 15 | Đọc lịch sử của một Doc khác, hoặc từ một nhánh khác của cùng Truyện | không thấy revision Thư viện của Doc đã dời |
| 16 | Còn dữ liệu mô-đun gắn neo của Doc ở Thư viện | `conflict.state` nêu tên mô-đun, không ghi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`, `n3_editor/`, `n4_versions/`, phần `n1_vault/object_registry.rs` cho đổi phạm vi sở hữu, `n1_vault/import/` (chỉ ca 11: gói và kho khác chủ), và bộ chiếu Doc ở `n5_search/doc.rs` (hiện chưa nghe `structure.moved`). Cần chạm mô-đun hay migration thì hỏi trên PR và chờ TL trả lời, kể cả khi không nộp kế hoạch.

## Hợp đồng

- **`lib_draft_move`** (mutation): Req `{ op_id, doc_id, from_context_id, story_id, volume_id? }`; Res `{ context_id }` là ngữ cảnh chính của Truyện đích. V0 chỉ nhận nguồn là Bản thảo độc lập của Thư viện; nguồn khác trả `input.invalid` (`from_context_id`).
- Ghi một lượt `move` sẵn có trong `structure_ops`, một mục loại `doc`, trước và sau gồm ngữ cảnh và chỗ đặt; gửi lại thì so cả Doc lẫn đích. Kế hoạch kiểm rằng đường Hoàn tác hiện có không đọc nhầm mục này.
- Đặt ở cuối chỗ chứa. Phát `structure.moved` với `object_kind = "doc"`, payload `{ op_id, from_context_id, to_context_id, volume_id }`, để bộ chiếu chỉ mục bỏ bản cũ và lập bản mới.
- Thống kê phiên đã ghi giữ phạm vi lúc viết (09, dòng «Chi tiết phiên giữ phạm vi tại lúc viết»); không chuyển lịch sử phiên.

## Điểm nối

- [P-A51](P-A51-danh-sach-ban-thao-va-tao-chuong.md) → `lib_draft_list(vault, LibDraftListReq { context_id, volume_id, offset, limit })` ở `n2_library/drafts.rs`: danh sách của ca 1; Thư viện hay Truyện phân biệt bằng `context_id`. `lib_draft_to_chapter` cùng tệp: ca 10; hàm chỉ nhận `context_id` là ngữ cảnh chính của Truyện và ghi lượt `chapter_from_doc`, dùng làm khuôn cho so lại khi gửi lại (`replay`).
- `draft_placement.rs` → `require_draft_volume` (kiểm Quyển thuộc Truyện đích, ca 5), `place_draft_in_volume`, `draft_sort_key` (đặt cuối chỗ chứa).
- `structure.rs` → `record_changes` với `Change` để ghi lượt `move`.
- Bộ thử có sẵn: `n2_library/tests/drafts.rs` (`draft`, `library`, `list`, `revisions`, `save` là hàm dựng dùng lại được).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; một bản thảo độc lập mỗi lượt, Doc loại `prose`.
- Ngoài miền: dời nhiều bản thảo cùng lúc; dời Doc loại khác (dàn ý, tư liệu, Doc thân).

## Tiến độ

- [x] Bảng đủ các bảng có `context_id` (tự động II không nộp kế hoạch; bảng ở thân PR #604)
- [x] Ca đỏ theo Bảng ca
- [x] Ca dùng dời và bộ chiếu
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười sáu ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (ca 10, 15 có thể là ca hồi quy; ca 7 phải đỏ).
- [ ] Các lệnh kiểm ở mục Lệnh của `AGENTS.md` đạt và CI xanh.

## Không làm

Dời giữa hai Truyện, dời ngược về Thư viện, Sao chép, Liên kết trích dẫn (hai lựa chọn này của Trang-thai §5 để phiếu sau); giao diện ([P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md)).

## Bàn giao

- **Đã đọc 10/10 mục phiếu**, 12/12 mục bước, ma-rust 1/1, mô phỏng #575. Đọc thêm vì Điểm nối không đủ: `n4_versions/{mod,main_version,restore,create,retention}.rs` (mọi nơi lọc revision theo ngữ cảnh), `import/{apply,reconcile,preview}.rs` (ca 11), `n5_search/target.rs`, `n3_editor/anchor.rs`, `contracts/doc_references.rs`.
- **Đã xong** — `lib_draft_move(&Editor, req, now)` ở `n2_library/draft_move.rs`. N4 có một quy tắc đọc `history_contexts` cho danh sách, so sánh, khôi phục, Viết tiếp, tạo phiên bản, nội dung mốc, chốt phiên, bản chính tự động, neo, tiến độ và xuất Chương. Phiên bản đổi chủ cùng Doc. Nhập gói mà chủ của Doc khác chủ trong kho: giữ bản kho, kể cả khi chưa có quyết định; Lấy bản gói bị từ chối trước khi tạo việc.
- **Ngoài Phạm vi sửa** — `contracts/doc_references.rs`: thêm hàm chỉ đọc nêu mô-đun còn giữ dữ liệu (ca 16), dùng lại sổ chủ sở hữu ở đó. `n1_vault/export/mod.rs`: một chỗ lọc ngữ cảnh, nếu giữ thì Chương tạo từ bản thảo vừa dời không xuất được.
- **Kiểm** — 23 ca mới. Bảng ca → bộ thử → đỏ hay hồi quy ở thân PR #604. Đạt fmt, clippy, hai bộ kiểm đặc tả, mọi `tools/check_*.py`, pnpm check, lint, format:check. `cargo test --workspace`: chỉ 3 ca `rebuild_faults` đỏ khi chạy bằng root, xanh khi chạy lại bằng người dùng thường. Sau lượt đó chỉ tách ca 7 thành bộ thử riêng và chạy lại nhóm P-A52. Không chạy Playwright (không đổi giao diện). Chờ CI.
- **Còn mở** — P-B60 nối lệnh Tauri và giao diện. `policy_exceptions` có `context_id` nhưng v0 chưa có nơi ghi, nên chưa chuyển.
- **Tiêu hao** — 1 phiên. Không có số đo hạn mức và ngữ cảnh.

**Câu hỏi cho TL:**

1. Ba chỗ của mô-đun vẫn lọc revision đúng ngữ cảnh, tôi chưa sửa vì phiếu yêu cầu hỏi trước: `m09_pub/records.rs:237` (ghi lần đăng), `m09_pub/summary.rs:200` (bản cập nhật chờ đăng), `m10_tr/codec.rs:566` (phục hồi nguồn dịch). Theo đọc mã, chưa chạy thử: Chương tạo từ bản thảo đã dời mà chưa lưu lần nào ở Truyện sẽ không ghi được lần đăng. Mở phiếu riêng cho M9, M10 hay cho sửa ở đây?
2. Ca 16: bảng mô-đun không có `context_id` (như `wiki_citations`) thì mọi dòng trỏ Doc đều chặn dời, kể cả hồ sơ Wiki của một Truyện trích bản thảo này. Giữ vậy không?
3. Lỗi ca 16 nêu mã mô-đun ở `fields[].field` với `reason_key = "in_use"` có sẵn. P-B60 cần chữ hiển thị cho mã này không?
