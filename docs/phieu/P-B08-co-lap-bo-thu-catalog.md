# P-B08 · Bộ thử Playwright không làm nhau đỏ khi chạy song song

- **Làn** B · **Bước** 2 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** Claude
- **Cần có trước** — · **Mở khóa** —

## Mục tiêu

Ca của P-B02 tạo tệp `*.catalog.svelte` tạm khiến Vite cập nhật nóng trang catalog đang được ca khác đo. Hậu quả: ca đổi chủ đề của P-B02 đọc `.catalog` bị null (lỗi chập chờn trên Windows từ 05/12), và ca vòng focus của P-B06 dùng ID phần tử DevTools đã bị thay (B06-1, [duyệt PR #43](https://github.com/nguyenvanhoang0/Lilikan/pull/43)). Sau phiếu này, toàn bộ bộ thử `app/tests` đạt ổn định với hai worker trên Linux và Windows.

## Đọc

- Duyệt vòng 1 [PR #43](https://github.com/nguyenvanhoang0/Lilikan/pull/43), mục B06-1 và Q1
- `app/playwright.config.*`, `app/tests/catalog.spec.js`
- [Xử lý duyệt đợt 3](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-3-2026-12-06.md) mục B06-Q1

## Phạm vi sửa

`app/tests/`, `app/playwright.config.*`

## Hợp đồng

Không đổi.

## Dữ liệu

—

## Miền hỗ trợ

- Trong miền: Chromium của CI (P-C06), một hoặc hai worker, Linux và Windows.
- Ngoài miền: chạy nhiều lượt Playwright song song trên cùng một thư mục `app/`.

## Tiến độ

- [x] Ca tạo tệp catalog chạy trên máy chủ Vite riêng (dự án Playwright riêng, hoặc chạy nối tiếp sau các ca khác), hoặc thay bằng ca không ghi tệp vào `src/`
- [x] Ca đổi chủ đề của P-B02 tìm lại phần tử sau mỗi lần trang dựng lại

## Nghiệm thu

- [x] `pnpm test --workers=2` đạt 10 lần liền trên Linux
- [ ] Job Giao diện Windows của CI đạt 3 lần chạy lại liền
- [x] Không còn tệp tạm trong `app/src/` sau khi bộ thử chạy xong hoặc bị ngắt

## Không làm

Không sửa thành phần UI. Không sửa ca focus của P-B06 (phần của P-B06).

## Bàn giao

Người làm: Claude. Commit `cbe5ff0` (mã), nhận phiếu ở commit đầu nhánh.

**Đã làm** (chỉ `app/tests/catalog.spec.js`; `playwright.config.js` không cần đổi):

- Ca "collects a newly added catalog file" chép `index.html`, `svelte.config.js`, `tsconfig.json` và `src/` ra thư mục tạm của hệ điều hành (`mkdtemp`, tên `lilikan-catalog-*`), nối `node_modules` bằng liên kết `junction`, rồi chạy máy chủ Vite riêng (`createServer` với `vite.config.ts`, cổng do hệ điều hành cấp). Tệp `Probe.catalog.svelte` ghi vào bản sao, nên máy chủ chung ở cổng 1420 không nhận cập nhật nóng và bộ thử không còn ghi vào `app/src/`. Hai ca của helper (hồi quy B02-1, dọn thư mục khi lỗi) cũng chạy trên bản sao.
- Ca "applies theme and layout style changes without reloading" đọc `.catalog` qua `page.locator(...).evaluate` và so bằng `expect.poll`, nên tìm lại phần tử sau mỗi lần trang dựng lại.
- Không dùng `projects` của Playwright: CI chạy `pnpm test --browser=chromium`, mà Playwright 1.65 báo lỗi `Cannot use --browser option when configuration file defines projects` (`.github/` ngoài phạm vi sửa).
- Không đặt bản sao trong `app/node_modules/.cache`: Vite luôn bỏ qua `**/node_modules/**` khi theo dõi tệp, kể cả với máy chủ riêng, nên ca không thấy tệp mới.

**Kiểm đã chạy** (Linux, Chromium 1243 của môi trường; cục bộ):

- Tái hiện trên mã cũ: `pnpm test --workers=2 --repeat-each=4`, 1/4 lượt hỏng đúng lỗi `getComputedStyle ... parameter 1 is not of type 'Element'` ở ca đổi chủ đề.
- Sau khi sửa: `pnpm test --workers=2` 10 lần liền, mỗi lần 46 đạt; `--workers=2 --repeat-each=4` 4 lần liền, mỗi lần 184 đạt.
- Ngắt bằng SIGINT giữa ca tạo tệp: `git status --untracked-files=all src` sạch. Bản sao còn lại trong thư mục tạm của hệ điều hành (xem Q2).
- `pnpm run check` (0 lỗi), `pnpm run lint`, `pnpm run format:check`: đạt.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`: đạt.
- `kiem_tra.py` 1864 đạt, `kiem_hop_dong.py` 211 đạt, `check_boundaries.py` 112 đạt, `check_generated_ts.py` đạt.
- Chưa kiểm: job Giao diện Windows của CI 3 lần chạy lại liền (Nghiệm thu 2), chờ CI của PR. Liên kết `junction` trên Windows chưa chạy thử cục bộ.

**Câu hỏi cho chủ dự án**

- Q1 · Cách cô lập. Phiếu gợi ý dự án Playwright riêng hoặc chạy nối tiếp; cả hai cần `projects`, mà `--browser=chromium` trong CI (P-C06) không cho dùng cùng `projects`. Đã chọn máy chủ Vite riêng trên bản sao ngoài `app/`, không đổi CI. Nếu muốn dùng `projects` thì cần phiếu làn C bỏ `--browser` và đặt `browserName` trong cấu hình.
- Q2 · Bản sao còn lại sau khi ngắt. Ctrl+C hoặc tiến trình bị giết giữa ca tạo tệp để lại `lilikan-catalog-*` trong thư mục tạm của hệ điều hành (ngoài `app/`, có liên kết `node_modules`). Nghiệm thu chỉ nói `app/src/`, nên không thêm cơ chế dọn ở lượt sau. Cần dọn thì chốt nơi và cách.
- Q3 · Hồi quy B02-1 nay chạy trên bản sao. Ca vẫn kiểm helper chỉ xóa thư mục nó tạo, nhưng không còn chạm `catalog-probe/` thật trong `app/src/lib/ui/`. Đã chọn giữ ca trên bản sao vì ghi vào `src/` là đúng điều phiếu này bỏ.

**Còn mở:** Nghiệm thu 2 (CI Windows 3 lần liền) chờ CI. Ca focus của P-B06 không sửa ở đây (Không làm).

**Phiếu kế:** không có phiếu nào chờ P-B08; P-B06 có thể bỏ ghi chú chạy lại job khi ca `.catalog` hỏng.

**Hạn mức đã dùng:** không đo được trong phiên.
