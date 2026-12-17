# P-C03 · Bộ ghi phiên ở journal.sqlite3 chạy cả khi tắt Hành trình viết

- **Làn** C · **Bước** S3 · **Cỡ** M · **Trạng thái** xong · **Nhận** nguyenvanhoang0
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
- [x] Tắt ghi: lưu khoảng chưa đo theo phạm vi, đọc được cả khi kho chưa có phiên
- [x] Đóng kho khép khoảng chưa đo. Mở lại khi vẫn tắt ghi tạo khoảng mới theo 17 §6.6
- [ ] Phục hồi khoảng chưa đo khi ứng dụng bị ngắt, theo dấu vết bền cuối và có dấu ước lượng
  - Không tick lúc đóng phiếu và Bàn giao không ghi bằng chứng cho ô này; chưa xác nhận (rà 16/12), để phiếu dọn kiểm lại.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm màn hình Hành trình viết.

## Bàn giao

### Sửa duyệt vòng 4

- Rebase lên `origin/main` tại `df83c17`, đã có [PR TL #41](https://github.com/nguyenvanhoang0/Lilikan/pull/41). Bản sửa đường đóng kho ở `8361337`, theo [quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/23#issuecomment-7439990218).
- Bên nối P-B05 gửi `tick` tại mốc đóng rồi gọi `close(Closed)` và `flush` trước khi bỏ bộ ghi. Khi mở lại, gửi trạng thái hiện tại qua `observe_recording_setting` cho từng phạm vi cần theo dõi. Phạm vi vẫn tắt mở khoảng mới tại mốc mở lại.

| Bất biến của 17 §6.6 | Bộ thử | Kết quả |
|---|---|---|
| Mỗi phạm vi có tối đa một khoảng mở trong một lần mở kho | `unmeasured_gaps_keep_one_open_row_per_scope` | Đạt |
| Đóng kho khép mọi khoảng của lượt mở theo mốc đơn điệu, thử lại lô giữ khóa | `review_close_ends_all_gaps_at_the_monotonic_observation` | Đỏ → xanh |
| Mở lại khi vẫn tắt ghi tạo khoảng và khóa mới | `review_reopening_while_disabled_starts_a_new_gap_after_clock_rollback` | Đỏ → xanh, lưu `10:00–10:02` và `09:03–09:04` |
| Đổi giờ lịch trong cùng lượt mở giữ một khoảng và đo theo đồng hồ đơn điệu | `review_disabled_gap_uses_elapsed_time_after_clock_rollback` | Đạt |
| Mở lại sau ngắt khép theo dấu vết bền cuối và có dấu ước lượng | `review_interrupted_gap_closes_at_the_last_durable_observation` | Còn đỏ khi chạy riêng, xem câu hỏi bên dưới |
| Mốc cuối không trước mốc đầu, tắt và bật cùng mili giây có thể bằng nhau | `review_gap_can_end_in_the_millisecond_it_started` | Đạt |

- Trước sửa, `cargo test --locked -q -p lilikan-core review_ -- --include-ignored` cho 11 ca xanh, 3 ca đỏ. Sau sửa, `cargo test --locked -q -p lilikan-core review_` đạt 13 ca, bỏ qua một ca chờ quyết định. Chạy `cargo test --locked -q -p lilikan-core review_interrupted_gap_closes_at_the_last_durable_observation -- --ignored` vẫn đỏ vì `end_utc_ms` còn rỗng khi mở lại sau ngắt.
- `cargo fmt --check`, Clippy lõi, 113 ca Rust lõi, kiểm DDL (1.860 ca), hợp đồng (211 ca), ranh giới (111 ca), kiểu sinh và bốn lệnh giao diện `check`, `lint`, `format:check`, `build` đạt cục bộ. Clippy và `cargo test` toàn workspace dừng cục bộ ở `glib-2.0` của Tauri, hai lệnh này chạy trên CI.

#### Câu hỏi cho chủ dự án

Bất biến 5 cần chốt cách lưu mốc bền trong lúc khoảng còn mở và dấu ước lượng khi phục hồi. `act_unmeasured` chỉ có `start_utc_ms` và `end_utc_ms`, với mốc cuối rỗng khi đang mở. `reason_code` ghi lý do `recording_off`, còn `interrupted_estimated` hiện là mã kết thúc của `act_sessions`. Đề xuất phiếu TL thêm mốc quan sát cuối ghi theo lô và dấu kết thúc ước lượng riêng cho khoảng chưa đo. Cần chốt cả cách biểu diễn khi dấu vết bền duy nhất là mốc bắt đầu, vì 17 §6.6 chỉ cho phép khoảng dài 0 khi tắt và bật trong cùng một mili giây.

**Đã tra** [17 §6.6](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md), [MHT-04](../quy-trinh/mien-ho-tro.md), [migration journal 0002](../phat-trien/sqlite/journal/nen/0002_n6_khoang_chua_do.sql), [danh mục mã N6](../phat-trien/sqlite/danh_muc_ma.toml) và [PR TL #41](https://github.com/nguyenvanhoang0/Lilikan/pull/41).

### Sửa duyệt vòng 3

- Nhánh đã rebase lên `origin/main` tại `d7c3088`. Bản sửa ở `9b59116`, theo [quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/23#issuecomment-7439128931) và [MHT-04](../quy-trinh/mien-ho-tro.md).
- `cargo test -q --locked -p lilikan-core review_` trước sửa có 2 ca đỏ và 8 ca xanh. Sau sửa cả 10 ca xanh.

| Mục | Bất biến | Bộ thử |
|---|---|---|
| C03-6 | Dòng đếm giữ phạm vi đã chọn lúc thao tác. `NULL` biểu diễn toàn Thư viện. Chuyển lựa chọn giữa phiên giữ nguyên ID phiên và tổng theo phạm vi. | `review_count_detail_retains_library_scope_in_story_session` |
| Khoảng chưa đo | Mốc cuối bằng mốc đầu UTC cộng thời gian đơn điệu. Vòng 4 chốt vòng đời của khoảng theo lần mở kho. | `review_disabled_gap_uses_elapsed_time_after_clock_rollback` |
| Khoảng chưa đo qua nhiều tiến trình | Vòng 4 yêu cầu khép theo dấu vết bền cuối và đánh dấu ước lượng. | Xem câu hỏi vòng 4 |

- `cargo fmt --check`, Clippy và bộ thử của `lilikan-core` đạt (110 ca, 0 bỏ qua). Clippy và `cargo test` toàn workspace dừng ở bước biên dịch Tauri vì môi trường Linux thiếu gói phát triển `glib-2.0`.
- Kiểm DDL (1.860 ca), hợp đồng (211 ca), ranh giới (111 ca), TypeScript sinh, `git diff --check` và bốn lệnh giao diện `check`, `lint`, `format:check`, `build` đều đạt.

### Bàn giao sau duyệt vòng 2

- Sau rebase lên `f676342`, commit triển khai là `b1c1ddd`, sửa duyệt vòng 1 là `ddbf944` và sửa duyệt vòng 2 là `9d193c5`. Schema journal 0002 đã có trên `main` qua [PR #35](https://github.com/nguyenvanhoang0/Lilikan/pull/35).
- Kiểm Rust toàn workspace trên Linux đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test` (84 ca đạt, 0 bỏ qua). Mã TypeScript sinh lại khớp bản đã commit.
- Kiểm dữ liệu và mã sinh đạt `kiem_tra.py` (1.860 ca), `kiem_hop_dong.py` (211 ca), `tools/check_boundaries.py` (105 ca) và `tools/check_generated_ts.py`.
- Kiểm giao diện đạt `pnpm run check`, `pnpm run lint`, `pnpm run format:check` và `pnpm run build`.
- **P-B05** nhận phần nối tín hiệu, lịch ghi/dọn và ca nghiệm thu khi tắt M8. P-C02 cấp `journal.enabled` hiệu lực. Bên nối truyền cờ hiệu lực cùng từng tín hiệu và báo ngay qua `tick` khi giá trị của phạm vi đang hoạt động đổi. Để lưu lịch sử tắt/bật, gọi `observe_recording_setting` với phạm vi cấu hình thực sự đổi (Thư viện, Truyện hoặc Quyển), kể cả khi chưa có phiên. Quy trình đóng và mở lại kho nằm ở Bàn giao vòng 4.
- Phiếu kế có thể nhận là **P-C05**, đang `san_sang` độc lập với P-C03.

### Bất biến và hồi quy khi sửa duyệt vòng 2

| Mục | Bất biến | Bộ thử |
|---|---|---|
| C03-4 | Mỗi phạm vi đang tắt có một khoảng mở. Bật lại chốt chính khoảng đó. Kho chưa có phiên vẫn đọc được lịch sử, còn giao dịch bị tắt không góp số đếm hay thời lượng. | `review_disabled_gap_survives_reopening_an_empty_journal` |
| C03-4 | Hai phạm vi có lịch sử độc lập. Lô ghi thử lại giữ cùng khóa khoảng. | `unmeasured_gaps_keep_one_open_row_per_scope` và `review_close_ends_all_gaps_at_the_monotonic_observation` theo vòng 4 |
| C03-5 | Phiên viết và phiên sử dụng còn mở được khép theo mốc bền muộn nhất. Nếu chỉ có ngày của dòng đếm, đầu ngày theo độ lệch lúc ghi là cận dưới. Dấu `interrupted_estimated` và các mốc bền chính xác vẫn được giữ. | `review_reopening_uses_the_last_durable_count_day` (UTC+00 và UTC+07), cùng ca phục hồi theo quãng của vòng 1 |
| C03-6 | Phạm vi theo dòng đếm. Ở vòng 2, dòng rỗng dùng phạm vi phiên. Quyết định vòng 3 thay quy ước này. Chuyển Truyện giữ một ID phiên và mỗi giao dịch chỉ cộng một lần vào tổng Thư viện. | `review_count_detail_retains_the_story_at_the_edit` |

- Trước bản sửa, `cargo test -q --locked -p lilikan-core review_` cho 3 ca đỏ và 5 ca xanh trên nhánh vừa rebase. Ba ca đỏ xác nhận sai phạm vi dòng đếm, thiếu khoảng chưa đo và khép phiên vào ngày trước. Sau sửa, cả 8 ca đều xanh, không ca nào bị bỏ qua. `cargo test -q --locked -p lilikan-core unmeasured_gaps` đạt ca thử lại lô.
- Theo [quyết định vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/23#issuecomment-7435553831) và [MHT-04](../quy-trinh/mien-ho-tro.md), sai lệch 1 phút giữa các ô giờ trong ca lệch 1 ms thuộc dung sai. Giữ nội suy theo UTC và phân bổ phần dư lớn nhất. Việc giữ độ lệch sau khi gộp vẫn ở mức Nên sửa.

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

### Câu hỏi cho chủ dự án đã chốt

1. **C03-4 và C03-6.** Chủ dự án chọn bảng `act_unmeasured` và hai cột phạm vi cho phép rỗng trên `act_counts`. [Quyết định schema](https://github.com/nguyenvanhoang0/Lilikan/pull/23#issuecomment-7435867496)
2. **Tích hợp.** Chủ dự án giao cho P-B05. [Quyết định tích hợp](https://github.com/nguyenvanhoang0/Lilikan/pull/23#issuecomment-7435553831)
