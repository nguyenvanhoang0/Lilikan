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

**Commit** (nhánh `lam/P-B15-ranh-gioi-theo-tick`, đã rebase lên `main` có #100): `e225419` nhận phiếu; `df8ddb0` ca R4-01 và ca đảo thứ tự (đỏ); `6a7ea8d` sửa phát hiện ranh giới; `a739181` ảnh chụp SQLite bỏ `item_no`. Vòng 2: `0277f33` lịch điều khiển được và ca C1–C4 (đỏ); `a67ee95` worker theo bất biến 11 (a)–(c). Vòng 3: `2e3d479` ca C5 (đỏ); `db25a38` bất biến 11 (d); commit bàn giao này.

**Đã làm vòng 1** (`src-tauri/src/journal/worker.rs`)
- Chỉ `Signal::Tick` chạy `check_boundary` và thay `last`; hoạt động, đổi Doc, đóng kho và mốc nhận của lô dấu chỉ lấy giờ lịch từ mốc neo (bất biến 1). Nhịp do chính luồng tạo theo thứ tự đơn điệu, nên `anchors` tăng ngặt và `calendar` tìm trên danh sách có thứ tự (bất biến 2).
- Hạn nhịp kế tính từ nhịp trước, không từ tín hiệu cuối, để tín hiệu dày (lưu khi gõ liên tục) không hoãn nhịp và sinh `sleep` giả.

**Đã làm vòng 2** (duyệt vòng 1 #98, C1–C4; 17 §6.6 bất biến 11). Bất biến cơ chế phải giữ, mỗi điểm một bộ thử trong `tests/journal.rs`:
- (a) Mốc mở kho là mốc neo khởi tạo; luồng không có hạn nhịp nào trước `Opened` → `no_tick_before_the_open_signal` (C1).
- (b) Nhịp đến hạn: rút hết tín hiệu có sẵn (`Pace::ready`) rồi mới quan sát đồng hồ; nhịp không phát mục nào, không nâng sàn trước mục sớm hơn đang chờ → `a_due_tick_reads_the_queued_batch_first` (C2).
- (c) Nhịp dùng cờ ghi sau mọi tín hiệu đã rút → `a_due_tick_uses_the_flag_of_the_queued_doc_change` (C4); `Closed` trong lúc rút thì dừng, không có nhịp sau nó → `no_tick_after_a_queued_close` (C3).
- Để dựng đúng ca "luồng bận quá hạn nhịp trong khi tín hiệu đã nằm sẵn trong kênh", vòng lặp nhận nguồn tín hiệu và thời gian qua trait `Pace` (`run_with`); khi chạy thật là kênh và đồng hồ (`Channel`), bộ thử dùng lịch điều khiển được (`Schedule`). Không thêm tệp, feature hay phụ thuộc.
- Đỏ ở `0277f33` (`cargo test -q -p lilikan`, 4 lỗi, đúng "Được" của người duyệt): C1 `left: [(1797292804000, -60)]`; C2 `left: [("2026-12-15", 1)]`; C3 `left: [Some("clock_changed")]`; C4 `left: [Some("recording_disabled"), Some("closed")]`. Xanh từ `a67ee95`.
- Nên sửa (ca tín hiệu dày phụ thuộc lịch thực thi): `dense_signals_do_not_delay_the_tick` chuyển sang lịch điều khiển được (hoạt động mỗi giây tới +15.000 ms, đóng ở +22.000 ms). Đỏ khi tạm cho hạn nhịp đặt lại sau mỗi tín hiệu (`left: [Some("sleep")]`), xanh với mã thật; không còn phụ thuộc giờ thật.
- Hai mục Nên sửa còn lại (ảnh chụp so thứ tự nhận còn bỏ `scope_id` và các liên kết; mục Miền hỗ trợ và mã theo dõi việc đánh dấu hết hiệu lực) chưa làm, để phiếu dọn TL theo quyết định của chủ dự án. Mục Miền hỗ trợ đã có trong phiếu từ #99.

**Bộ thử vòng 1** (`src-tauri/src/tests/`)
- `a_late_batch_after_a_time_zone_tick_keeps_its_own_day` (R4-01) và `receive_order_of_a_tick_and_a_batch_does_not_change_the_journal` (so ảnh chụp `act_sessions`, `act_spans`, `act_counts`, `act_daily_totals`, `act_unmeasured`, bỏ khóa sinh ngẫu nhiên). Đỏ trên mã P-B14 (`df8ddb0`): `left: [("2026-12-15", 4)]`; xanh từ `6a7ea8d`.
- Ca B2 `a_forward_clock_change_between_two_signals_splits_the_session` (#86 C3) dựa vào hoạt động phát hiện ranh giới; đã thêm một nhịp giữa hai hoạt động, kết quả mong đợi giữ nguyên.

**Đã làm vòng 3** (duyệt vòng 2 #98, C5; 17 §6.6 bất biến 11 (d) ở #100). Bất biến cơ chế phải giữ: phép thử ngủ đo giữa hai nhịp liên tiếp; nhịp đầu so với lúc bắt đầu nhịp (lúc xử lý `Opened`), không với mốc mở kho; mốc mở kho vẫn là neo để so UTC và múi giờ.
- `Worker::beat_ms` giữ mốc của nhịp trước, hoặc lúc bắt đầu nhịp; phép thử `sleep` dùng nó, phép thử UTC và múi giờ vẫn so với quan sát trước (mốc mở kho hoặc nhịp trước).
- Hạn nhịp đo trên đồng hồ đơn điệu của `Clock` (`Clock::monotonic_ms`, `Channel::now_ms`) để lúc bắt đầu nhịp so được với mốc của nhịp.
- Bộ thử `a_slow_open_does_not_make_the_first_tick_a_sleep` (đúng ca của người duyệt): đỏ ở `2e3d479` (`left: [(…209200, Some(…213000), Some("sleep")), (…214200, Some(…214200), Some("closed"))]`), xanh từ `db25a38`: một phiên (5.200, 10.200, `closed`).
- C6 (`src-tauri/src/journal.rs` ngoài phạm vi): theo quyết định của chủ dự án không phải lỗi; #100 đã bổ sung tệp này vào Phạm vi sửa.

**Kiểm đã chạy vòng 3** (Linux, cục bộ): `cargo fmt --check` đạt; `cargo clippy --all-targets -- -D warnings` đạt; `cargo test` đạt (adapter 63/63, `lilikan-core` 321/321); `kiem_tra.py` 1872/0; `kiem_hop_dong.py` 212/0; `check_boundaries.py` 159/0; `check_generated_ts.py` khớp; `app/`: `pnpm run check` 0 lỗi, `lint` đạt, `format:check` đạt. CI: xem mô tả PR.

**`src-tauri/src/journal.rs`** (trong Phạm vi sửa từ #100): vòng 2 thêm `Pace`, `run_with` vào dòng `#[cfg(test)] pub(crate) use worker::…` có sẵn cho bộ thử; vòng 3 thêm `Clock::monotonic_ms`.

**Câu hỏi cho chủ dự án**
1. Mục Miền hỗ trợ của phiếu ghi "PR đóng phiếu đánh dấu hết hiệu lực ở hai chỗ đó" (`mien-ho-tro.md` MHT-04 và cuối 17 §6.6 bất biến 10). Hai tệp ngoài phạm vi sửa và chưa rõ "PR đóng phiếu" là PR này hay commit đóng phiếu của chủ dự án, nên chọn cách hẹp nhất: PR này không sửa hai tệp đó.
2. Ca B2 của #86 đổi đầu vào (thêm nhịp). Đổi đồng hồ giữa hai tín hiệu mà chưa có nhịp thì tín hiệu sau lấy giờ lịch theo mốc neo cũ tới nhịp kế (sai lệch tối đa một `nhip_quan_sat`, đã công bố).
3. `act_counts.item_no` trong một lô đánh theo thứ tự `session_id` ngẫu nhiên (N6), nên ca "giống hệt" bỏ cột này như `session_id`. Muốn tất định thì là việc của N6.
4. Không có nhịp trước `Opened` (bất biến 11 (a)): nếu không lấy được mốc mở (`Clock::observe` lỗi lúc mở kho, `Opened` không được gửi) thì luồng không tạo nhịp cho tới khi đóng. Đồng hồ lỗi thì nhịp cũng không quan sát được, nên không thêm xử lý.
(Câu hỏi vòng 1 về vòng lặp nhịp và về `Opened` tới sau nhịp đầu đã được quyết định 08/12 trả lời: bất biến 11. Phạm vi của `journal.rs`: #100.)

**Phiếu kế**: không có (phiếu không mở khóa phiếu nào).

**Hạn mức đã dùng**: không biết.
