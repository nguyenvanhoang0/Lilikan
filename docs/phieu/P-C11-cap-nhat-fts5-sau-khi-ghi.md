# P-C11 · Cập nhật FTS5 sau khi ghi: bộ chạy nền và chỗ đăng ký bộ chiếu

- **Làn** C · **Bước** Đợt 2 (2a) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N7) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** P-T01, P-T02 (đã xong), P-C04, P-C08 (đã xong); **Mở khóa** P-C12, P-C13, P-D04, và dòng cập nhật chỉ mục của màn tìm (P-B29)

## Mục lục đọc

**6 mục · khoảng 5.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C11`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.2. Kho chỉ mục tách khỏi kho nghiệp vụ | 329–349 | 810 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | N1 · Nhiều bản sao dữ liệu | 624–667 | 2.398 |
| 3 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | Các nhóm | 11–31 | 715 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/index.rs` | toàn tệp | 1–240 | 836 |
| 5 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | toàn tệp | 1–249 | 1.016 |
| 6 | `crates/lilikan-core/src/foundation/n5_search/mod.rs` | toàn tệp | 1–23 | 62 |

Ngoài bảng: `crates/lilikan-core/src/foundation/n5_search/tests.rs` (chỉ đọc **tên** các ca đã có để không viết trùng) và `docs/phat-trien/sqlite/danh_muc_ma.toml` mục sự kiện nền (tên sự kiện nguồn: `doc.created`, `doc.saved`, `doc.main_changed`, `object.restored`).

## Mục tiêu

Sau một lần ghi bền, chỉ mục FTS5 tự bắt kịp mà **không giữ hàng ghi của kho nghiệp vụ**, và lõi nói đúng lúc nào "đang cập nhật". Hiện `update_search_index` xử lý **một lô** khi có người gọi và chưa có nơi nào gọi nó; phiếu này thêm (1) **bộ chạy nền** lặp từng lô tới khi con trỏ bằng đầu sự kiện, có hủy ở biên lô; (2) **chỗ đăng ký bộ chiếu** để mô-đun khác đưa nguồn của mình vào chỉ mục mà không sửa N5; (3) các ca N1 còn thiếu của bên chỉ mục. Kiểm bằng: lưu 3 lần liên tiếp một Doc trong lúc chỉ mục đang chạy dở, rồi tìm thấy chữ của lần lưu cuối đúng một lần.

## Bất biến

**Thuật ngữ.** *Thế hệ* = số nguyên tăng trong `search_meta` mỗi lần dựng lại chỉ mục (đã có). *Bộ chiếu* = hàm biến sự kiện nguồn thành các dòng chỉ mục của một loại đích. *Đầu sự kiện* = `seq` lớn nhất của `core_events`.

1. **Không giữ hàng ghi.** Tính chỉ mục ngoài giao dịch ghi Workspace; giao dịch Workspace chỉ dùng ngắn để xác nhận và tiến con trỏ (06/12, P-C04). Ví dụ: Index đang bị chặn ghi 5 giây → `ed_doc_save` vẫn commit trong hạn lưu (ca đã có `review_c04_b1`, giữ nguyên xanh).
2. **Con trỏ chỉ tiến sau khi Index commit.** Ví dụ: ngắt giữa ghi Index và tiến con trỏ → mở lại xử lý lại đúng lô đó, mỗi đoạn có đúng một mục chỉ mục.
3. **Lượt cũ không đè lượt mới.** Index đã công bố thế hệ 42 thì lượt tính thế hệ 41 không công bố và không xác nhận thay 42 (17 §7.5 ca kề). Ví dụ: hai lượt chạy chồng, lượt 41 xong sau → kết quả 42 còn nguyên.
4. **Gộp theo đích.** Nhiều sự kiện cùng đích trong một lô chỉ tạo một lượt tính cho đích đó, lấy trạng thái nguồn mới nhất. Ví dụ: 3 lần `doc.saved` của một Doc trong một lô → 1 lần dựng lại dòng của Doc đó, nội dung của lần lưu thứ ba.
5. **Chạy tới khi bắt kịp rồi dừng.** Bộ chạy nền lặp lô cho tới khi con trỏ bằng đầu sự kiện, rồi nghỉ; sự kiện đến sau đó đánh thức lại; hủy ở biên lô trả `op.cancelled` và chạy lại được. Ví dụ: 250 sự kiện, lô 100 → 3 lô; hủy sau lô 1 → con trỏ ở 100, chạy lại tiếp từ 100.
6. **"Đang cập nhật" đúng.** `search_status.updating` là true khi con trỏ nhỏ hơn đầu sự kiện hoặc Index sai ID kho; false khi đã bắt kịp hoặc bên nhận ở `paused`. Ví dụ: con trỏ 41, đầu 42 → true; sau khi xử lý 42 → false.
7. **Bộ chiếu đăng ký, không sửa N5.** Mô-đun đăng ký bộ chiếu theo tên loại nguồn và danh sách `event_kind` nó quan tâm; N5 chỉ gọi, gộp theo đích, ghi `search_sources` và `search_postings`. Nguồn của mô-đun đang tắt vẫn được chiếu nhưng không hiện trong kết quả (đã có, `hides_disabled_module_sources_and_keeps_their_postings`). Ví dụ: bộ chiếu giả "ghi chú" đăng ký `note.saved` → sau `note.saved` có đúng 1 mục ở `search_sources`.
8. **Sự kiện lạ không chặn.** Sự kiện không có bộ chiếu nào đăng ký bị bỏ qua và vẫn được tính vào con trỏ; sự kiện của bộ chiếu hỏng làm lượt lỗi `internal.bug` kèm tên bộ chiếu, con trỏ không tiến. Ví dụ: sự kiện `xyz.changed` không bộ chiếu → con trỏ tiến qua nó.

## Bảng ca

| # | Thao tác | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|
| 1 | Lưu Doc 3 lần trong một lô | không ngắt | 1 lần dựng lại Doc; tìm chữ của lần lưu 3, không thấy chữ lần 1, 2 |
| 2 | Như 1 | Ngắt sau commit Index, trước tiến con trỏ | Mở lại xử lý lại lô; mỗi đoạn đúng 1 mục; con trỏ tới đầu |
| 3 | Index công bố thế hệ 42 | Lượt thế hệ 41 xong sau | Kết quả 42 nguyên vẹn; 41 không xác nhận; việc 42 còn xử lý nếu chưa |
| 4 | Con trỏ 41, Workspace yêu cầu 42 | Xác nhận cho 41 | Việc 42 không bị xóa (17 §7.5 hàng 2 bảng bất biến N1) |
| 5 | Khôi phục mốc 7 thành mốc 13 | Ngắt giữa commit Workspace và ghi Index | Mở lại thấy mốc 13; Index bắt kịp 13 từ sự kiện còn chờ; mỗi đoạn 1 mục |
| 6 | Đổi bản chính từ tip 12 sang tip 20 | Ngắt sau commit Workspace, trước Index | Mở tip 20; kết quả tìm của tip 12 không hiện như bản chính; Index bắt kịp 20 |
| 7 | 250 sự kiện, lô 100 | không ngắt | 3 lô; `updating` true cho tới lô cuối rồi false |
| 8 | Như 7 | Hủy sau lô 1 | `op.cancelled`; con trỏ 100; chạy lại tiếp từ 100 |
| 9 | Bộ chiếu giả đăng ký `note.saved` | không ngắt | 1 mục `search_sources` của loại giả; tìm thấy qua `search_query` khi mô-đun bật |
| 10 | Như 9, mô-đun tắt | không ngắt | Mục vẫn có ở `search_sources`; không hiện trong kết quả |
| 11 | Sự kiện `xyz.changed` không bộ chiếu | không ngắt | Con trỏ tiến qua; không lỗi |
| 12 | Bộ chiếu giả trả lỗi | không ngắt | `internal.bug` nêu tên bộ chiếu; con trỏ không tiến; sự kiện còn nguyên |
| 13 | Index mang ID kho khác | mở lại | Dựng lại từ Workspace; `updating` true tới khi xong (ca đã có `waits_for_permanent_vault_id_and_rebuilds_foreign_index`, giữ xanh) |
| 14 | Tiến trình B cố chạy cập nhật khi A giữ kho | lúc bắt đầu | B nhận `vault.locked`; A không bị ảnh hưởng |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` (mã mới ở tệp riêng cho bộ chạy nền và sổ bộ chiếu; sửa `index.rs` chỉ để gọi sổ bộ chiếu thay cho khối `match` theo `event_kind` hiện có) và bộ thử của nó; export trong `mod.rs`. Không chạm `src-tauri/` (lên lịch cho bộ chạy nền là việc của phiếu adapter; xem Không làm), `app/`, migration, `n1_vault/`.

## Hợp đồng

Không đổi hợp đồng IPC, mã lỗi, tham số. API Rust công khai mới: bộ chạy nền (nhận số sự kiện mỗi lô từ bên gọi), sổ bộ chiếu; chữ ký ghi vào Bàn giao cho P-C12, P-C13 và phiếu adapter.

## Dữ liệu

Không migration (bảng `event_consumers`, `search_meta`, `search_sources`, `search_postings` đã có). Phục hồi khi lỗi: mở lại và chạy lại từ con trỏ (bất biến 2).

## Miền hỗ trợ

- Trong miền: kho cỡ tiểu thuyết theo con số của đặc tả 12 (không tự đặt số; chỉ đo trong ca N7 của đợt 5); nguồn Doc của Chương và bản thảo độc lập.
- **Ngoài miền:** đo hiệu năng và nền ở kho lớn (đợt 5, N7); chỉ mục tắt theo phạm vi (v0 không có, quyết định 06/12); nguồn mô-đun thật (chỉ bộ chiếu giả trong bộ thử); lên lịch bộ chạy nền trong tiến trình app và nối với `search_status` ở IPC (phiếu adapter, B29).
- **Đã chốt 12/12 (TL):** kích thước lô do bên gọi truyền (không thêm tham số); chọn giá trị thật khi nối adapter.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến nói lại, ca đỏ ứng 14 ô, chỗ nghi ngờ
- [x] Sổ bộ chiếu, chuyển khối `match` của `index.rs` sang gọi sổ (ca 9–12)
- [x] Bộ chạy nền, hủy ở biên lô, `updating` (ca 7, 8)
- [x] Ca N1 còn thiếu (ca 1–6, 14)
- [x] Ghi Bàn giao (chữ ký API)

## Nghiệm thu

- [x] 14 ca đều có bộ thử, đỏ trước khi sửa (ca 13 và `review_c04_b1` giữ xanh)
- [x] Các ca N5 đang có không đổi kết quả
- [x] `cargo test -p lilikan-core` chạy 20 lượt liền không đỏ ở ca mới (chạy song song)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Lên lịch hoặc đánh thức bộ chạy nền trong app, lệnh `search_status` qua IPC (phiếu adapter, nối ở P-B29); tìm có dấu hoặc không dấu mới (P-C12); khôi phục và dựng lại chỉ mục theo lệnh (P-C13); bộ chiếu thật cho Wiki, Ý tưởng, Timeline (phiếu mô-đun).

## Bàn giao

- **Đã đọc** 5/5 mục tiếp tục, 6/6 mục phiếu và 1/1 mục Rust. Đã đọc 12/12 mục bắt đầu ở phiên kế hoạch. Ngoài mục lục: xác nhận trên PR, `duyet-pr.md` §1–6 và hạng Cơ chế, DDL và các đoạn N1/N4 về con trỏ, khóa, khôi phục để dựng ca thử.
- **Đã xong** N5 gộp đích từ snapshot Workspace, kiểm thế hệ trong giao dịch Index rồi mới xác nhận. Bộ chạy bắt kịp theo từng lô. Truy vấn Doc kiểm revision của tip bản chính. Mọi thay đổi triển khai nằm trong N5.
- **API Rust** `run_search_index(&Vault, &SearchProjectors, NonZeroU32, UtcMs, &AtomicBool) -> Result<(), AppError>`. Sổ mặc định có Doc. Thêm nguồn bằng `SearchProjectors::register(&mut self, impl SearchProjector + 'static) -> Result<(), AppError>`. Trait ánh xạ sự kiện thành `SearchTarget`, rồi đọc `Option<SearchProjection>` từ cùng snapshot.
- **Điều kiện duyệt** Đã xác nhận biên 2, 4–6, gồm truy vấn ca 6 trước và sau bắt kịp. Fixture ca 3 giữ nguyên meta, FTS và con trỏ. Bộ chạy qua 100/200/250, hủy và tiếp từ 100, kiểm `sqlite_sequence` sau cắt và trạng thái `paused`. Ca 9–12 dùng danh tính Wiki và chèn mã giả bằng SQL thử.
- **Kiểm** 7 ca đỏ trên mã cũ, 7 hồi quy xanh. Bộ Rust, SQLite, hợp đồng, `tools/check_*.py`, frontend và 20 lượt lõi song song đạt tại máy làm việc. CI theo dõi trên PR.
- **Còn mở** P-C12, P-C13 và phiếu adapter. Nguồn đăng ký hiện chiếu tăng dần sau lần dựng đầu.
- **Tiêu hao** Hai phiên. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không có số đo.

**Câu hỏi cho chủ dự án:** P-C13 có cần chặn thế hệ cũ trong giao dịch dựng lại và dựng nguồn mô-đun đã đăng ký không? Ca 3 dùng đường tăng dần. 17 §6.2 mô tả FTS5 `contentless_delete=1`, còn DDL v0 có cột thân văn bản đọc được. Việc đổi dạng bảng thuộc phiếu nào?
