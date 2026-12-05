# P-C03 · Bộ ghi phiên ở journal.sqlite3 chạy cả khi tắt Hành trình viết

- **Làn** C · **Bước** S3 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A01](P-A01-khung-luu-tru.md) · **Mở khóa** —

## Mục tiêu

Ghi phiên, quãng viết, số thêm/bỏ theo `tham_so [phien]`; tổng hợp ngày có `hour_hist`; giữ quãng theo `journal.span_retention`.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.6
- `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql`

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/` (mô-đun con `session_recorder`)

## Hợp đồng

Không đổi.

## Dữ liệu

Tích lũy trong bộ nhớ, ghi theo lô; khóa lô ổn định khi ghi lại.

## Miền hỗ trợ
Áp dụng **MHT-02**, **MHT-04** và mô hình mở kho **MHT-05** ([mien-ho-tro.md](../quy-trinh/mien-ho-tro.md)).

## Tiến độ

- [x] Tích lũy trong bộ nhớ, ghi theo lô có khóa ổn định
- [x] Quy tắc phiên: rảnh, qua nửa đêm, dán và undo
- [x] Tổng hợp ngày có `hour_hist`
- [x] Giữ quãng theo `journal.span_retention`

## Nghiệm thu

- [x] Phiên qua nửa đêm tính đúng ngày bắt đầu
- [x] Rảnh quá 15 phút khép phiên
- [x] Dán và undo không tính là gõ
- [ ] Tắt ghi: khoảng tắt là chưa đo (C03-4 còn thiếu dấu vết bền)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm màn hình Hành trình viết.

## Bàn giao

- Commit triển khai sau rebase `eb4a979`, commit sửa duyệt vòng 1 `3a8b098`.
- Kiểm cục bộ đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` (63 bài đạt, hai ca schema chạy riêng).
- Kiểm dữ liệu và mã sinh đạt `kiem_tra.py`, `kiem_hop_dong.py`, `tools/check_boundaries.py` và `tools/check_generated_ts.py`.
- Kiểm giao diện đạt `pnpm run check`, `pnpm run lint`, `pnpm run format:check` và `pnpm run build`.
- Phiếu kế có thể nhận là **P-C05**, đang `san_sang` độc lập với P-C03.

### Bất biến khi sửa duyệt vòng 1

- **C03-1 / MHT-04.** Mốc lịch chỉ định ngày và biên UTC. Rảnh, viết tích cực và cụm gõ dùng đồng hồ đơn điệu. Đổi đồng hồ, đổi múi giờ và ngủ khép phần tương tác cũ.
- **C03-2.** Đổi Doc cắt cặp thao tác, kể cả khi quay lại Doc cũ trước khi gõ tiếp. Phiên sử dụng vẫn giữ.
- **C03-3.** Tách sau 4 giờ. Cặp đủ điều kiện qua biên thuộc phiên cũ một lần, giao dịch gây tách thuộc phiên mới.
- **C03-4.** Tín hiệu tắt ghi chốt ở mốc cuối, bỏ nội dung giao dịch trong khoảng đó. Lịch sử phải phân biệt khoảng chưa đo với ngày không hoạt động.
- **C03-5.** Phiên còn mở khi khởi động được chốt theo mốc bền cuối và đánh dấu ước lượng. Phiên đã chốt giữ nguyên.
- **C03-6.** Phạm vi dòng đếm phản ánh lúc thao tác dù Doc chuyển Truyện giữa phiên. Một hoạt động chỉ góp một lần vào tổng toàn Thư viện.
- **C03-7.** Gộp quãng và xóa chi tiết trong một giao dịch. Tổng 24 ô theo phần dư lớn nhất bằng phút tích cực, và giữ phiên bản quy tắc của tổng ngày.

### Hồi quy và quyết định vòng 1

| Mục | Kết quả |
|---|---|
| C03-1 | `review_clock_rollback_preserves_the_old_session_and_span` đỏ → xanh. Các ngưỡng đo dùng mốc đơn điệu. Bên nối báo ngủ và đổi đồng hồ, kể cả khi chỉnh đồng hồ tới trước. Bộ ghi nhận ra mốc UTC lùi hoặc độ lệch thay đổi giữa hai tín hiệu. |
| C03-2 | `review_switching_away_and_back_breaks_the_edit_pair` đỏ → xanh. Bên nối gọi `observe_doc_change` ở mỗi lần chuyển Doc. |
| C03-3 | `review_writing_limit_keeps_the_crossing_pair_once_in_the_old_session` đỏ → xanh. Mốc đúng 4 giờ vẫn thuộc phiên cũ. Khi vượt mốc, cặp đi qua biên thuộc phiên cũ, giao dịch gây tách thuộc phiên mới. |
| C03-4 | `review_disabled_gap_survives_reopening_an_empty_journal` vẫn đỏ khi chạy riêng. Theo Q2, bên nối truyền cờ hiệu lực với từng tín hiệu. Tín hiệu tắt chốt phiên, bỏ qua giao dịch bị tắt. DDL v0 chỉ có cờ hiện tại và ngày cập nhật trong `act_prefs`. |
| C03-5 | `review_reopening_closes_interrupted_sessions_from_durable_spans` đỏ → xanh. Khi mở bộ ghi, phiên cũ được khép theo quãng và mốc phiên con đã ghi bền. Mốc ước lượng dùng mã `interrupted_estimated`. |
| C03-6 | `review_count_detail_retains_the_story_at_the_edit` vẫn đỏ khi chạy riêng. Tổng ngày giữ được Truyện lúc thao tác. Chi tiết `act_counts` chỉ có phạm vi qua phiên cha. |
| C03-7 | `review_hour_hist_preserves_one_minute_split_between_hours` đỏ → xanh. Chia theo phần dư lớn nhất, ưu tiên giờ sớm nếu bằng nhau. Tổng 24 ô bằng `active_min`. |
| C03-8 | Chủ dự án xếp Nên sửa. Việc lưu thêm độ lệch sau khi gộp cần thiết kế dữ liệu riêng. |

- Trước khi sửa, `cargo test -q -p lilikan-core review_ -- --include-ignored` cho 7 ca đỏ. Sau khi sửa, `cargo test -q` đạt và `cargo test -q -p lilikan-core review_ -- --ignored` xác nhận đúng hai ca schema còn đỏ.
- N6 tiếp tục giữ tổng ngày. Ngày số từ là ngày địa phương của giao dịch. Gõ và xóa đủ điều kiện ở quy tắc bản 1. Hạn 3/12 tháng tính tại đầu ngày địa phương, lùi về cuối tháng đích khi cần. Bài thử kiểm cả cutoff đúng nửa đêm và tháng ngắn hơn.
- Danh mục `[n6.journal]` nằm trong `danh_muc_ma.toml` theo quyết định Q7. `codes.ts` được sinh lại để cập nhật SHA-256 của nguồn. Bốn ngưỡng Rust vẫn được đối chiếu với `[phien]` trong bài thử, còn lựa chọn giữ mặc định được kiểm qua đường dọn quãng.

### Câu hỏi cho chủ dự án

1. **C03-4.** Chọn cách lưu bền khoảng tắt ghi cho kho chưa có phiên. DDL v0 chỉ cho phép phiên `usage` và `writing`; cần quyết định schema trước khi thêm migration.
2. **C03-6.** Chốt cách lưu phạm vi từng giao dịch trong chi tiết đếm. Cần trường riêng để giữ Truyện lúc thao tác mà vẫn giữ một ID phiên viết.
3. **Tích hợp.** P-C02 nhận việc trả cấu hình hiệu lực. Đề nghị giao điểm nối các tín hiệu biên tập, lịch ghi lô, dọn quãng và ca kiểm ghi khi tắt M8 cho P-B05. Phạm vi hiện ghi của P-B05 chưa có ca này.
