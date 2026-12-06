# P-B08 · Bộ thử Playwright không làm nhau đỏ khi chạy song song

- **Làn** B · **Bước** 2 · **Cỡ** S · **Trạng thái** dang_lam · **Nhận** Claude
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

- [ ] Ca tạo tệp catalog chạy trên máy chủ Vite riêng (dự án Playwright riêng, hoặc chạy nối tiếp sau các ca khác), hoặc thay bằng ca không ghi tệp vào `src/`
- [ ] Ca đổi chủ đề của P-B02 tìm lại phần tử sau mỗi lần trang dựng lại

## Nghiệm thu

- [ ] `pnpm test --workers=2` đạt 10 lần liền trên Linux
- [ ] Job Giao diện Windows của CI đạt 3 lần chạy lại liền
- [ ] Không còn tệp tạm trong `app/src/` sau khi bộ thử chạy xong hoặc bị ngắt

## Không làm

Không sửa thành phần UI. Không sửa ca focus của P-B06 (phần của P-B06).

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
