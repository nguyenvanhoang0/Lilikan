# P-B23 · Khung cửa sổ riêng theo canvas A19

- **Làn** B · **Bước** 4 · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** Claude (@nguyenvanhoang0)
- **Cần có trước** [P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md) (khi bỏ khung Windows, nút Đóng chết theo WebView; đường đóng có hạn của P-B16 là lối thoát) · **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B23`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao. Phiếu UI/UX: mở thêm bảng A19 trên canvas gốc.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | Khung cửa sổ riêng | 9–63 | 861 |
| 2 | `docs/phieu/P-B16-giao-dien-sap-khong-ket-cua-so.md` | Bất biến | 33–43 | 741 |
| 3 | `src-tauri/src/main.rs` | toàn tệp | 1–117 | 312 |
| 4 | `app/src/app/Navbar.svelte` | toàn tệp | 1–176 | 491 |

## Mục tiêu

Bỏ khung và ba nút mặc định của Windows (decorations tắt); Lilikan tự vẽ dải khung 36 px theo canvas A19 mục 1: dấu L (ẩn khi thanh điều hướng ở trái), tiêu đề chỗ đang ở, vùng kéo, ba nút Ẩn, Phóng to / Thu gọn, Đóng. Giữ mọi thói quen của Windows.

1. **Kích thước, trạng thái nút** đúng A19 (vùng bấm 44 × 36 px; trỏ, nhấn, không có focus; Đóng đỏ đất chỉ khi trỏ hoặc nhấn).
2. **Thói quen Windows:** kéo, nhấp đúp vùng kéo, kéo lên mép trên để phóng to, Alt+Space, Alt+F4, Win+mũi tên; bố cục ghép Windows 11 qua `HTMAXBUTTON` khi trả lời `WM_NCHITTEST` (không làm được thì ghi lại, vẫn có Win+Z).
3. **Phóng to:** ba nút chạm mép trên, Đóng chạm góc trên phải; bỏ bo góc.
4. **Đóng** đi qua cổng kết phiên như Alt+F4; quá `[cua_so] hien_dang_luu_khi_dong` (600 ms) thì dải hiện "Đang lưu trước khi đóng…".
5. **Tập trung:** dải ẩn; đưa chuột lên mép trên 4 px hoặc nhấn Alt thì hiện; rời `[cua_so] an_dai_khung_tap_trung` (1.200 ms) thì ẩn.
6. **Chủ đề, tương phản cao, trình đọc màn hình** theo A19 (nhóm "Điều khiển cửa sổ", tên nút theo trạng thái; tiêu đề cửa sổ đổi theo trang).

Ví dụ: cửa sổ phóng to, đẩy chuột vào góc trên phải và bấm → trúng Đóng, chữ "Đang lưu trước khi đóng…" hiện nếu lưu quá 600 ms, rồi cửa sổ đóng.

## Phạm vi sửa

`src-tauri/` (cấu hình cửa sổ, vùng kéo, `WM_NCHITTEST`), `app/src/app/`, `app/src/lib/i18n/vi.json`, `app/tests/`

## Hợp đồng

Không đổi.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: Windows 10, 11; tỉ lệ màn hình 100–200 %; hai màn hình; thanh điều hướng ở trái, phải, trên, dưới.
- Ngoài miền: chế độ máy tính bảng của Windows 10.

## Tiến độ

- [x] Tắt khung Windows, vẽ dải và ba nút
- [ ] Vùng kéo, nhấp đúp, menu cửa sổ, bố cục ghép (xong vùng kéo, nhấp đúp; menu cửa sổ khi nhấp dấu L, chuột phải và `HTMAXBUTTON` chưa làm, xem Bàn giao)
- [ ] Chữ "Đang lưu trước khi đóng…", Tập trung (xong chữ; Tập trung chưa làm, xem Bàn giao)
- [x] Ảnh chụp đặt cạnh A19 (thường, phóng to, không focus; Sáng, Tối)
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Ca: ba nút có tên đúng trạng thái; không nằm trong vòng Tab của trang
- [x] Ca: Đóng qua cổng kết phiên; các ca kết phiên P-B10 và P-B16 vẫn đạt
- [ ] **Người kiểm:** trên Windows 11 thử kéo, nhấp đúp, Win+mũi tên, trỏ giữ nút Phóng to (bố cục ghép), tương phản cao (chờ người kiểm)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (cục bộ đạt, chờ CI)
  - Không tick lúc đóng phiếu; PR đã gộp vào `main` sau khi CI chạy, không đối chiếu lại từng lượt (rà 16/12).

## Không làm

Màn sự cố ([P-B21](P-B21-man-su-co-theo-a19.md)); đổi chỗ thanh điều hướng (đã có thiết lập).

## Bàn giao

- **Đã đọc** 12/12 mục bước + 4/4 mục phiếu; bảng A19 trên canvas gốc (bản sao `docs/thiet-ke/bang/A19…dc.html` trùng sha256 với canvas hiện hành). Ngoài mục lục: `writing-session.ts` (cổng đóng), `bridge/runtime.ts`, `sample-commands.ts` (móc giữ lệnh) để nối nút Đóng.
- **Đã xong:** `decorations: false`, `shadow: true`; dải 36 px (`TitleBar.svelte`) là hàng đầu lưới vỏ, tiêu đề thẳng mép vùng trang + 16 px, dấu L chỉ ở màn chưa có thanh điều hướng; ba nút 44 × 36 px, `tabindex=-1`, nhóm "Điều khiển cửa sổ", tên theo trạng thái; trỏ, nhấn, không focus, tương phản cao theo A19. Đóng gọi `close()` nên adapter nhận CloseRequested như Alt+F4 (hạn P-B16); quá `hien_dang_luu_khi_dong` hiện "Đang lưu trước khi đóng…" (`window-close.ts`). Bỏ lề 8 px của `body` để Đóng chạm góc. Chạm `app/src/lib/bridge/runtime.ts` (ngoài Phạm vi sửa, cùng làn B): mọi gọi `@tauri-apps` nằm ở bridge.
- **Kiểm:** B23-1..3 đỏ trên mã cũ; B23-2 đỏ khi ngưỡng lệch 1 ms. Playwright 142/142, `node --test` 85/85, cargo fmt/clippy/test, kiem_tra, kiem_hop_dong, mọi `check_*.py`, check/lint/format:check đạt. Ảnh đặt cạnh canvas và danh sách chỗ lệch: https://claude.ai/artifact/LfVgQuCMNvfGeesDqM8rRK (riêng tư, chủ dự án chia sẻ).
- **Sửa vòng 2** (quyết định TL #128, chế độ khung tạm): đã đọc 6/6 mục bước `sua-gop-y` + 4/4 mục phiếu. Chặn: ở màn chưa vào vỏ `.bar` không giãn nên ba nút nằm sau tiêu đề. Bất biến của bố cục dải, trên mọi màn (chưa mở kho, đang mở kho, trang trạng thái kho, Thư viện trong vỏ), ở 1280 px và 800 px (thanh Gọn), thường và phóng to: dải phủ hết bề rộng ở mép trên, cao 36 px; ba nút liền nhau 44 × 36 px chạm mép trên, Đóng chạm mép phải. Bộ thử B23-4 (8 ca) đo đúng các điều đó; trước khi sửa 6 ca chưa vào vỏ đỏ (Đóng ở x 189,5–233,5 khi rộng 1280, khớp báo cáo), 2 ca trong vỏ xanh; sau khi sửa `.frame:not(.aligned) .bar { flex: 1 }` cả 11 ca `window-frame.spec.js` xanh. Lệnh: `npx playwright test window-frame` (máy phiên chạy Chromium có sẵn qua cấu hình tạm ngoài repo vì bản Playwright của gói khác bản trình duyệt cài sẵn). Bộ đầy đủ sau rebase lên `main`: Playwright 150/150, cargo fmt/clippy/test, kiem_tra, kiem_hop_dong, mọi `check_*.py`, check/lint/format:check, `node --test` đạt. Năm câu hỏi dưới đã có trả lời của chủ dự án trên PR; không đổi mã theo đó.
- **Còn mở:** Người kiểm trên Windows 11 (không chặn gộp). Phần hình ghi sổ nợ hình theo chế độ khung tạm. `check_phieu_doc.py` cảnh báo cột dòng của P-B21 (dẫn `App.svelte` toàn tệp) đã cũ; không sửa phiếu khác.
- **Tiêu hao:** % hạn mức 5 giờ không đọc được từ phiên; 1 phiên; ngữ cảnh cao nhất khoảng 130k.
- **Câu hỏi cho chủ dự án:**
  1. Tiêu đề "Truyện · Quyển · Chương": vỏ không có tên (Studio chỉ có `doc_id`), đọc thêm là đổi hợp đồng. Đã chọn hẹp: "Thư viện" ở nhóm Thư viện, "Lilikan" ở trang khác. Cần phiếu nối tên?
  2. Chế độ Tập trung chưa có trong app; không dựng dải trượt khi chưa có đường gọi. Để phiếu Tập trung làm?
  3. Menu cửa sổ (nhấp dấu L, chuột phải vùng kéo) và `HTMAXBUTTON` cần Win32 `unsafe` (workspace cấm), và WebView2 phủ vùng khách nên `WM_NCHITTEST` không tới; còn Win+Z, Alt+Space (tao giữ `WS_SYSMENU`). Chấp nhận, hay mở ngoại lệ như `src-tauri/src/webview2`?
  4. "Nhấn Alt hiện gợi ý phím" chưa có hình trên canvas: chưa làm.
  5. Đỏ đất #B13A2B/#962F22 đặt trong thành phần vì chưa có token; nét thường dùng token 80 % thay 82 %.
