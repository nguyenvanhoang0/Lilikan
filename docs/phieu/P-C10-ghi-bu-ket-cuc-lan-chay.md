# P-C10 · Ghi bù kết cục của lần chạy bị ngắt và mốc Thư viện của HP-01

- **Làn** C · **Bước** S3 · **Cỡ** S · **Hạng** Đầu nhóm · **Dấu** Cơ chế (N0, N8) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C05](P-C05-bo-ghi-chan-doan.md), [P-A10](P-A10-tach-kho-theo-may.md); chốt dòng **Cần chốt trước `san_sang`** dưới · **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C10`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md` | 2.5. Hiệu năng, độ ổn định và khả năng hoàn thành tác vụ › dòng HP-01 | 120–120 | 50 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.5. Điểm đo và kết quả theo luồng › dòng HP-01, HP-10 · Phiên chạy app | 395–395 | 102 |
| 3 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 9. Ma trận nghiệm thu hợp nhất › dòng KT-25 · Mốc sẵn sàng và phiên app | 666–666 | 68 |
| 4 | `docs/phieu/P-C05-bo-ghi-chan-doan.md` | Bàn giao | 51–69 | 640 |
| 5 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 269–285 | 269–285 | 69 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | toàn tệp | 1–331 | 1.002 |
| 7 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/storage.rs` | toàn tệp | 1–358 | 1.022 |
| 8 | `app/src/lib/workspace/diagnostics.ts` | toàn tệp | 1–100 | 474 |

## Mục tiêu

Số đo HP-01 và HP-10 đọc được sau các lần app bị ngắt. Phát hiện khi đọc `diagnostics.sqlite3` sau người kiểm P-B10 trên Windows ngày 08/12:

1. Hai lần chạy bị tắt (`CB5E4BDF` 15:02, `C89A04AA` 15:05) có `diag_runs.outcome` trống mãi; lần mở sau không ghi bù. `danh_muc_ma.toml` đã có `run_outcome = ["clean", "crash", "forced_close", "unknown"]`.
2. Mốc `library_ready` được ghi cả khi tác giả vào Viết tiếp rồi mới tự bấm sang Thư viện (64 giây ngày 07/12, 188 giây ngày 08/12), làm lệch số đo "Thư viện thao tác được" lúc khởi động.

## Bất biến

(TL điền trước `san_sang`, sau khi chốt các dòng Cần chốt.)

## Bảng ca

(TL điền trước `san_sang`: sự kiện × điểm ngắt × thứ tự.)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/diagnostics/`. Phần mốc `library_ready` ở giao diện (`app/src/lib/workspace/diagnostics.ts`) là làn B: ghi lý do trong PR hoặc tách phiếu B nếu người duyệt yêu cầu.

## Hợp đồng

Không thêm lệnh, không đổi DDL. Dùng mã có sẵn trong `danh_muc_ma.toml`.

## Dữ liệu

Cập nhật `diag_runs.outcome` của lần chạy trước còn trống khi bộ ghi khởi động.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; một tiến trình chính mỗi lần chạy.
- **Cần chốt trước `san_sang`:** căn cứ phân biệt `crash`, `forced_close` và `unknown` trong v0 (mặc định hẹp: lần chạy không có tín hiệu kết thúc ghi `unknown`); `library_ready` chỉ ghi khi Thư viện là màn hình đầu của lần chạy, hay ghi riêng loại mốc.

## Tiến độ

- [ ] Viết ca đỏ: lần chạy không chốt kết cục, khởi động lần sau
- [ ] Ghi bù kết cục theo quyết định đã chốt
- [ ] Sửa mốc `library_ready` theo quyết định đã chốt
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Ca: sau một lần chạy không có tín hiệu kết thúc, lần khởi động sau ghi kết cục của lần đó; lần chạy đóng êm vẫn là `clean`
- [ ] Ca: lần chạy vào Viết tiếp rồi mới sang Thư viện ghi mốc đúng quyết định đã chốt
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không thêm `warm`, `after_sleep` (B05-Q3, để sau).

## Bàn giao

(Người làm điền khi xong)
