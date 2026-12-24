# P-A58 · Nhập gói: Sao chép Truyện mang đủ mốc Tiến độ, bản ghi con và nhóm Lưu trữ riêng

- **Tạo lúc** 2026-12-22 22:42 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói ([P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md)), màn nhập gói ([P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md)), Tiến độ của Truyện được chép, sao lưu sau khi chép.
- **Bản sửa của** Không có. TL thấy khi thử cho [P-A57](P-A57-gioi-han-sao-chep-va-tham-chieu-tuy-chon.md) (22/12 22:00); chủ dự án cho viết phiếu 22/12 22:25. Rà tiếp ra cùng một nguyên nhân ở các loại bản ghi khác, gom vào phiếu này.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — ([P-A43](P-A43-dinh-danh-ban-ghi-theo-loai-trong-goi.md), [P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md), [P-A54](P-A54-chup-du-so-va-nhom-luu-tru-cua-codec.md) đã gộp); **Mở khóa** phiếu nối màn nhập gói với lệnh thật (dự kiến)

## Mục lục đọc

**6 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A58`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 281–342 | 281–342 | 209 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 916–1029 | 916–1029 | 370 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/records.rs` | dòng 58–152 | 58–152 | 282 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/package/reader/identity.rs` | dòng 38–78 | 38–78 | 112 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/package/reader/references.rs` | dòng 243–315 | 243–315 | 223 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 179–267 | 179–267 | 285 |

## Mục tiêu

«Mùa gió chướng» có Chương 1 đã đánh dấu «nháp xong» và một Chương đã Lưu trữ. Tác giả nhập lại gói của Truyện này và chọn Sao chép. Bản sao có Chương 1 với mốc «nháp xong» gắn đúng revision của bản sao, và Chương đã Lưu trữ nằm trong lượt Lưu trữ riêng. Sao lưu được cả hai Truyện. Khôi phục Chương ở Truyện này không đụng Truyện kia.

## Nguyên nhân

Khi chép, `extend_copies` cấp ID mới cho con của đối tượng được chép. Nó chỉ biết trường cha của vài loại (Chương, Quyển, phiên bản, revision, neo…), còn lại coi trường cha là `owner_scope_id`. Loại có khóa chính UUID riêng mà không có trường đó thì không được cấp ID mới, trùng khóa với bản gốc và bị bỏ với `conflict.state` trong biên nhận. Lượt nhập vẫn báo xong.

TL đo trên `main` `dbff21f1`, một Truyện có mỗi loại một dòng, chọn Sao chép Truyện:

| Loại bản ghi | Trường cha | Hiện nay |
|---|---|---|
| `work_progress`, `chapter_note` | `chapter_id` | không chép |
| `doc_note` | `doc_id` | không chép |
| `policy_exception` | `context_id` hoặc `object_id` (cả hai thì chỉ chép một lần) | không chép |
| `kit_apply`, `asset_use` | `target_id` | không chép |
| `format_role_set` | `scope_id` | không chép; Doc bản sao dùng chung bộ của Truyện gốc |
| `archive_op` | `root_object_id` | không chép; mục của bản sao bị ghi vào **lượt Lưu trữ của Truyện gốc** |
| `relation_evidence` | `anchor_id` trong không gian `text_anchor` | cùng dạng, TL chưa dựng được ca |

Hậu quả của dòng `archive_op`: sau khi chép, sao lưu **cả hai Truyện** đều trả `io.unreadable` («Invalid archive item»), và khôi phục Chương ở Truyện gốc mở luôn Chương ở bản sao.

## Quyết định của TL

[Chủ dự án xác nhận](https://github.com/nguyenvanhoang0/Lilikan/pull/619#issuecomment-7975421844) và [TL bổ sung 23/12](https://github.com/nguyenvanhoang0/Lilikan/pull/619#issuecomment-7975607949).

- Tra không gian cha bằng `core_reference_kind`. Bằng chứng theo neo, ngoại lệ theo ngữ cảnh hoặc đối tượng như bảng trên. Đích hợp lệ ngoài phần chép giữ ID.
- Ba dạng quy tắc gồm có cha, gốc (`library`, `scope`, `story`) và khóa mượn (`branch_meta`). Ca 13 lấy loại từ `records.rs::table` và khóa từ lược đồ.
- `archive_op.undo_of_op_id` trống trong lượt Lưu trữ của gói. Đây là ca hồi quy.
- Ca 9 chặn cả khi `allow_partial`, không cần gọi xem trước. Kiểm thêm khi chép trực tiếp gốc có con và ca 14.
- P-A57 (#617) gộp trước. Sau khi lấy `main`, thêm ca xem trước báo ID con bị chặn kèm ID gốc bằng danh sách của P-A57. Nếu P-A57 chưa gộp thì báo TL, không mở hợp đồng mới.

## Bất biến

1. **Chép thì chép đủ.** Sao chép một đối tượng thì mọi bản ghi trong gói thuộc đối tượng đó có bản ở bản sao. Biên nhận không còn `conflict.state` cho bản ghi thuộc phạm vi được chép.
2. **Mỗi loại có quy tắc cha.** Mọi loại bản ghi có khóa chính UUID riêng khai trường cha tại một chỗ. Loại mới thêm vào `records.rs::table` mà thiếu quy tắc thì một bộ thử đỏ và nêu tên loại, không âm thầm bỏ.
3. **Tham chiếu đi theo bản sao.** Mốc Tiến độ của bản sao trỏ ngữ cảnh, Chương, Doc và revision của bản sao. `kit_apply.prev_apply_id`, `archive_op.undo_of_op_id`, `docs.format_set_id` cũng vậy. Bản gốc không đổi dòng nào.
4. **Nhóm Lưu trữ không trộn.** Một lượt trong `archive_ops` chỉ chứa mục của một bên. Bản sao có lượt riêng, đúng một mục `root`.
5. **Cha không được chép thì con giữ nguyên.** Bộ quy ước chữ của Thư viện mà Truyện dùng chung vẫn là một bộ.
6. **Đối tượng đã Lưu trữ đi cùng gốc khác.** Tác giả chỉ chọn Sao chép một mục là `child` của lượt Lưu trữ mà gốc của lượt không được chép: `conflict.state` trước lô ghi đầu, nêu ID của gốc. Không ghi gì.
7. **Ổn định khi chạy lại.** Cùng `job_id` sau khi ngắt cho cùng ID bản sao.
8. **Các lựa chọn khác giữ nguyên.** Giữ bản kho, Lấy bản gói, nhập lần đầu, phục hồi cho kết quả như trước.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, đọc lại sau khi mở lại kho | mốc của bản sao gắn đúng Chương và revision bản sao; mốc gốc không đổi |
| 2 | Sao lưu Truyện gốc và bản sao sau ca 1, rồi phục hồi từng gói vào kho trống | cả bốn lượt đạt |
| 3 | Khôi phục Chương đã Lưu trữ ở Truyện gốc; ở bản sao | chỉ Chương của bên đó mở lại |
| 4 | Lưu trữ một Quyển kèm hai Chương rồi chép Truyện | lượt của bản sao có một `root`, hai `child`, đều của bản sao |
| 5 | Truyện có mỗi loại trong bảng Nguyên nhân một dòng, chép Truyện | mỗi loại tăng đúng một dòng; biên nhận không có `conflict.state` |
| 6 | Hai lượt `kit_apply`, lượt sau trỏ lượt trước | chuỗi của bản sao không trỏ về bản gốc |
| 7 | Doc dùng bộ quy ước chữ của Thư viện; của Truyện | dùng chung bộ Thư viện; bản sao có bộ riêng |
| 8 | Chỉ chép một Chương có mốc Tiến độ | mốc đi theo Chương mới, cùng ngữ cảnh |
| 9 | Chỉ chép một Chương là `child` của lượt Lưu trữ Quyển | `conflict.state`, mọi bảng nghiệp vụ không đổi. Xem trước nêu ID con và ID Quyển trong danh sách P-A57 |
| 10 | Ngắt sau lô lõi rồi chạy lại cùng `job_id` | cùng ID, mỗi bản ghi một bản chép |
| 11 | Nhập vào kho chưa có Truyện gốc, chọn Sao chép | đủ bản ghi, đúng tham chiếu |
| 12 | Giữ bản kho; Lấy bản gói; nhập lần đầu; phục hồi, trên gói của ca 5 | như trước phiếu (hồi quy) |
| 13 | Bộ thử duyệt mọi loại ở `records.rs::table` | loại có khóa UUID riêng đều có quy tắc cha; thử bỏ một quy tắc thì đỏ |
| 14 | Chỉ chép Chương đã Lưu trữ là gốc của lượt riêng | Bản sao có lượt riêng đúng một `root`, không `conflict.state` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/`, bộ thử của thư mục. Cần chạm `package/` thì ghi lý do trong PR. Không sửa mô-đun, không migration.

## Hợp đồng

- Không lệnh, không mã lỗi mới, không đổi định dạng gói.
- Gợi ý từ bản thử của TL: khai trường cha cho chín loại ở `extend_copies` và thêm `prev_apply_id` vào `core_reference_kind` là đủ cho ca 1, 3, 5, 6 và lượt sao lưu ở ca 2. Bộ thử `import`, `package`, `restore`, `rebuild` hiện có vẫn đạt. Ca 9, 13 chưa có trong bản thử.
- [P-A57](P-A57-gioi-han-sao-chep-va-tham-chieu-tuy-chon.md) cùng sửa `reconcile.rs` và `apply.rs`: bên gộp sau lấy `main`. Ca 9 dùng chung chỗ kiểm «trước lô ghi đầu» với P-A57 nếu P-A57 gộp trước.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-13.
- Ngoài miền: sửa kho đã lỡ chép bằng bản cũ. Màn nhập gói chưa nối lệnh thật nên tác giả chưa tới được đường này.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Quy tắc cha cho từng loại, bộ thử canh loại mới
- [x] Nhóm Lưu trữ của bản sao và ca 9
- [x] Sau khi P-A57 gộp, tích hợp xem trước và thử ca 9
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười bốn ca của Bảng ca đạt; ca 1–9, 13, 14 đỏ trước khi sửa. Phần «dùng chung bộ Thư viện» của ca 7 là hồi quy.
- [x] Bộ thử P-A25, P-A43, P-A45, P-A46, P-A54, P-A55, P-A56 đạt, không sửa kỳ vọng.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #619, duyệt vòng 1 Đạt, CI xanh, gộp `7894204` 24/12)

## Không làm

Mốc Sẵn sàng đăng của M9 khi chép Truyện (P-A57 đang chặn; mở lại ở phiếu sau khi mốc Tiến độ đã đi theo bản sao); đích đăng trống không đi theo Truyện ([P-M36](P-M36-codec-goi-tien-do-dang-ky.md)); trường lồng của Ý tưởng khi Sao chép; giao diện nhập gói.

## Bàn giao

**Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục, 6/6 mục phiếu, 1/1 Rust. Đọc thêm thân phiếu, #611, quyết định #619 và mẫu PR để đối chiếu điều kiện. Tra SO_HUU, danh mục, hợp đồng, DDL nền 0001–0007, mẫu M7 và N2 chapter/empty_items để dựng dữ liệu. Tra import/{apply,reconcile,resume,records,tests}, archive, jobs, storage/workspace_marks, package/snapshot và rebuild/tests để kiểm khóa, điểm ngắt, phục hồi. Tra P-A57, import/{mod,preview,parents,reconcile/copies} và tests/copy_rules để nối xem trước.

**Đã xong**

1. Chép đủ chín loại, kiểm ID và dòng gốc. Bằng chứng theo neo, ngoại lệ theo ngữ cảnh hoặc đối tượng, đủ hai đường vẫn chỉ chép một lần. Ca 13 duyệt khóa theo lược đồ, phát hiện thiếu `kit_apply`.
2. Mỗi bên có lượt Lưu trữ riêng đúng một gốc. Đã thử sao lưu, phục hồi, mở lại từng bên, chép gốc Quyển kèm con và gốc Chương. Xem trước dùng danh sách P-A57, báo ID con và gốc cả ở kho trống. Chép riêng con bị chặn trước ghi dù cho nhập một phần, không cần xem trước.
3. Ngắt sau commit lõi, mở lại kho và chạy tiếp cùng việc giữ ID, liên kết, số dòng và biên nhận. Giữ bộ chữ Thư viện và bốn đường ngoài Sao chép.

**Kiểm** 17/17 ca P-A58, 19/19 ca P-A57. Trước sửa 15 ca đỏ, ca 12 xanh. Ca xem trước bổ sung đỏ 0/2 rồi xanh 2/2. Bộ chữ Thư viện và `undo_of_op_id` trống là hồi quy. Quick check 6/6 gồm fmt, Clippy, cargo test và ba check_*.py. SQLite, hợp đồng và ba lệnh pnpm đạt. Dùng môi trường có sẵn vì setup thiếu sudo.

**Còn mở** Theo dõi CI và duyệt mã.

**Tiêu hao** 3 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án** Không còn. Xem trước dùng mã hiện có `conflict.state` cho trường `reason_key` khi thiếu gốc.
