# P-C10 · Ghi bù kết cục của lần chạy bị ngắt và mốc Thư viện của HP-01

- **Làn** C · **Bước** S3 · **Cỡ** S · **Hạng** Đầu nhóm · **Dấu** Cơ chế (N0, N8) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-C05](P-C05-bo-ghi-chan-doan.md), [P-A10](P-A10-tach-kho-theo-may.md) · **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C10`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md` | 2.5. Hiệu năng, độ ổn định và khả năng hoàn thành tác vụ › dòng HP-01 | 120–120 | 50 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.5. Điểm đo và kết quả theo luồng › dòng HP-01, HP-10 · Phiên chạy app | 395–395 | 102 |
| 3 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 9. Ma trận nghiệm thu hợp nhất › dòng KT-25 · Mốc sẵn sàng và phiên app | 666–666 | 68 |
| 4 | `docs/phieu/P-C05-bo-ghi-chan-doan.md` | Bàn giao | 51–69 | 640 |
| 5 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 269–285 | 269–285 | 69 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | toàn tệp | 1–334 | 1.005 |
| 7 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/storage.rs` | toàn tệp | 1–367 | 1.068 |
| 8 | `app/src/lib/workspace/diagnostics.ts` | toàn tệp | 1–107 | 525 |

## Mục tiêu

Số đo HP-01 và HP-10 đọc được sau các lần app bị ngắt. Phát hiện khi đọc `diagnostics.sqlite3` sau người kiểm P-B10 trên Windows ngày 08/12:

1. Hai lần chạy bị tắt (`CB5E4BDF` 15:02, `C89A04AA` 15:05) có `diag_runs.outcome` trống mãi; lần mở sau không ghi bù. `danh_muc_ma.toml` đã có `run_outcome = ["clean", "crash", "forced_close", "unknown"]`.
2. Mốc `library_ready` được ghi cả khi tác giả vào Viết tiếp rồi mới tự bấm sang Thư viện (64 giây ngày 07/12, 188 giây ngày 08/12), làm lệch số đo "Thư viện thao tác được" lúc khởi động.

## Bất biến

Chốt 09/12 (TL).

1. **Ghi bù kết cục.** Khi bộ ghi chẩn đoán khởi động, mọi dòng `diag_runs` của **lần chạy trước** còn `outcome` trống được ghi `unknown`; lần chạy hiện tại không bị chạm. Ví dụ: `CB5E4BDF` (End task 15:02) trống → lần mở 15:05 ghi `unknown`.
2. **Một lần, không đổi.** Ghi bù chạy lại không đổi gì; dòng đã có `outcome` (kể cả `clean`) không bao giờ bị ghi đè. Ví dụ: lần đóng êm ghi `clean` trước khi thoát; lần mở sau vẫn `clean`. Lượt đóng của chính một lần chạy là nguồn chốt kết cục của nó và ghi theo `run_id`, kể cả khi dòng đã bị ghi bù `unknown` (làm rõ 09/12 sau duyệt vòng 1 #113).
3. **Mốc Thư viện lúc khởi động.** `library_ready` chỉ ghi khi **màn đầu tiên** hiển thị sau khởi động là Thư viện; lần chạy mở thẳng vào Viết tiếp thì không có mốc này, kể cả khi sau đó tác giả tự sang Thư viện. Ví dụ: lần chạy 07/12 vào Viết tiếp, 64 giây sau sang Thư viện → không ghi `library_ready`.

## Bảng ca

| Lần chạy trước kết thúc | Lần khởi động sau | `outcome` của lần trước |
|---|---|---|
| Đóng êm | Mở kho | `clean` (không đổi) |
| End task giữa lúc gõ | Mở kho | `unknown` |
| Bị ngắt trước khi mở kho xong | Mở kho | `unknown` |
| Hai lần liền bị ngắt | Mở kho lần ba | Cả hai `unknown` |
| Bị ngắt | Mở kho, rồi ngắt ngay trong lúc ghi bù | Lần mở kế tiếp vẫn ghi được `unknown`; không dòng nào bị ghi hai lần |
| Còn chạy khi tiến trình thứ hai khởi động (ngoài miền, xem dưới), rồi đóng êm | Tiến trình thứ hai ghi bù | Tạm `unknown`, thành `clean` khi lần chạy đó đóng |

| Màn đầu sau khởi động | Sau đó | `library_ready` |
|---|---|---|
| Thư viện (không có điểm Viết tiếp) | — | Có, tại lúc Thư viện thao tác được |
| Viết tiếp | Tác giả bấm sang Thư viện | Không |
| Hộp chọn kho, chọn xong vào Thư viện | — | Có |
| Thư viện, lần tải Kệ đầu báo lỗi | Tác giả bấm Thử lại, Kệ hiện | Không |
| Hủy hộp chọn kho, màn Chưa mở kho | Tác giả bấm Mở kho, vào Thư viện | Không (màn đầu là Chưa mở kho; chốt 09/12 sau duyệt vòng 1 #113) |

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
- Ngoài miền: phân biệt `crash` với `forced_close` (cần tín hiệu từ hệ điều hành, để phiếu sau); hai tiến trình chính cùng mở một kho (MHT-05); đồng hồ trước 1970 (MHT-04); `diagnostics.sqlite3` bị sửa tay hoặc do bản khác Lilikan tạo (MHT-02); mốc `warm`, `after_sleep` (B05-Q3); hai tiến trình Lilikan chạy chồng lấn (lần mở thứ hai khi lần đầu còn chạy, cho tới khi [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md) gộp): dòng của lần chạy còn sống có thể tạm hiện `unknown`, tự đúng lại khi lần đó đóng; không cần giữ `NULL` (làm rõ 09/12 sau duyệt vòng 1 #113).
- **Đã chốt 09/12:** v0 **không phân biệt** `crash` và `forced_close` (chưa có tín hiệu từ hệ điều hành); lần chạy không có tín hiệu kết thúc ghi `unknown`. `library_ready` chỉ ghi khi Thư viện là màn đầu của lần chạy; không thêm loại mốc mới.

## Tiến độ

- [x] Viết ca đỏ: lần chạy không chốt kết cục, khởi động lần sau
- [x] Ghi bù kết cục theo quyết định đã chốt
- [x] Sửa mốc `library_ready` theo quyết định đã chốt
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Ca: sau một lần chạy không có tín hiệu kết thúc, lần khởi động sau ghi kết cục của lần đó; lần chạy đóng êm vẫn là `clean`
- [x] Ca: lần chạy vào Viết tiếp rồi mới sang Thư viện ghi mốc đúng quyết định đã chốt
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không thêm `warm`, `after_sleep` (B05-Q3, để sau).

## Bàn giao

- **Đã đọc** 6/6 mục bước + 8/8 mục phiếu. Đọc thêm Bảng ca, Miền hỗ trợ, Bàn giao P-C10, báo cáo duyệt vòng 2 và quyết định TL trên #113. Đối chiếu đường IPC, kiểu sinh và bộ thử SQLite để dựng đúng ca.
- **Đã xong** `a866f80` thêm ca Chromium `cancelled → opened`, xác nhận Kệ dùng được và 0 mốc `library_ready`. Ca kề mở kho ngay có 1 mốc. Ca SQLite theo cùng `run_id` của A từ NULL qua `unknown` đến `clean` khi A đóng. Bản sửa chỉ đổi bộ thử.
- **Kiểm** Trước sửa, `pnpm exec playwright test tests/vault.spec.js --list --grep P-C10` liệt kê 0 ca. Với bộ thử mới, tạm bỏ nhận diện màn Chưa mở kho làm ca Playwright nhận 1 mốc thay vì 0. Tạm giới hạn UPDATE khi đóng vào NULL làm ca Rust giữ `unknown` thay vì `clean`. Hoàn nguyên hai thay đổi thử, 6 ca Playwright chọn lọc và 7 ca Rust ghi bù đạt. Fmt, Clippy lõi, 338 ca Rust lõi, kiểm SQLite/hợp đồng, mọi `tools/check_*.py`, check/lint/format và 82 ca Node đều đạt. Kiểm Rust toàn workspace qua CI do máy cục bộ thiếu GLib.
- **Còn mở** P-B17 ngăn tiến trình thứ hai khởi động bộ ghi. Ca adapter giữ hộp chọn chuyển sang phiếu dọn dẹp TL.
- **Tiêu hao** 3 phiên thực hiện và 1 lượt dừng ở Bước 0. Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh chưa có số đo.

### Câu hỏi cho chủ dự án

Hai câu về hủy hộp chọn và tiến trình chồng lấn đã được chốt. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/113#issuecomment-7540966790)
