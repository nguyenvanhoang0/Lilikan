# P-B23 · Khung cửa sổ riêng theo canvas A19

- **Làn** B · **Bước** 4 · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** dang_lam · **Nhận** Claude (@nguyenvanhoang0)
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

- [ ] Tắt khung Windows, vẽ dải và ba nút
- [ ] Vùng kéo, nhấp đúp, menu cửa sổ, bố cục ghép
- [ ] Chữ "Đang lưu trước khi đóng…", Tập trung
- [ ] Ảnh chụp đặt cạnh A19 (thường, phóng to, không focus; Sáng, Tối)
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Ca: ba nút có tên đúng trạng thái; không nằm trong vòng Tab của trang
- [ ] Ca: Đóng qua cổng kết phiên; các ca kết phiên P-B10 và P-B16 vẫn đạt
- [ ] **Người kiểm:** trên Windows 11 thử kéo, nhấp đúp, Win+mũi tên, trỏ giữ nút Phóng to (bố cục ghép), tương phản cao
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Màn sự cố ([P-B21](P-B21-man-su-co-theo-a19.md)); đổi chỗ thanh điều hướng (đã có thiết lập).

## Bàn giao

(Người làm điền khi xong)
