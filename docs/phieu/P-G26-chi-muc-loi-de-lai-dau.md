# P-G26 · Chỉ mục tìm lỗi thì để lại dấu, tự thử lại, không chặn mở kho

- **Tạo lúc** 2026-12-30 10:45 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm, mở kho.
- **Bản sửa của** Không có. Tách 30/12 từ [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md) theo mô phỏng [#1372](https://github.com/nguyenvanhoang0/Lilikan/pull/1372): ca «`updating` sai khi lượt chỉ mục lỗi» trái điều chủ dự án chọn 19/12 ở P-B54, và làm ngay vòng bắt kịp dừng hẳn. TL chốt 30/12 theo mô phỏng vòng 2 [#1380](https://github.com/nguyenvanhoang0/Lilikan/pull/1380). TL sửa 30/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1130.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5, N6), Hợp đồng · **Mô phỏng** #1380 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G26`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/state.rs` | dòng 140–150 | 140–150 | 33 |
| 2 | `src-tauri/src/state.rs` | dòng 255–335 | 255–335 | 270 |
| 3 | `src-tauri/src/search/mod.rs` | dòng 30–50 | 30–50 | 73 |
| 4 | `src-tauri/src/search/wire.rs` | dòng 130–156 | 130–156 | 94 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 175–206 | 175–206 | 138 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 385–407 | 385–407 | 98 |
| 7 | `crates/lilikan-core/src/foundation/n5_search/runner.rs` | dòng 8–24 | 8–24 | 83 |
| 8 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 120–160 | 120–160 | 135 |
| 9 | `src-tauri/src/search/worker.rs` | dòng 1–206 | 1–206 | 637 |
| 10 | `src-tauri/src/tests/search.rs` | dòng 141–186 | 141–186 | 143 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 360–374 | 360–374 | 75 |

## Mục tiêu

Chỉ mục tìm hỏng trên máy tác giả: nhật ký chẩn đoán có mã lỗi để tra, và Tìm kiếm nói thật «Chỉ mục chưa cập nhật được, kết quả có thể thiếu chữ mới». Nay lỗi chỉ ra `stderr`, mà bản phát hành không có cửa sổ lệnh nên mất hẳn, còn màn cứ ghi «Đang cập nhật» mãi. Luồng chỉ mục không khởi động được: kho vẫn mở, vẫn viết và lưu.

## Bất biến

1. Nhật ký chỉ có mã lỗi, không có chữ của tác giả, tên hay đường dẫn kho; không nhận `detail` của `AppError`.
2. Lỗi ở việc nền của chỉ mục không bao giờ chặn mở, viết, lưu, đóng kho.
3. `updating` giữ nghĩa của [P-B54](P-B54-vong-doi-worker-tim-kiem.md) (chủ dự án chọn 19/12): đúng tới khi chỉ mục bắt kịp. «Đang kẹt» là trường riêng.
4. Lỗi một lần không làm luồng ngừng thử: lượt lưu sau vẫn bắt kịp.
5. Ghi nhật ký lỗi thì bỏ qua, không thử lại, không làm chậm đóng app.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Lượt chỉ mục lỗi `io.unreadable` | một dòng chẩn đoán có mã; hết lỗi rồi lỗi lại thì ghi lại; lỗi liền nhau cùng mã không ghi đầy nhật ký |
| 2 | Lỗi một lần, rồi lưu tiếp | bắt kịp; `stalled` về sai |
| 3 | Lượt gần nhất lỗi, chưa có lượt mới | `updating` đúng và `stalled` đúng; lượt tìm vẫn ra kết quả của chỉ mục cũ |
| 4 | Không tạo được luồng, hoặc lỗi khác lúc khởi động luồng | kho mở, viết, lưu, đóng được; có dòng chẩn đoán; `stalled` đúng; lượt lưu kế và lần mở kho sau thử tạo lại |
| 5 | Tìm khi đang kẹt | mỗi câu tìm **mới** thử lại một lần, cách lần thử trước ít nhất 30 giây; chưa có luồng (ca 4) thì lượt đó thử tạo luồng (Quyết định TL 30/12, [#1409](https://github.com/nguyenvanhoang0/Lilikan/pull/1409#issuecomment-8212559290)); lượt đọc trạng thái (`search_status`) chỉ đọc, không đánh thức: màn gọi nó mỗi 250 ms khi `updating` đúng |
| 6 | Đóng chậm quá hạn | dòng chẩn đoán `close_slow` kèm thời gian, qua cùng đường |
| 7 | Hàng đợi chẩn đoán đầy vì lỗi dồn dập | mẫu của chỉ mục rớt thì bỏ qua, không bật cờ «thiếu ghi nhận» của số đo mở app (HP-01) |
| 8 | Ổ chứa nhật ký chỉ đọc; tắt ghi chẩn đoán ở Cài đặt | app chạy như thường; không ghi |
| 9 | Một lệnh còn giữ phiên kho lúc thoát app | bộ ghi vẫn đóng được, app không treo |
| 10 | Kho chỉ đọc (không có luồng) | chỉ mục chưa đủ thì `stalled` **đúng**, đủ rồi thì sai; không ghi chẩn đoán, không thử lại |
| 11 | Để màn Tìm kiếm mở 60 giây khi đang kẹt | không có lượt thử nào do màn đọc trạng thái |
| 12 | Chỉ mục kẹt, lỗi hết sau 1 phút, tác giả chỉ đọc rồi tìm một câu khác | chỉ mục bắt kịp, không phải mở lại app |

## Phạm vi sửa

`src-tauri/src/search/`, `src-tauri/src/state.rs`, `src-tauri/src/main.rs` (chỗ cấp tay cầm), `src-tauri/src/tests/`; `crates/lilikan-core/src/foundation/n6_framework/diagnostics/` (một hàm nhận mẫu lỗi); **một** mã loại mẫu `search_index` và mã kết quả `close_slow` ở `danh_muc_ma.toml` (phiếu cho phép); trường `stalled` ở `SearchStatusRes`, `app/src/lib/bridge/sample-search.ts` (trả `false`) và tệp sinh. Không đổi `n5_search/`, không lệnh mới, không bảng mới.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Tình trạng luồng (đang chạy, lỗi lượt gần nhất) giữ ở adapter, ghép vào `SearchStatusRes`; lõi không biết có luồng hay không.
- **Tay cầm ghi chẩn đoán không giữ đầu gửi sống:** `shutdown` chờ mọi đầu gửi đóng, nên dùng tham chiếu yếu (ca 9).
- Phiên giữ **nơi nhận báo commit duy nhất** (kho chỉ có một ô `observe_workspace_commits`), kể cả khi chưa có luồng; `SearchWorker::start` không ghi đè; mỗi lượt báo mà thiếu luồng thì thử tạo.
- Mỗi mẫu lỗi một `sample_id` mới; khóa mới ở `[diagnostics]` của danh mục kê trong kế hoạch.
- Nêu ở kế hoạch cách bộ thử làm hỏng việc tạo luồng (ca 4).
- Màn: câu ở Mục tiêu do [P-F43](P-F43-tim-kiem-chon-truyen-va-xem-doan-ke.md) làm. Không có nút «Thử lại»: ca 5 thay cho nút.
- [P-C36](P-C36-mo-kho-lon-nhanh.md) thêm phép kiểm nền: ai gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06.
- **Ngoài miền:** nút dựng lại chỉ mục (`search_index_rebuild`).

## Tiến độ

- [x] Kế hoạch (không nộp riêng, theo `lam-tu-dong.md` mục 4)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [x] Ca `b54_failed_write_waits_for_next_commit` đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1409 đã duyệt Đạt.

## Không làm

Đổi hạn đóng worker ([P-C38](P-C38-dong-app-dung-luc-ghi-chi-muc.md)).

## Bàn giao

- **Đã đọc** 11/11, báo cáo mô phỏng #1380.
- **Đã xong** Lượt chỉ mục lỗi để lại dòng `search_index` kèm mã lỗi trong nhật ký chẩn đoán, và `search_status` có thêm `stalled`. Phiên kho giữ nơi nhận báo commit (`src-tauri/src/search/indexing.rs`): thiếu luồng thì lần mở kho, lượt lưu hoặc câu tìm mới thử tạo lại. Không lỗi nào của luồng chỉ mục còn chặn mở kho.
- **Khóa mới ở `[diagnostics]`** `search_index_kind`, `search_index_close_slow`. Mã lạ được ghi thành `internal.bug`, nên chữ ngoài danh mục không vào nhật ký. Tham số mới `[tim] thu_lai_chi_muc_ket` = 30.000 ms, theo số ở Quyết định TL.
- **Cách làm hỏng việc tạo luồng (ca 4)** bộ thử xin ngăn xếp 2^60 byte để hệ điều hành từ chối thật ở `spawn`, qua cờ `refuse_search_thread` chỉ có trong bản thử.
- **Ca đỏ** ca 1, 3, 4, 5, 6, 8, 10 đỏ trên mã cũ; ca 5 (luật mới) và ca 12 đỏ trên luật «một lần mỗi lần kẹt»; ca 9 xanh sẵn vì mã cũ chưa có tay cầm; ca 7 là bộ thử lõi của hàm mới.
- **Chi tiết `stalled`** ca 4 đúng theo bảng cả khi chỉ mục đã đủ mà không có luồng. Các lần khác chỉ đúng khi `updating` đúng, để màn không giữ câu báo kẹt ở khoảnh khắc luồng vừa bắt kịp.
- **`main.rs` không phải sửa** `keep_session` lấy tay cầm từ bộ ghi mà `setup_desktop` đã gắn.
- **Kiểm** (Linux, mã cuối) fmt, Clippy, SQLite, hợp đồng, mọi `tools/check_*.py`, pnpm check, lint, format:check đạt. Tauri 528 ca đạt. Lõi đạt, trừ ba ca `p_c13_…` về chỉ mục chỉ đọc: đỏ khi chạy bằng root, đạt bằng người dùng thường. 115 ca Playwright của Tìm kiếm đạt (chạy trước khi làm ca 12, sau đó không đổi mã giao diện). CI Tauri Windows xanh ở `45f0aa4c`, trước khi đổi ca 5.
- **Còn mở** CI ở commit cuối. Chạm #1344 (`wire.rs`, `worker.rs`, `tests/search.rs`) và #1365 (`mod.rs`, `wire.rs`, `sample-search.ts`): bên gộp sau lấy `main`.
- **Tiêu hao** 1 phiên; không có số đo hạn mức.
- **Câu hỏi cho TL** «Cách lần thử trước 30 giây»: mã đo từ lần thử lại **do tìm**, nên câu tìm đầu tiên ngay sau một lượt lưu lỗi được thử liền. TL có muốn đo cả từ lượt lưu lỗi không?

**Đóng phiếu (TL, 30/12):** PR #1409 đã gộp vào `main` qua PR ghép #1478. Giữ cách đo 30 giây từ lần thử lại do tìm. Mô tả `search_status` vào PR danh mục kế.
