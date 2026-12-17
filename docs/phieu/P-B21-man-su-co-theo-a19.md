# P-B21 · Màn sự cố theo canvas A19

- **Làn** B · **Bước** 4 · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** [P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md), [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md) · **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B21`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao. Phiếu UI/UX: mở thêm bảng A19 trên canvas gốc.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | P-B16 · Giao diện sập không làm kẹt cửa sổ | 64–118 | 713 |
| 2 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | P-B17 · Mở Lilikan lần hai | 119–146 | 482 |
| 3 | `docs/phieu/P-B16-giao-dien-sap-khong-ket-cua-so.md` | Bất biến | 33–43 | 741 |
| 4 | `docs/phieu/P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md` | Bất biến | 24–34 | 483 |
| 5 | `app/src/app/App.svelte` | toàn tệp | 1–493 | 1.626 |

## Mục tiêu

Vẽ các màn tác giả thấy khi có sự cố, theo canvas A19 (09/12). P-B16 và P-B17 đã làm cơ chế và hộp thoại Windows dự phòng; phiếu này thay phần hiện bằng màn đúng thiết kế:

1. **2a · Màn mở lại:** trang vừa tải lại sau sập hiện nền giấy, dấu L và "Đang mở lại chỗ bạn đang viết…" trong lúc đọc điểm Viết tiếp. Không khung đen, không vòng xoay lớn. Nền cửa sổ (adapter) đặt màu `--bg` của chủ đề.
2. **2b · Dải sau tự tải lại:** khi `cfg_incident_get` báo trang được tải lại sau sập. Nằm trên vùng viết, không chặn gõ, không tự tắt; Đã hiểu để tắt, Xem chi tiết mở nhật ký.
3. **2c · Cửa sổ sự cố "Giao diện Lilikan gặp lỗi lặp lại":** WebView riêng do adapter mở ở lần sập thứ 3 (khung Lilikan, chỉ nút Đóng; Enter = Thoát Lilikan, Esc = Đóng). Không mở được WebView mới thì giữ hộp thoại Windows của P-B16. Cùng chữ, cùng nút mặc định.
4. **2d · Dải sau một lần đóng dự phòng:** khi kết cục lần chạy trước là `forced_close`. Mở đúng Chương thì nằm trên vùng viết; về Thư viện thì nằm đầu Thư viện.
5. **3a · "Lilikan đang mở nhưng không phản hồi":** cùng kiểu cửa sổ sự cố, thay hộp Windows của P-B17; nút mặc định Đợi thêm.

Ví dụ: sập lần 1 lúc 14:35, bản bền lúc 14:32 → 2a rồi vào lại Chương, dải 2b ghi "theo lần lưu gần nhất" (không ghi giờ).

## Đã chốt (11/12, TL)

- **Giờ "lần lưu gần nhất" trong 2b, 2c, 2d, 3a.** **Chốt: v0 viết "theo lần lưu gần nhất", không ghi giờ.** Theo quyết định mặc định 11/12 của [kế hoạch 10–14/12](../phat-trien/Lilikan-Ke-hoach-10-14-12.md): không thêm `saved_utc_ms` vào `EdDocOpenRes`, không đổi hợp đồng, không cần phiếu làn A nhỏ (P-A20 bỏ khỏi đợt này). Muốn ghi giờ thì mở phiếu riêng sau.
- **Khung tạm.** Chế độ khung tạm ([phien-code.md](../quy-trinh/phien-code.md) §1, 11/12): tài khoản không mở được canvas nhận được phiếu này. Dựng theo bản sao `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` và `bang/A19-Khung-cua-so-va-su-co.dc.html` (canvas `1796799738-66d6`), ghi phiên bản đã chép vào Bàn giao. Nghiệm thu bằng ca đo vị trí và kích thước (dải 2b, 2d không chồng vùng viết, cửa sổ 2c đủ nút), không đòi ảnh đặt cạnh canvas; phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md).

## Phạm vi sửa

`app/src/app/`, `app/src/lib/workspace/`, `app/src/lib/i18n/vi.json`, `app/tests/`; `src-tauri/src/` chỉ phần mở cửa sổ sự cố và màu nền cửa sổ.

## Hợp đồng

Dùng `cfg_incident_get` (P-B16). Không thêm lệnh, không thêm `saved_utc_ms` (đã chốt).

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: như P-B16, P-B17; hai chủ đề Sáng, Tối; tương phản cao của Windows.
- Ngoài miền: WebView2 hỏng hẳn (dùng hộp Windows của P-B16).

## Tiến độ

- [x] 2a, 2b, 2d trong trang
- [x] Cửa sổ sự cố 2c và 3a
- [x] Ca Playwright đo vị trí và kích thước dải 2b, 2d, cửa sổ 2c (Sáng, Tối); ảnh chụp đính vào PR (khung tạm)
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Ca: `cfg_incident_get` báo tải lại → dải 2b; báo `forced_close` → dải 2d; bình thường → không dải
- [x] Ca: dải không chặn gõ, không tự tắt, Đã hiểu tắt và focus về vùng viết
- [x] Ca: cửa sổ sự cố Enter chọn nút chính, Esc như Đóng; trình đọc màn hình đọc tiêu đề và nội dung
- [ ] **Người kiểm:** trên Windows tắt nhóm "WebView2 Manager" ba lần liền: hai lần thấy 2a rồi 2b, lần ba thấy cửa sổ 2c (chờ người kiểm)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh
  - Không tick lúc đóng phiếu; PR đã gộp vào `main` sau khi CI chạy, không đối chiếu lại từng lượt (rà 16/12).

## Không làm

Khung cửa sổ riêng ([P-B23](P-B23-khung-cua-so-rieng.md)); hộp đóng khi lưu lỗi 2e (đã có ở P-B10, chỉ đối chiếu chữ với A19).

## Bàn giao

- **Đã đọc 6/6 mục bước + 5/5 mục phiếu.** Đọc thêm 17 §5.2 khoản 5–7 để đối chiếu khi Viết tiếp trả `null` và khi cổng kết phiên hủy điều hướng. Đã đọc báo cáo duyệt và quyết định của chủ dự án trên #166.
- **Đã xong** · 2a dùng cặp token chữ/nền thanh điều hướng. 2d nằm tại đích mở đầu, kết thúc khi rời đích thành công hoặc bấm Đã hiểu. 2b ở Thư viện dùng câu chủ dự án đã chốt. 2c và 3a dùng lại nút chính chung. [PR #166](https://github.com/nguyenvanhoang0/Lilikan/pull/166) có ảnh Sáng/Tối 520 px. A19 `1796799738-66d6`.
- **Kiểm** · `pnpm exec playwright test incident.spec.js` trên mã trước sửa tái hiện C1 ở Tối (1,01:1), C2 và câu 2b ở Sáng/Tối. Sau sửa 14/14 ca đạt. Rust, SQLite, hợp đồng, `tools/check_*.py`, kiểm Svelte, lint, định dạng, build và Node đạt. CI xem trên PR.
- **Còn mở** · Người kiểm Windows cho WebView2 và Narrator. Nợ hình #166 · năm màn A19 và màu/khoảng cách WebView2, ghi sổ khi gộp.
- **Tiêu hao** · 1 phiên sửa. Codex không có số đo hạn mức 5 giờ và đỉnh ngữ cảnh.
- **Tự kiểm** · Đã đọc quyết định. C1 đo khi giữ IPC. C2 giữ dải trong lúc chờ, sau lỗi lưu, rồi kiểm đã rời và quay lại. Đổi tại điểm nhận tuyến, đã làm các hành vi được chốt.

| Khối A19 | Cha | Kích thước hoặc token đã đối chiếu |
|---|---|---|
| 2a dấu L và chữ | Nền dưới khung | 56 px, gap 16, nền chủ đề |
| 2b/2d biểu tượng, lời báo, nút | Dải trong luồng trang | 22 px, gap 12/8, giấy hoặc nền cảnh báo |
| 2c/3a dải khung, biểu tượng và chữ, hàng nút | Cửa sổ riêng | Rộng 520 px, dải 32 px, dấu 30 px |

**Chỗ lệch bản sao** · Dải 2b/2d bỏ lề âm, dùng token bo, chữ, đệm hiện có. Cửa sổ cao 240 px để xuống hàng. Giờ ghi theo chốt 11/12. Đã đối chiếu 2e, tiêu đề P-B10 hiện là “Đóng khi chưa lưu?”.

**Câu hỏi cho chủ dự án** · Không có câu hỏi mở.
