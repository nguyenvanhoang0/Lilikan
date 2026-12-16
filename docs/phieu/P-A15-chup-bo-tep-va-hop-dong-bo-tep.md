# P-A15 · Chụp bộ tệp và hợp đồng bộ tệp

- **Làn** A · **Bước** Đợt 2 (2a) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** P-T01, P-T02 (đã xong); **Mở khóa** P-A16, P-A17, P-A18, P-D03 (cùng chốt ví dụ round-trip), P-B24

## Mục lục đọc

**7 mục · khoảng 6.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A15`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.1. Các phạm vi và gói trao đổi | 525–541 | 581 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.2. Định dạng gói theo lô | 542–587 | 609 |
| 3 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.3. Tự sao lưu, nhất quán và dung lượng đỉnh | 588–601 | 624 |
| 4 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | N1 · Nhiều bản sao dữ liệu | 624–667 | 2.398 |
| 5 | `docs/phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md` | Bàn giao › khối Quyết định 11/12 (TL, chủ dự án đồng ý) | 87–94 | 180 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/assets.rs` | toàn tệp | 1–271 | 943 |
| 7 | `crates/lilikan-core/src/foundation/n4_versions/content.rs` | toàn tệp | 1–310 | 1.010 |

Ngoài bảng: `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` mục `[goi]` (bốn số của gói) và `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` (bảng `backup_publications`, chỉ để biết trường manifest cần khớp); chỉ đọc đoạn nhắc tới.

## Mục tiêu

Lõi chụp một phạm vi (Truyện, mục cấp Thư viện, hoặc Toàn Thư viện là tập mọi phạm vi trong cùng một giao dịch đọc) tại **một mốc nhất quán** thành gói thư mục định dạng phiên bản 2 ở **vùng tạm**, rồi đọc lại và kiểm gói đó (hash, đủ tệp, đủ byte ảnh). Phiếu này **không** công bố thế hệ, không cập nhật chỉ dấu hay độ phủ (P-A16), không dựng SQLite từ gói (P-A17), không nhập (P-A18). Kiểm bằng: chụp một Truyện mẫu ở mốc 41 với 3 ảnh trong khi mốc 42 được commit, gói ra đúng nội dung 41 và bộ đọc kiểm đạt.

## Bất biến

**Thuật ngữ.** *Mốc chụp* = `commit_seq` của giao dịch đọc Workspace dùng để chụp (đặc tả 17 §7.5 N1). *Lượt giữ* = quyền bảo vệ một tập hash ảnh khỏi bộ dọn ảnh cho tới khi byte đã vào vùng tạm (P-A15 đặt API, bộ dọn ảnh thật do phiếu dọn đặt sau và phải tôn trọng nó). *Vùng tạm* = thư mục `.tmp-<job_id>` nằm trong thư mục đích của sao lưu, cùng ổ với tên đích.

1. **Một mốc cho cả gói.** Mọi bản ghi và danh sách hash lấy trong một giao dịch đọc Workspace; thay đổi sau đó không lọt vào gói. Ví dụ: chụp ở 41, trong lúc chép byte có commit 42 bỏ ảnh 2 khỏi đầu mới → gói mang nội dung 41, đủ 3 ảnh, manifest `snapshot_commit_seq` = 41.
2. **Lượt giữ trả ở mọi lối thoát.** Hash của mốc chụp được giữ từ giao dịch đọc tới lúc byte cuối vào vùng tạm; trả khi thành công, khi lỗi và khi bị hủy. Ví dụ: giữ 3 hash → sau chụp thành công còn 0 lượt giữ; lỗi ghi ở ảnh thứ 2 → còn 0 lượt giữ.
3. **Chỉ ghi vùng tạm, không đặt tên đích.** Sau phiếu này không có thế hệ nào xuất hiện ở tên đích. Ví dụ: chụp xong, `<đích>/.tmp-<job_id>/` có gói, `<đích>/` không có thư mục thế hệ mới.
4. **Lô cắt ở biên bản ghi.** Mỗi lô tối đa `goi.lo_byte` chưa nén hoặc `goi.lo_ban_ghi` bản ghi, cái nào chạm trước; bản ghi lớn hơn ngưỡng byte ghi riêng một lô. Ví dụ: 1.025 bản ghi nhỏ → lô 512 + 512 + 1; một bản ghi 20 MiB → một lô riêng.
5. **Manifest kê khai đủ.** Mỗi lô và mỗi tệp ảnh có đường dẫn, loại, số byte, SHA-256 tính trên byte đã ghi; thêm `format_version` = `goi.phien_ban_dinh_dang`. Ví dụ: sửa 1 byte của `content/000001.jsonl` → bộ đọc từ chối và nêu đúng tên tệp.
6. **Byte ổn định.** Cùng mốc, cùng phạm vi chụp hai lần cho `records/`, `content/`, `assets/` trùng từng byte; `manifest.json` chỉ khác ID gói và giờ tạo. Khóa JSON sắp theo thứ tự, không khoảng trắng thừa, chuỗi Unicode giữ nguyên (cùng quy tắc `content_hash` ở `n4_versions/content.rs`). Ví dụ: hai lần chụp mốc 41 → `sha256sum` các lô giống nhau.
7. **Nội dung đi theo khóa nội dung.** Mỗi revision trỏ đúng `content_key` của nó và mỗi khóa có đúng một dòng trong `content/`. Ví dụ: 3 revision dùng chung 1 blob → 3 bản ghi revision, 1 dòng nội dung.
8. **Điểm mở rộng cho mô-đun.** Mô-đun đăng ký một codec theo tên; bộ ghi đặt bản ghi của mô-đun ở `records/modules/<tên codec>/` và manifest ghi ánh xạ tên codec → thư mục. Mô-đun đang tắt mà có dữ liệu vẫn được ghi (17 §7.4 bước 5). Ví dụ: Wiki tắt nhưng có 12 hồ sơ → `records/modules/wiki/` có 12 bản ghi.
9. **Bộ đọc không đoán.** Gói chỉ đạt khi đầu, mốc cần mở và mọi byte ảnh bắt buộc đều hợp lệ; codec lạ trong manifest được giữ nguyên và báo "chưa hỗ trợ", không làm hỏng việc đọc phần còn lại. Ví dụ: thiếu 1 ảnh → lỗi nêu đúng hash thiếu; codec `xyz` lạ → đọc phần còn lại, báo `xyz` chưa hỗ trợ.

## Bảng ca

Mỗi ô một bộ thử. «Ngắt» là lỗi hoặc dừng tại biên nêu trong ô, sau đó mở lại kho và chạy lại từ đầu.

| # | Thao tác và dữ kiện đầu | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|
| 1 | Chụp Truyện mốc 41, 3 ảnh | không ngắt | Gói đủ; manifest 41; 3 tệp ảnh; hash khớp; lượt giữ về 0 |
| 2 | Như 1 | Giữa lúc chép ảnh, commit 42 bỏ ảnh 2 khỏi đầu | Gói vẫn 41 với đủ 3 ảnh; lượt giữ về 0; không có dòng nào của 42 |
| 3 | Như 1 | Lỗi sau khi chép 2 trong 3 ảnh | Vùng tạm không có manifest hợp lệ nên bộ đọc từ chối; lượt giữ về 0; tên đích không có gì |
| 4 | Như 1 | Hủy ở biên lô (sau lô 1) | Lỗi `op.cancelled`; lượt giữ về 0; chạy lại từ đầu ra gói đúng |
| 5 | Truyện có 1.025 bản ghi | không ngắt | 3 lô 512, 512, 1; manifest kê đủ 3 |
| 6 | Truyện có 1 bản ghi 20 MiB | không ngắt | Bản ghi nằm trong lô riêng; lô khác không vượt ngưỡng |
| 7 | Chụp hai lần cùng mốc | không ngắt | `records/`, `content/`, `assets/` trùng byte; manifest khác ở ID gói và giờ |
| 8 | Gói đã chụp | Sửa 1 byte lô, hoặc xóa 1 tệp ảnh | Bộ đọc từ chối, nêu đúng tên tệp |
| 9 | Kho nguồn thiếu byte của 1 ảnh bắt buộc | lúc chụp | Lỗi `io.unreadable`, `detail` ghi hash thiếu; không có gói; lượt giữ về 0 |
| 10 | Wiki tắt, có 12 hồ sơ | không ngắt | `records/modules/wiki/` có 12 bản ghi; manifest có tên codec |
| 11 | Manifest có codec `xyz` lạ | đọc | Đọc phần còn lại; báo `xyz` chưa hỗ trợ; không lỗi |
| 12 | Tiến trình B cố chụp cùng kho khi A đang giữ | lúc bắt đầu | B nhận `vault.locked`; A không bị ảnh hưởng |
| 13 | Toàn Thư viện, 2 Truyện + 1 bản thảo độc lập | không ngắt | Một mốc chung cho cả ba; mỗi ID và mỗi hash chỉ đi một lần |
| 14 | Phạm vi mục Thư viện (bản thảo độc lập) | không ngắt | Gói chứa Doc, revision, khóa nội dung; không chứa dữ liệu Truyện |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/` (mô-đun mới: kê khai, bộ ghi, bộ đọc, sổ codec, lượt giữ) và bộ thử của nó; một dòng khai báo mô-đun trong `n1_vault/mod.rs`. Không chạm `src-tauri/`, `app/`, migration, phần mô-đun (`modules/`); không viết bộ dọn ảnh.

**Mở rộng 12/12 (TL, quyết định ở PR #171, sau duyệt vòng 1: B3, B5):**

1. `foundation/n4_versions/retention.rs`: chỉ bọc `prune_history` bằng `package::with_content_cleanup`, từ trước `Vault::write` tới khi giao dịch dọn commit. Không đổi chính sách chọn revision và mốc của P-A08; bộ thử của `n4_versions` chỉ được thêm ca.
2. `foundation/n1_vault/opening.rs`, `foundation/n2_library/mod.rs`, `foundation/n2_library/storage.rs`: khi `vault_open` mở kho ghi được, gọi N2 tạo phạm vi Thư viện và ngữ cảnh gốc trong giao dịch `initialize_info`, ở cả nhánh tạo mới và nhánh kho cũ chưa có gốc. N2 giữ quyền tạo (xuất nội bộ `ensure_library_scope`). Lượt mở chỉ đọc không khởi tạo; lỗi giữa chừng hoàn tác cả lần khởi tạo; kho cũ đã có gốc giữ nguyên ID. Bộ thử của phần khác (`n3_editor`, `n5_search`, `n6_framework`) chỉ được sửa nếu va chạm với chỉ mục duy nhất `ux_scopes_one_library`, không đổi gì khác.
3. Ngoài hai điểm trên vẫn không chạm tệp nào ngoài `package/`. Bộ cấp `commit_seq` bền không thuộc phiếu này (P-A22).

## Hợp đồng

Không đổi: không thêm lệnh (lệnh `vault_backup_now`, `vault_backup_list` đã có ở `lenh_nen_v0.toml`, A16 và B24 dùng), không thêm mã lỗi (`io.unreadable`, `vault.locked`, `op.cancelled`, `input.too_large` có sẵn), không thêm tham số (bốn số `[goi]` có sẵn). API Rust công khai mới: bộ chụp, bộ đọc gói, sổ codec, lượt giữ; ghi chữ ký vào Bàn giao để A16, A17, A18 dùng.

## Dữ liệu

Không migration. Đọc `workspace.sqlite3`; ghi tệp ở vùng tạm. Bảng `backup_publications` chưa ghi ở phiếu này (A16).

## Miền hỗ trợ

- Trong miền: Truyện, mục cấp Thư viện, Toàn Thư viện cỡ tiểu thuyết; ổ đích cục bộ có đủ chỗ; tên Truyện và đường dẫn có dấu tiếng Việt.
- **Ngoài miền** (đợt này): ổ đích đầy, tệp bị khóa, đường dẫn quá 260 ký tự, OneDrive/Dropbox (kiểm ở A16 cùng P-A21 và MHT-07 đến MHT-11); gói phiên bản khác 2; bộ dọn ảnh thật (chưa có, phiếu sau phải tôn trọng lượt giữ); nhập (A18); DOCX, PDF, HTML, EPUB.
- Nhật ký cá nhân nằm ngoài gói Truyện và gói chia sẻ; tệp riêng trong bản sao lưu kho do A16 thêm.
- **Đã chốt 12/12 (TL):** thiếu byte ảnh bắt buộc lúc chụp trả `io.unreadable` với `detail` ghi hash thiếu, không thêm mã lỗi (17 §7.5: báo đích thiếu và yêu cầu phục hồi). **Ánh xạ thư mục codec theo manifest** là một bảng `codec → thư mục` trong `manifest.json`; ví dụ round-trip chốt cùng P-D03 (mẫu `docs/phat-trien/hop-dong/mau-bo-tep/`); mâu thuẫn giữa hai phiếu thì sửa bên A15 theo mẫu D03 đã gộp.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): nhắc lại 9 bất biến, danh sách ca đỏ ứng 14 ô, chỗ nghi ngờ
- [x] Kê khai và bộ ghi lô (ca 4–7)
- [x] Chụp một mốc, lượt giữ, vùng tạm (ca 1–3, 9, 12)
- [x] Bộ đọc, sổ codec, Toàn Thư viện (ca 8, 10, 11, 13, 14)
- [x] Ghi Bàn giao (chữ ký API công khai)

## Nghiệm thu

- [x] 14 ca của Bảng ca đều có bộ thử, chạy đỏ trước khi sửa
- [x] Lượt giữ về 0 sau mọi ca, kể cả ca lỗi và hủy
- [x] Hai lần chụp cùng mốc trùng byte ở `records/`, `content/`, `assets/`
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh
  - Không tick lúc đóng phiếu; PR đã gộp vào `main` sau khi CI chạy, không đối chiếu lại từng lượt (rà 16/12).

## Không làm

Công bố thế hệ, chỉ dấu, độ phủ, lịch sao lưu (P-A16); dựng SQLite từ gói và dựng lại thư mục kho (P-A17); nhập và xem trước (P-A18); xuất Markdown (P-A19); bộ dọn ảnh; lệnh Tauri (P-B24); lỗi hệ tệp giả lập (dùng ở P-A16).

## Bàn giao

- **Đã đọc** 6/6 mục bước + 7/7 mục phiếu. Đọc thêm quyết định TL trên #171, phần Phạm vi và Miền hỗ trợ của P-A15, 17 §3 và P-A18 bất biến 2–3 để đối chiếu vòng đời và yêu cầu xem trước. Dùng §1–6 và §7 của `duyet-pr.md` để tự duyệt, mục Bàn giao của `phieu-viec.md` để ghi kết quả.
- **Đã xong** Chụp và kiểm gói v2. Gói Truyện và Toàn Thư viện mang các bản ghi `object`, `archive_op`, `archive_op_item` cho nhóm đang Lưu trữ trong phạm vi chụp. Toàn Thư viện mang `vault_id`. Bộ đọc đối chiếu hai khai báo codec và tập blob với revision.
- **API** `capture_package(&Vault, &CaptureRequest, &CodecRegistry, impl FnMut() -> bool)`, `open_package(&Path, &CodecRegistry)`, `CodecRegistry::register`, `with_unheld_asset` và `with_content_cleanup` ở `n1_vault::package`. `CaptureRequest.history` chọn `HistoryPolicy::{Automatic, Full}`.
- **Kiểm** `cargo test --locked -p lilikan-core --lib story_package_preserves_its_archive_group_until_restored` đỏ trên mã cũ (0/5 bản ghi của nhóm), xanh sau sửa. Ca dùng N2 lưu trữ Quyển thật, kiểm ID và vai trò của Quyển, Chương, phạm vi với hai Truyện và gói sau khôi phục. Fmt, Clippy lõi, 412 ca Rust lõi, DDL, hợp đồng, D03, bộ kiểm tools và pnpm đạt. Máy cục bộ thiếu `gio-2.0` cho Clippy và test workspace, xem CI Linux/Windows trên PR.
- **Còn mở** `read_workspace_mark(tx)` dùng dấu sự kiện tạm trong giao dịch chụp. Dọn lịch sử và các lượt ghi không phát sự kiện có thể đổi dữ liệu mà dấu này giữ nguyên. P-A22 thay nguồn bằng mốc Workspace bền trước khi P-A16 dùng mốc xác nhận độ phủ. Việc dùng chung quy tắc đường dẫn ảnh thuộc phiếu dọn TL.
- **Tiêu hao** 5 phiên. Không có số đo hạn mức 5 giờ hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

Không có trong phạm vi P-A15.
