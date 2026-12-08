# P-B19 · Đồng hồ và giữ lệnh điều khiển được cho bộ thử giao diện

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** — ; chốt dòng **Cần chốt trước `san_sang`** dưới · **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 4.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B19`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–35 | 1.308 |
| 2 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Sửa sau duyệt vòng 1 (07/12) | 83–112 | 727 |
| 3 | `app/src/lib/bridge/sample-commands.ts` | toàn tệp | 1–531 | 1.874 |
| 4 | `docs/quy-trinh/quy-uoc-ma.md` | 5. TypeScript và Svelte | 82–91 | 191 |

## Mục tiêu

Bộ thử Node và Playwright về nhịp lưu, gửi lại, phản hồi muộn và đóng cửa sổ dùng chung một mô-đun hỗ trợ: đồng hồ điều khiển được, giữ hoặc làm hỏng một lệnh theo tên và lần gọi, ghi thứ tự lệnh. Hiện các móc nằm trong `bridge/sample-commands.ts` (`globalThis.lilikanSample`, P-B10) và mỗi bộ thử tự dùng theo cách riêng.

## Bất biến

(TL điền trước `san_sang`.) Bản nháp:

1. Bộ thử điều khiển giờ của nhịp lưu, hạn chờ, gửi lại; không chờ thời gian thật. Ví dụ: nhịp lưu theo tham số, bộ thử tiến đồng hồ đúng một nhịp thì có đúng một yêu cầu lưu.
2. Lệnh bị giữ chỉ được thả khi bộ thử ra lệnh; thứ tự lệnh ghi lại đọc được sau ca.
3. Bản phát hành không có móc nào (đã đúng ở P-B10; giữ nguyên).

## Bảng ca

(TL điền trước `san_sang`.)

## Phạm vi sửa

`app/tests/support/` (mới), `app/src/lib/bridge/sample-commands.ts` (chỉ phần móc dev).

## Hợp đồng

Không đổi.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-06.
- Ngoài miền: tải lại WebView (MHT-06).
- **Cần chốt trước `san_sang`:** dùng đồng hồ giả của Playwright (`page.clock`) và `node:test` (`mock.timers`), hay một lớp đồng hồ riêng được tiêm vào `Autosave` và `WritingSession`.

## Tiến độ

- [ ] Kế hoạch (phiếu Cơ chế, phien-code.md §2)
- [ ] Mô-đun hỗ trợ dùng chung
- [ ] Chuyển một bộ thử mẫu (B10-4) sang mô-đun mới để chứng minh
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] B10-4 chạy với đồng hồ điều khiển được, không có `waitForTimeout`
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không chuyển toàn bộ bộ thử cũ; không đổi hành vi của `Autosave`, `WritingSession`.

## Bàn giao

(Người làm điền khi xong)
