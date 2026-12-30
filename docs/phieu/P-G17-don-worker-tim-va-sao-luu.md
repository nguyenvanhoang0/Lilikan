# P-G17 · Chỉ mục tìm lỗi thì để lại dấu, không chặn mở kho; sao lưu không chụp lại khi không có chữ mới (lõi)

- **Tạo lúc** 2026-12-30 06:05 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm, mở kho, sao lưu.
- **Bản sửa của** Không có. Các mục Nên sửa của lượt duyệt [#484](https://github.com/nguyenvanhoang0/Lilikan/pull/484) (P-B54) và [#1273](https://github.com/nguyenvanhoang0/Lilikan/pull/1273) (P-A92). TL gom 30/12 vào một phiếu để chỉ chạy CI một lần. TL sửa 30/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0630.md), mục 2, 8. TL sửa 30/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0830.md), mục 2.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N5, N7) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G17`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/search/worker.rs` | dòng 60–125 | 60–125 | 196 |
| 2 | `src-tauri/src/search/worker.rs` | dòng 165–206 | 165–206 | 145 |
| 3 | `src-tauri/src/state.rs` | dòng 255–301 | 255–301 | 135 |
| 4 | `src-tauri/src/backup/automatic.rs` | dòng 96–120 | 96–120 | 122 |
| 5 | `src-tauri/src/backup/automatic.rs` | dòng 336–364 | 336–364 | 133 |
| 6 | `src-tauri/src/tests/package_jobs/automatic/library.rs` | dòng 310–336 | 310–336 | 85 |
| 7 | `src-tauri/src/tests/wiki_volumes.rs` | dòng 10–40 | 10–40 | 89 |

## Mục tiêu

Chỉ mục tìm hỏng trên máy tác giả: nhật ký chẩn đoán có mã lỗi để tra. Nay dòng đó chỉ ra `stderr`, mà bản phát hành không có cửa sổ lệnh nên mất hẳn. Luồng chỉ mục không khởi động được: kho vẫn mở, vẫn viết và lưu.

## Bất biến

1. Nhật ký chỉ có mã lỗi, không có chữ của tác giả, tên hay đường dẫn kho.
2. Lỗi ở việc nền của chỉ mục không bao giờ chặn mở, viết, lưu, đóng kho.
3. Toàn Thư viện quá hạn mà không có revision mới: chụp để so nhiều nhất một lần.
4. Ghi nhật ký lỗi thì bỏ qua, không thử lại, không làm chậm đóng app.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Lượt chỉ mục lỗi `io.unreadable` | một dòng chẩn đoán có mã; hết lỗi rồi lỗi lại thì ghi lại, lỗi liền nhau cùng mã không ghi đầy nhật ký |
| 2 | Đóng chậm quá hạn | có dòng chẩn đoán như nay, qua cùng đường |
| 3 | Không tạo được luồng chỉ mục | kho mở được, viết và lưu được; có dòng chẩn đoán; `updating` **sai** vì không ai đang dựng, nên màn không báo «Đang dựng» mãi; lượt ghi kế hoặc «Thử lại» thử tạo luồng lại. Luật này thắng phép kiểm nền chưa xong của [P-C36](P-C36-mo-kho-lon-nhanh.md): luồng không chạy thì không bao giờ báo đang cập nhật |
| 3b | Lượt chỉ mục gần nhất lỗi, chưa có lượt mới | `updating` sai; lượt tìm vẫn ra kết quả của chỉ mục cũ |
| 3c | Hàng đợi chẩn đoán đầy vì lỗi dồn dập | mẫu của chỉ mục bị rớt thì bỏ qua, không bật cờ «thiếu ghi nhận» của số đo mở app (HP-01) |
| 4 | Ổ chứa nhật ký chỉ đọc | app chạy như thường |
| 5 | Toàn Thư viện quá hạn; mở Chương, gõ rồi xóa đúng chỗ đó trước khi tự lưu, rời trang; làm ba lần | chụp để so đúng một lần; nay bốn lần |
| 6 | Như ca 5 nhưng lần ba có chữ mới | lần ba chụp và có bản mới |
| 7 | Doc lưu xen giữa lúc đang chụp | lượt sau vẫn chụp, như nay |

## Phạm vi sửa

`src-tauri/src/search/worker.rs`, `src-tauri/src/state.rs` (chỉ chỗ khởi động worker), `crates/lilikan-core/src/foundation/n5_search/` (chỉ nguồn của `updating`), `src-tauri/src/backup/automatic.rs`, chỗ gọi `note_saved` ở `src-tauri/src/editor.rs`; `crates/lilikan-core/src/foundation/n6_framework/diagnostics/` (một hàm nhận mẫu lỗi), **một** mã loại mẫu mới ở `danh_muc_ma.toml` (phiếu cho phép); bộ thử tương ứng. Không lệnh mới, không bảng mới.

## Hợp đồng

- Màn đọc `updating` theo [P-F32](P-F32-man-tim-kiem-noi-dung-phan-da-doc.md): chỉ mục cũ mà không cập nhật được thì có câu và «Thử lại» ([P-F43](P-F43-tim-kiem-chon-truyen-va-xem-doan-ke.md) làm phần màn).
- Dòng chẩn đoán là một hàng `diag_samples`: loại mẫu mới cho chỉ mục tìm, mã lỗi ở `result_code`. Tắt ghi chẩn đoán ở Cài đặt thì không ghi.
- Chỉ xóa `compared_at` khi lượt lưu ra revision mới. [P-F44](P-F44-khep-phien-luon-co-moc.md) có thể cho lượt khép phiên tạo mốc mà không có chữ mới: mốc đó cũng không xóa dấu.
- Ở ca `an_overdue_library_without_changes_is_compared_at_most_once`, đưa `ed_doc_open` vào vòng lặp để ca đỏ được khi bỏ `compared_at`.
- `Shelf` ở `wiki_volumes.rs` khai `app` trước `root`, để kho đóng trước khi xóa thư mục.
- [P-E94](P-E94-bao-loi-sao-luu-dung-truyen.md), [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md) cũng sửa `automatic.rs`; bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06.
- **Ngoài miền:** hiện lỗi chỉ mục ở giao diện.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 5 đỏ trước khi sửa.
- [ ] Chạy trọn bộ thử Tauri không còn dòng `Search index update failed: io.unreadable` lạc ở `wiki_volumes`.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hạn đóng worker ([P-C38](P-C38-dong-app-dung-luc-ghi-chi-muc.md)).

## Bàn giao

Điền trước khi mở PR.
