# P-B19 · Đồng hồ và giữ lệnh điều khiển được cho bộ thử giao diện

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** xong · **Nhận** codex (nguyenvanhoang0)
- **Cần có trước** —  · **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B19`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–35 | 1.308 |
| 2 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Sửa sau duyệt vòng 1 (07/12) | 83–112 | 727 |
| 3 | `app/src/lib/bridge/sample-commands.ts` | toàn tệp | 1–553 | 1.941 |
| 4 | `docs/quy-trinh/quy-uoc-ma.md` | 5. TypeScript và Svelte | 82–91 | 191 |

## Mục tiêu

Bộ thử Node và Playwright về nhịp lưu, gửi lại, phản hồi muộn và đóng cửa sổ dùng chung một mô-đun hỗ trợ: đồng hồ điều khiển được, giữ hoặc làm hỏng một lệnh theo tên và lần gọi, ghi thứ tự lệnh. Hiện các móc nằm trong `bridge/sample-commands.ts` (`globalThis.lilikanSample`, P-B10) và mỗi bộ thử tự dùng theo cách riêng.

## Bất biến

Chốt 09/12 (TL).

1. Bộ thử điều khiển giờ của nhịp lưu, hạn chờ, gửi lại; không chờ thời gian thật. Ví dụ: nhịp lưu theo tham số, bộ thử tiến đồng hồ đúng một nhịp thì có đúng một yêu cầu lưu.
2. Lệnh bị giữ chỉ được thả khi bộ thử ra lệnh; thứ tự lệnh ghi lại đọc được sau ca.
3. Bản phát hành không có móc nào (đã đúng ở P-B10; giữ nguyên).

## Bảng ca

| # | Thao tác trong bộ thử | Kết quả bắt buộc |
|---|---|---|
| 1 | Tiến đồng hồ đúng một `[luu]` nhịp lưu sau một lần gõ | Đúng 1 yêu cầu `ed_doc_save` |
| 2 | Tiến thiếu 1 ms so với nhịp lưu | 0 yêu cầu |
| 3 | Giữ `ed_doc_save` lần 1, tiến `cho_ket_qua_toi_da` | Lượt gửi lại cùng `op_id`, đúng 1 lần |
| 4 | Làm hỏng lần gọi thứ n của một lệnh với mã `db.busy` | Lớp trên nhận `AppError` mã đó; các lần khác bình thường |
| 5 | Thả lượt đầu đang giữ sau khi đã gửi lại | Kết quả thành công đầu tiên được nhận, dừng gửi lại (Hợp đồng §2) |
| 6 | Đọc nhật ký lệnh sau ca | Dãy (tên lệnh, `op_id`, lần gọi) đúng thứ tự gửi |
| 7 | Dựng bản phát hành | Không có móc dev (`globalThis.lilikanSample`), như P-B10 |
| 8 | B10-4 chạy qua mô-đun mới | Đạt, không còn `waitForTimeout` |

## Phạm vi sửa

`app/tests/support/` (mới), `app/src/lib/bridge/sample-commands.ts` (chỉ phần móc dev), `app/tests/writing-flow.spec.js` (chỉ ca B10-4, cho ca 8 của Bảng ca; thêm 09/12).

## Quyết định của TL (09/12, duyệt kế hoạch #110)

- **Sửa B10-4.** Được sửa riêng ca B10-4 trong `app/tests/writing-flow.spec.js` để chạy qua mô-đun mới (ca 8). Phạm vi sửa trước đó sót tệp này. Các ca khác trong tệp không chạm.
- **"Lần gọi" ở ca 4 và ca 6** đếm riêng theo từng tên lệnh, tính cả lượt gửi lại, bắt đầu từ 1; một bộ đếm dùng chung cho ca 4 (làm hỏng lần thứ n) và nhật ký ca 6. Ví dụ: gửi `ed_doc_save` (op a), rồi `ed_doc_open` (op b), rồi gửi lại `ed_doc_save` (op a) → nhật ký `(ed_doc_save, a, 1)`, `(ed_doc_open, b, 1)`, `(ed_doc_save, a, 2)`.
- **Ca 7** (không có móc dev trong bản phát hành) là ca hồi quy, xanh trên mã cũ ([phien-code.md](../quy-trinh/phien-code.md) §3).

## Hợp đồng

Không đổi.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-06.
- Ngoài miền: tải lại WebView (MHT-06).
- **Đã chốt 09/12:** dùng **đồng hồ giả có sẵn**: `page.clock` của Playwright và `mock.timers` của `node:test`; không thêm lớp đồng hồ vào `Autosave`, `WritingSession` (giữ "Không đổi hành vi"). Nếu mã đọc nguồn giờ mà `mock.timers` không phủ (ví dụ `performance.now`), ghi chỗ đó trong kế hoạch phiên đầu; không tự thêm lớp đồng hồ trong mã sản phẩm.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2)
- [x] Mô-đun hỗ trợ dùng chung
- [x] Chuyển một bộ thử mẫu (B10-4) sang mô-đun mới để chứng minh
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] B10-4 chạy với đồng hồ điều khiển được, không có `waitForTimeout`
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh
  - Không tick lúc đóng phiếu; PR đã gộp vào `main` sau khi CI chạy, không đối chiếu lại từng lượt (rà 16/12).

## Không làm

Không chuyển toàn bộ bộ thử cũ; không đổi hành vi của `Autosave`, `WritingSession`.

## Bàn giao

- **Đã đọc** 5/5 mục Tiếp tục phiên + 4/4 mục phiếu + 1/1 mục TypeScript. Đọc thêm Phạm vi sửa, quyết định #115 và bình luận #110 để chốt phạm vi và cách đếm. Đối chiếu `[luu]`, `db.busy`, mã tự lưu, B10-4, cấu hình thử và danh sách duyệt để xác định điểm ngắt và kiểm bàn giao.
- **Đã xong** Bộ thử Node và Playwright dùng chung điều khiển IPC mẫu. Bộ đếm theo tên lệnh tính cả lượt gửi lại, dùng cho chọn lượt làm lỗi, giữ/thả và nhật ký. B10-4 dùng `page.clock` và kiểm yêu cầu mở Doc đích chỉ gửi sau khi thả lượt lưu.
- **Kiểm** Ca 4 và 6 đỏ trên mã cũ: lỗi đến lượt 1, nhật ký thiếu số lượt. Ca 8 đỏ tại định danh lượt giữ. Ca 1–3, 5, 7 là hồi quy xanh trên mã cũ. Node 78/78, Playwright 135/135, lõi Rust 321/321. Clippy lõi, `cargo fmt --check`, `pnpm check`, lint, kiểm định dạng, dựng bản phát hành và kiểm tài liệu đều đạt.
- **Còn mở** Clippy và test toàn workspace tại máy chạy thiếu thư viện phát triển GLib/Tauri. Xem kết quả Linux và Windows trên PR #110.
- **Tiêu hao** 2 phiên làm phiếu. Công cụ phiên này không báo phần trăm hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án:** Không có.
