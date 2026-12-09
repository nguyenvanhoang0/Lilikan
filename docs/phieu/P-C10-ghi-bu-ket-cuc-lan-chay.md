# P-C10 · Ghi bù kết cục của lần chạy bị ngắt và mốc Thư viện của HP-01

- **Làn** C · **Bước** S3 · **Cỡ** S · **Hạng** Đầu nhóm · **Dấu** Cơ chế (N0, N8) · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-C05](P-C05-bo-ghi-chan-doan.md), [P-A10](P-A10-tach-kho-theo-may.md) · **Mở khóa** —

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

Chốt 09/12 (TL).

1. **Ghi bù kết cục.** Khi bộ ghi chẩn đoán khởi động, mọi dòng `diag_runs` của **lần chạy trước** còn `outcome` trống được ghi `unknown`; lần chạy hiện tại không bị chạm. Ví dụ: `CB5E4BDF` (End task 15:02) trống → lần mở 15:05 ghi `unknown`.
2. **Một lần, không đổi.** Ghi bù chạy lại không đổi gì; dòng đã có `outcome` (kể cả `clean`) không bao giờ bị ghi đè. Ví dụ: lần đóng êm ghi `clean` trước khi thoát; lần mở sau vẫn `clean`.
3. **Mốc Thư viện lúc khởi động.** `library_ready` chỉ ghi khi **màn đầu tiên** hiển thị sau khởi động là Thư viện; lần chạy mở thẳng vào Viết tiếp thì không có mốc này, kể cả khi sau đó tác giả tự sang Thư viện. Ví dụ: lần chạy 07/12 vào Viết tiếp, 64 giây sau sang Thư viện → không ghi `library_ready`.

## Bảng ca

| Lần chạy trước kết thúc | Lần khởi động sau | `outcome` của lần trước |
|---|---|---|
| Đóng êm | Mở kho | `clean` (không đổi) |
| End task giữa lúc gõ | Mở kho | `unknown` |
| Bị ngắt trước khi mở kho xong | Mở kho | `unknown` |
| Hai lần liền bị ngắt | Mở kho lần ba | Cả hai `unknown` |
| Bị ngắt | Mở kho, rồi ngắt ngay trong lúc ghi bù | Lần mở kế tiếp vẫn ghi được `unknown`; không dòng nào bị ghi hai lần |

| Màn đầu sau khởi động | Sau đó | `library_ready` |
|---|---|---|
| Thư viện (không có điểm Viết tiếp) | — | Có, tại lúc Thư viện thao tác được |
| Viết tiếp | Tác giả bấm sang Thư viện | Không |
| Hộp chọn kho, chọn xong vào Thư viện | — | Có |
| Thư viện, lần tải Kệ đầu báo lỗi | Tác giả bấm Thử lại, Kệ hiện | Không |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/diagnostics/`; phần mốc `library_ready` ở giao diện: `app/src/lib/workspace/diagnostics.ts` và `app/src/app/App.svelte` (chỉ chỗ nối tín hiệu `libraryReady()`, không đổi gì trên màn hình), ghi lý do làn B trong PR, không tách phiếu (quyết định 09/12).

## Quyết định của TL (09/12, duyệt kế hoạch #113)

- **Ca hồi quy.** Ô "Đóng êm → `clean`", "Thư viện đầu → Có" và "Hộp chọn → Có" đã đúng trên mã cũ: ghi là ca hồi quy ([phien-code.md](../quy-trinh/phien-code.md) §3). Bảng kết cục đỏ ở bốn ô ngắt; bảng mốc đỏ ở ô Viết tiếp → Thư viện và ô màn lỗi.
- **Màn lỗi trước Thư viện: không ghi mốc.** Số đo khi đó gồm cả thời gian tác giả đọc lỗi. Ví dụ: Kệ lỗi `db.busy` ở giây 2, bấm Thử lại ở giây 9, Kệ hiện → 0 mốc `library_ready` cho lần khởi động này. Trong miền; thêm thành hàng thứ tư của bảng mốc.
- **Cách kiểm bảng mốc.** Quyết định "lần khởi động này có ghi `library_ready` không" tách thành hàm thuần trong `diagnostics.ts`, nhận dãy màn đã hiện từ lúc khởi động; kiểm đủ bốn hàng bằng `node:test`. Playwright chỉ giữ ô Viết tiếp → Thư viện trên đường thật. Không sửa `sample-commands.ts` (bản mẫu `vaultOpen` luôn trả `opened`, không dựng được hộp chọn).
- **Ca 4** kiểm theo ID ngay trước lần ngắt thứ hai (phiên 1 đã `unknown`, phiên 2 còn NULL); **ca 5** đếm số lần cập nhật đã commit theo ID, không chỉ so giá trị.

## Hợp đồng

Không thêm lệnh, không đổi DDL. Dùng mã có sẵn trong `danh_muc_ma.toml`.

## Dữ liệu

Cập nhật `diag_runs.outcome` của lần chạy trước còn trống khi bộ ghi khởi động.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; một tiến trình chính mỗi lần chạy.
- Ngoài miền: phân biệt `crash` với `forced_close` (cần tín hiệu từ hệ điều hành, để phiếu sau); hai tiến trình chính cùng mở một kho (MHT-05); đồng hồ trước 1970 (MHT-04); `diagnostics.sqlite3` bị sửa tay hoặc do bản khác Lilikan tạo (MHT-02); mốc `warm`, `after_sleep` (B05-Q3).
- **Đã chốt 09/12:** v0 **không phân biệt** `crash` và `forced_close` (chưa có tín hiệu từ hệ điều hành); lần chạy không có tín hiệu kết thúc ghi `unknown`. `library_ready` chỉ ghi khi Thư viện là màn đầu của lần chạy; không thêm loại mốc mới.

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
