# P-G26 · Chỉ mục tìm lỗi thì để lại dấu, tự thử lại, không chặn mở kho

- **Tạo lúc** 2026-12-30 10:45 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm, mở kho.
- **Bản sửa của** Không có. Tách 30/12 từ [P-G17](P-G17-don-worker-tim-va-sao-luu.md) theo mô phỏng [#1372](https://github.com/nguyenvanhoang0/Lilikan/pull/1372): ca «`updating` sai khi lượt chỉ mục lỗi» trái điều chủ dự án chọn 19/12 ở P-B54, và làm ngay vòng bắt kịp dừng hẳn.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5, N6), Hợp đồng · **Mô phỏng** #1372 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G26`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/search/worker.rs` | dòng 60–206 | 60–206 | 432 |
| 2 | `src-tauri/src/state.rs` | dòng 140–150 | 140–150 | 40 |
| 3 | `src-tauri/src/state.rs` | dòng 255–335 | 255–335 | 243 |
| 4 | `src-tauri/src/search/mod.rs` | dòng 30–50 | 30–50 | 74 |
| 5 | `src-tauri/src/search/wire.rs` | dòng 130–156 | 130–156 | 72 |
| 6 | `src-tauri/src/tests/search.rs` | dòng 165–186 | 165–186 | 55 |
| 7 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 175–206 | 175–206 | 106 |
| 8 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 385–407 | 385–407 | 71 |
| 9 | `crates/lilikan-core/src/foundation/n5_search/runner.rs` | dòng 8–24 | 8–24 | 83 |
| 10 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 120–160 | 120–160 | 135 |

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
| 5 | Mở Tìm kiếm hay tìm một câu khi đang kẹt | đánh thức luồng thử lại **một** lần cho mỗi lượt đọc trạng thái mới, không thành vòng lặp |
| 6 | Đóng chậm quá hạn | dòng chẩn đoán `close_slow` kèm thời gian, qua cùng đường |
| 7 | Hàng đợi chẩn đoán đầy vì lỗi dồn dập | mẫu của chỉ mục rớt thì bỏ qua, không bật cờ «thiếu ghi nhận» của số đo mở app (HP-01) |
| 8 | Ổ chứa nhật ký chỉ đọc; tắt ghi chẩn đoán ở Cài đặt | app chạy như thường; không ghi |
| 9 | Một lệnh còn giữ phiên kho lúc thoát app | bộ ghi vẫn đóng được, app không treo |
| 10 | Kho chỉ đọc (không có luồng) | `stalled` sai, như nay |

## Phạm vi sửa

`src-tauri/src/search/`, `src-tauri/src/state.rs`, `src-tauri/src/main.rs` (chỗ cấp tay cầm), `src-tauri/src/tests/`; `crates/lilikan-core/src/foundation/n6_framework/diagnostics/` (một hàm nhận mẫu lỗi); **một** mã loại mẫu `search_index` và mã kết quả `close_slow` ở `danh_muc_ma.toml` (phiếu cho phép); trường `stalled` ở `SearchStatusRes` và tệp sinh. Không đổi `n5_search/`, không lệnh mới, không bảng mới.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Tình trạng luồng (đang chạy, lỗi lượt gần nhất) giữ ở adapter, ghép vào `SearchStatusRes`; lõi không biết có luồng hay không.
- **Tay cầm ghi chẩn đoán không giữ đầu gửi sống:** `shutdown` chờ mọi đầu gửi đóng, nên dùng tham chiếu yếu (ca 9).
- Phiên luôn đăng ký nơi nhận báo commit, kể cả khi chưa có luồng; mỗi lượt báo mà thiếu luồng thì thử tạo.
- Nêu ở kế hoạch cách bộ thử làm hỏng việc tạo luồng (ca 4).
- Màn: câu ở Mục tiêu do [P-F43](P-F43-tim-kiem-chon-truyen-va-xem-doan-ke.md) làm. Không có nút «Thử lại»: ca 5 thay cho nút.
- [P-C36](P-C36-mo-kho-lon-nhanh.md) thêm phép kiểm nền: ai gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06.
- **Ngoài miền:** nút dựng lại chỉ mục (`search_index_rebuild`).

## Tiến độ

- [ ] Kế hoạch
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [ ] Ca `b54_failed_write_waits_for_next_commit` đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hạn đóng worker ([P-C38](P-C38-dong-app-dung-luc-ghi-chi-muc.md)).

## Bàn giao

Điền trước khi mở PR.
