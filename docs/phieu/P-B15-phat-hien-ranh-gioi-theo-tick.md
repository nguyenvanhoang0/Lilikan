# P-B15 · Phát hiện ranh giới chỉ theo tick

- **Làn** B · **Bước** 4 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B14](P-B14-tin-hieu-thao-tac-editor-cho-nhat-ky.md) · **Mở khóa** —

## Mục tiêu

Mốc neo của miền đồng hồ (17 §6.6 bất biến 10) chỉ do tick của worker mở, theo thứ tự đơn điệu, kể cả khi lô IPC đã lấy mốc nhận tới worker sau tick. Tách từ P-B14 ngày 08/12 sau duyệt vòng 4 PR #93 (R4-01): `check_boundary` thay quan sát cuối theo thứ tự nhận, nên mốc nhận của một lô IPC cũ đến sau tick đổi múi giờ tạo neo mất thứ tự và ghi sai ngày cho dấu về sau.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.6 bất biến 8, 10; MHT-04
- Duyệt vòng 4 PR #93 (ca R4-01) và bình luận quyết định của chủ dự án trên #93
- `src-tauri/src/journal/worker.rs` (`check_boundary`, `calendar`), `src-tauri/src/journal.rs` (`marks`)

## Quyết định 08/12 sau duyệt vòng 1 (PR #98)

- C1–C4 cùng một gốc: tick được tạo khi đến hạn trong lúc kênh còn tín hiệu có mốc sớm hơn. Sửa theo 17 §6.6 **bất biến 11**: (a) không tick trước `Opened`, mốc mở kho là neo khởi tạo (C1); (b) rút kênh trước khi tick (C2); (c) trạng thái tại mốc tick, không tick sau `Closed` (C3, C4).
- Bất biến 1 của phiếu ("chỉ tick mở mốc neo") đọc cùng bất biến 11 (a): neo đầu là mốc mở kho.
- Vòng 2 chỉ xét bất biến 11 và bốn ca C1–C4 của người duyệt; các ca hồi quy P-B14 giữ nguyên. Nên làm luôn ca tín hiệu dày bằng đồng hồ điều khiển được.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; IPC chậm theo P-B14; worker bận quá hạn nhịp; đổi đồng hồ, múi giờ, ngủ theo MHT-04.
- Khi P-B15 gộp, miền tạm thời của R4-01 (17 §6.6 bất biến 10, MHT-04) hết hiệu lực; PR đóng phiếu đánh dấu hết hiệu lực ở hai chỗ đó.

## Quyết định 08/12 sau duyệt vòng 2 (PR #98)

- C1–C4 đã sửa. **C5** (mở kho chậm làm tick đầu bị tính là ngủ) sửa theo 17 §6.6 bất biến 11 (d): phép thử ngủ đo giữa hai tick liên tiếp, tick đầu so với lúc bắt đầu nhịp sau `Opened`. Ca bắt buộc: `Opened` tới sau 5.100 ms, hoạt động ở +5.200, +9.000, +10.200 ms, đóng ở +11.100 ms → một phiên sử dụng kết `closed`.
- **C6 không phải lỗi:** `src-tauri/src/journal.rs` là tệp gốc của mô-đun `journal/`; phạm vi sửa ghi thiếu, đã bổ sung dưới đây.
- **Vòng 3 là vòng cuối trước Dừng vá**, chỉ xét C5.

## Phạm vi sửa

`src-tauri/src/journal/`, `src-tauri/src/tests/`, `src-tauri/src/journal.rs` (tệp gốc của mô-đun `journal/`, bổ sung 08/12)

## Bất biến (bắt buộc)

1. Chỉ tick của worker phát hiện ranh giới và mở mốc neo. Mốc nhận của lô IPC chỉ dùng để quy mốc dấu (`mốc nhận − age_ms`), không bao giờ thay quan sát cuối dùng cho phát hiện.
2. Danh sách mốc neo tăng ngặt theo đồng hồ đơn điệu; `calendar` tìm trên danh sách luôn có thứ tự.
3. Kết quả ghi bền không phụ thuộc thứ tự nhận giữa tick và lô IPC khi mọi mốc giữ nguyên.

## Tiến độ

- [x] Viết ca R4-01 và ca đảo thứ tự nhận trước, đỏ với mã P-B14
- [x] Sửa phát hiện ranh giới theo bất biến 1–2

## Nghiệm thu

- [x] Ca R4-01 (đúng mốc của lượt duyệt vòng 4 #93): ngày 15/12 và 14/12 mỗi ngày 2 tiếng; chỉ một lần đổi múi giờ tại tick +6.800 ms
- [x] Cùng dữ liệu, đảo thứ tự nhận giữa tick và lô A: kết quả SQLite giống hệt
- [x] Bảng ca 10 ô của bất biến 10 và các ca hồi quy của P-B14 vẫn đạt
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không đổi hợp đồng `cfg_activity_mark`, quy tắc đếm, cửa sổ sắp xếp.

## Bàn giao

**Commit** (nhánh `lam/P-B15-ranh-gioi-theo-tick`): `a6be6df` nhận phiếu; `f3a5b1a` ca R4-01 và ca đảo thứ tự (đỏ); `a0f447f` sửa phát hiện ranh giới; `1f9b695` ảnh chụp SQLite bỏ `item_no`; commit bàn giao này.

**Đã làm** (`src-tauri/src/journal/worker.rs`)
- Chỉ `Signal::Tick` chạy `check_boundary` và thay `last`; mốc mở kho chỉ mở mốc neo đầu khi chưa có nhịp nào. Hoạt động, đổi Doc, đóng kho và mốc nhận của lô dấu chỉ lấy giờ lịch từ mốc neo (bất biến 1). Nhịp do chính luồng tạo theo thứ tự đơn điệu, nên `anchors` tăng ngặt và `calendar` tìm trên danh sách có thứ tự (bất biến 2).
- Vòng lặp `run` tính hạn nhịp kế từ nhịp trước (không từ tín hiệu cuối); nhịp đã tới hạn chạy trước tín hiệu đang chờ trong kênh. Cần vì trước đây mọi tín hiệu thay được nhịp: khi chỉ nhịp phát hiện, tín hiệu dày hơn `nhip_quan_sat` (lưu khi gõ liên tục, `tu_luu_lang` 1,5 s) sẽ hoãn nhịp và sinh ranh giới `sleep` giả.

**Bộ thử** (`src-tauri/src/tests/`)
- `a_late_batch_after_a_time_zone_tick_keeps_its_own_day` (R4-01, đúng mốc của người duyệt) và `receive_order_of_a_tick_and_a_batch_does_not_change_the_journal` (so ảnh chụp `act_sessions`, `act_spans`, `act_counts`, `act_daily_totals`, `act_unmeasured`, bỏ khóa sinh ngẫu nhiên).
- Đỏ trên mã P-B14 (`f3a5b1a`): `cargo test -q -p lilikan late_batch` → `left: [("2026-12-15", 4)]`, `right: [("2026-12-14", 2), ("2026-12-15", 2)]`; `cargo test -q -p lilikan receive_order` → ảnh chụp khác ở phiên, quãng, dòng đếm và tổng ngày (lượt nhịp-trước ghi cả bốn tiếng vào 15/12 và có thêm lần chốt `clock_changed`). Xanh từ `a0f447f`.
- `dense_signals_do_not_delay_the_tick` (nhịp thật 250 ms, tín hiệu mỗi 100 ms trong 2,5 s): đỏ khi chỉ đổi phát hiện mà giữ vòng lặp cũ (`[Some("sleep")]`), xanh với vòng lặp mới; chạy lại 4 lần đều xanh.
- Ca B2 `a_forward_clock_change_between_two_signals_splits_the_session` (#86 C3) dựa vào hoạt động phát hiện ranh giới; đã thêm một nhịp giữa hai hoạt động, kết quả mong đợi giữ nguyên.
- Thêm helper `standalone_journal_with` (nhịp và mốc mở kho cho trước) trong `tests/journal.rs`.

**Kiểm đã chạy** (Linux, cục bộ): `cargo fmt --check` đạt; `cargo clippy --all-targets -- -D warnings` đạt; `cargo test` đạt (adapter 58/58, `lilikan-core` 321/321); `kiem_tra.py` 1872/0; `kiem_hop_dong.py` 212/0; `check_boundaries.py` 159/0; `check_generated_ts.py` khớp; `app/`: `pnpm run check` 0 lỗi, `lint` đạt, `format:check` đạt. CI ([#98](https://github.com/nguyenvanhoang0/Lilikan/pull/98)): xanh 5/5 trên Linux và Windows ở `78428e5` ([lượt chạy](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47985133246)).

**Câu hỏi cho chủ dự án**
1. Miền tạm thời của R4-01 ở `docs/quy-trinh/mien-ho-tro.md` (ghi chú 08/12 của MHT-04) và câu "Miền tạm thời…" cuối 17 §6.6 bất biến 10 ghi "cho tới khi P-B15 gộp". Hai tệp ngoài phạm vi sửa nên phiếu không xóa; cần một PR làn TL (hoặc chủ dự án) đánh dấu hết hiệu lực khi gộp.
2. Vòng lặp nhịp theo hạn (mục Đã làm) là thay đổi cần thiết để bất biến 1 không làm hỏng phát hiện ngủ máy, không phải cơ chế mới; xin xác nhận nằm trong phiếu.
3. Ca B2 của #86 đổi đầu vào (thêm nhịp). Theo 17 §6.6 bất biến 10, đổi đồng hồ giữa hai tín hiệu mà chưa có nhịp thì tín hiệu sau lấy giờ lịch theo mốc neo cũ cho tới nhịp kế (sai lệch tối đa một `nhip_quan_sat`, đã công bố). Chọn cách hẹp nhất: không phát hiện ở tín hiệu.
4. Mốc mở kho tới worker sau nhịp đầu (đọc phạm vi tắt ghi lâu hơn `nhip_quan_sat`, ca rất hiếm): mốc mở không mở mốc neo, nhịp đầu đã mở. Chọn cách hẹp nhất, không thêm xử lý.
5. `act_counts.item_no` trong một lô đánh theo thứ tự `BTreeMap` mà khóa đầu là `session_id` sinh ngẫu nhiên (N6, `lilikan-core`), nên đổi giữa hai lượt chạy kể cả khi cùng thứ tự nhận. Ca "giống hệt" bỏ `item_no` như `session_id`. Nếu cần `item_no` tất định thì là việc của N6, ngoài phạm vi phiếu này.

**Phiếu kế**: không có (phiếu không mở khóa phiếu nào).

**Hạn mức đã dùng**: không biết.
