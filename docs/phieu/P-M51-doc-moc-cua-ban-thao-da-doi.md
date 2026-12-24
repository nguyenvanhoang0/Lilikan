# P-M51 · Đăng và đối chiếu bản dịch dùng được mốc viết trước khi dời bản thảo

- **Tạo lúc** 2026-12-23 09:40 (UTC+07:00)
- **Ảnh hưởng đến** ghi lần đăng và kho Chương của M9 ([P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md)), nạp gói của M10 ([P-M38](P-M38-codec-goi-doi-chieu-ban-dich.md)).
- **Bản sửa của** Không có. Câu hỏi 1 ở vòng duyệt 1 của [P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md) (#604); chủ dự án đồng ý mở phiếu 23/12 09:08. Sửa 23/12 (TL, chủ dự án đồng ý 14:01): Hạng Cơ chế và dòng Ngoài miền để qua cổng nhận việc; thêm ca 7. Sửa 23/12 (TL) theo mô phỏng [#666](https://github.com/nguyenvanhoang0/Lilikan/pull/666), chủ dự án đồng ý 19:04: mở kiểu `Revision` cùng hai hàm đọc, cách đưa lịch sử vào câu SQL của kho Chương, ca 3–6.

- **Làn** D · **Bước** Đợt 3 (7F) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N10) · **Mô phỏng** #666 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md) đã gộp 23/12 #604: quy tắc đọc ở Bất biến 2, hàm N4); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M51`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A52-doi-ban-thao-doc-lap-vao-truyen.md` | Bất biến | 31–39 | 357 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 229–281 | 229–281 | 162 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 217–258 | 217–258 | 250 |
| 4 | `crates/lilikan-core/src/modules/m10_tr/codec.rs` | dòng 549–585 | 549–585 | 87 |
| 5 | `crates/lilikan-core/src/foundation/n4_versions/relocation.rs` | dòng 12–53 | 12–53 | 219 |
| 6 | `crates/lilikan-core/src/foundation/n4_versions/mod.rs` | dòng 44–59 | 44–59 | 57 |
| 7 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 179–205 | 179–205 | 83 |
| 8 | `crates/lilikan-core/src/foundation/n4_versions/list.rs` | dòng 170–180 | 170–180 | 59 |

Hàm đọc của N4: `find_visible_revision` cho một revision, `history_contexts` cho câu SQL đọc nhiều dòng. Trước P-M51, cả hai chỉ mở trong `foundation`. Dựng ca «dời rồi thành Chương»: `lib_draft_move` rồi `lib_draft_to_chapter`, mẫu ở `n2_library/tests/drafts/draft_move.rs:752-794`; phục hồi và nhập gói kèm M10: `restore_with_m10`, `import_with_m10` ở `m10_tr/tests/codec.rs`.

## Mục tiêu

Bản thảo độc lập «Cảnh đoàn tụ» có revision r5, được dời vào «Mùa gió chướng» rồi thành Chương 12, chưa sửa thêm chữ nào. Tác giả xác nhận Sẵn sàng đăng ở r5 rồi ghi lần đăng với r5: cả hai được nhận, Chương 12 rời kho chờ đăng.

## Nguyên nhân

Revision viết trước khi dời giữ ngữ cảnh Thư viện (P-A52 Bất biến 2). Ba chỗ của M9, M10 lại đòi `doc_revisions.context_id` bằng đúng ngữ cảnh của Truyện, nên báo revision không thuộc Chương. Chỗ kiểm revision khi xác nhận mốc ở `n2_library/progress.rs` đã dùng hàm N4 từ P-A52, không sửa.

## Bất biến

1. **Một quy tắc đọc.** M9, M10 dùng hàm đọc revision của N4 mà P-A52 đã đặt, không viết lại điều kiện. Từ ngữ cảnh chính của Truyện đang sở hữu Doc, revision cũ của **đúng Doc đó** ở Thư viện là hợp lệ.
2. **Không nới cho nơi khác.** Truyện khác, nhánh khác, Doc khác vẫn bị từ chối bằng đúng mã và trường như hiện nay. Phần «nhánh» đã có ca ở P-A52 (`hides_moved_history_from_other_docs_and_branches`), phiếu này gọi đúng hàm đó nên không lặp lại.
3. **Thứ tự mới, cũ giữ như một dòng.** So «bản cập nhật chờ đăng» giữa revision trước và sau khi dời theo `version_no` rồi thứ tự ghi, như revision cùng ngữ cảnh.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | hai lượt đều ghi; nhóm chưa đăng và nhóm bản cập nhật chờ đăng đều 0 Chương |
| 2 | Đăng r5, sửa thành r9, xác nhận Sẵn sàng đăng r9 | Chương 12 ở nhóm bản cập nhật chờ đăng |
| 3 | Truyện B ghi lần đăng với r5 của Chương 12 thuộc Truyện A | `notfound.object`, không ghi |
| 3b | Gói có bản dịch ở ngữ cảnh chính của Truyện B, nguồn là r5 của Doc thuộc Truyện A | `io.unreadable`, không ghi |
| 4 | Lần đăng của Chương 12 với revision của một Doc khác **còn ở Thư viện** | `input.invalid` ở `revisions` |
| 5 | Bản dịch gắn nguồn r5, sao lưu Truyện rồi phục hồi vào kho mới; và nhập gói vào kho đã có Thư viện riêng | cả hai đường đạt, nguồn vẫn là r5 |
| 6 | Như ca 1 sau khi **nhập gói** Truyện vào kho đã có Thư viện riêng (chỉ đường này đổi ID Thư viện, qua `library_aliases`) | như ca 1 |
| 7 | Xác nhận Xong nháp ở r5 qua `lib_progress_confirm` | ghi (hồi quy của P-A52) |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/`, `crates/lilikan-core/src/modules/m10_tr/` và bộ thử của hai mô-đun. Ở N4 chỉ mở tầm nhìn `pub(crate)`, không đổi cách tính, cho đúng ba chỗ: `find_visible_revision`, `history_contexts` và kiểu `Revision` (các trường giữ `pub(super)`; mở hàm mà không mở kiểu thì vướng lint `private_interfaces`). Không mở `move_head`. Không migration.

## Hợp đồng

Không đổi hàm công khai, lệnh, mã lỗi hay định dạng gói.

**Kho Chương (`summary.rs`)** là một câu SQL cho mọi Chương, còn `history_contexts` trả một cặp cho một Doc. Đọc trước các `doc_id` của mốc Sẵn sàng đăng hiện hành, gọi `history_contexts` cho từng Doc, truyền bảng `(doc_id, context_id)` vào câu chính bằng một tham số JSON (`json_each`), thay điều kiện `bound.context_id = candidate.context_id`. Không bỏ hẳn điều kiện này: codec của M9 (P-M36) sẽ đưa lần đăng vào kho mà không qua kiểm lúc ghi.

## Miền hỗ trợ

MHT-13; bản thảo dời một lần từ Thư viện vào Truyện. Ngoài miền: dời giữa hai Truyện, dời ngược về Thư viện.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] M9, M10, Bàn giao

## Nghiệm thu

- [x] Tám ca của Bảng ca đạt; ca 1, 2, 5, 6 đỏ trước khi sửa, ca 3, 3b, 4, 7 là hồi quy.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #686, duyệt vòng 1 Đạt, CI xanh, gộp `fbad0ba` 23/12)

## Không làm

Chuyển dữ liệu mô-đun của bản thảo khi dời (P-A52 vẫn chặn); trích dẫn Wiki ở Thư viện; dời giữa hai Truyện.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 tiếp tục, 8/8 mục phiếu, 1/1 Rust. Đọc thêm phạm vi, hợp đồng, Bảng ca và nghiệm thu P-M51, #666 và quyết định #686 để chốt ca. Tra SO_HUU, mã lỗi, lệnh, mẫu PR và quy trình CI để kiểm phạm vi. Tra bộ thử M9, M10, moved_draft.rs, revision_order.rs, chữ ký N2/N3 và đoạn kiểm Thư viện ở import/apply.rs để dựng dữ liệu. Tra setup_env.sh, quick_check.py, check_phieu_doc.py và cấu hình Cargo để chạy kiểm.
- **Đã xong** M9 và M10 đọc qua N4. Ở làn A chỉ mở hai hàm đọc và kiểu Revision theo phiếu. Giữ nguyên trường, move_head, DDL và định dạng gói.
- **Điều kiện duyệt kế hoạch** 3b kiểm mốc nguồn A tồn tại trước khi nạp liên kết B, lỗi đúng mốc và không ghi. Ca 2 kiểm hai Doc trong cùng truy vấn, đổi hex sang BLOB và đối chiếu cả hai mốc với lịch sử riêng của Doc. Ca 1 giữ Chương, ngôn ngữ, Doc duy nhất và vai trò chính, kiểm hai nhóm chờ rỗng. Ca 5 tách phục hồi và nhập. Ca 5 nhập và ca 6 kiểm ID Thư viện đích khác nguồn và r5 đã đổi ngữ cảnh.
- **Kiểm** Mã cũ đỏ ca 1, 2, 5 (hai đường), 6. Hồi quy 3, 3b, 4, 7 và ca kề 1 xanh từ đầu. Sau sửa đạt 10/10. SQLite 2.370, hợp đồng 506, pnpm check, lint, format:check đạt. Cargo fmt, Clippy, test và mọi tools/check_*.py đạt sau khi cập nhật khoảng dòng mục lục theo mã mới. Máy thiếu sudo nên dùng môi trường có sẵn.
- **Còn mở** Theo dõi CI trên PR và duyệt mã. MHT-13, chỉ dời một lần từ Thư viện vào Truyện.
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau hay đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không có.
