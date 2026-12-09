# P-B22 · Màn sự cố, dải thông báo và màn Chưa mở kho

- **Làn** B · **Bước** 4 · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md), [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md), [P-B21](P-B21-khung-cua-so-rieng.md); chốt dòng **Cần chốt trước `san_sang`** dưới · **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B22`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao. Phiếu UI/UX: mở thêm bảng A19 §2–§4 trên canvas gốc.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/README.md` | 09/12 (2) · Khung cửa sổ riêng và các trạng thái sự cố (A19, A0) | 20–30 | 429 |
| 2 | `docs/phieu/P-B16-giao-dien-sap-khong-ket-cua-so.md` | Bất biến | 35–47 | 681 |
| 3 | `docs/phieu/P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md` | Bất biến | 28–36 | 425 |
| 4 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Bàn giao › khối B05-R3. | 68–68 | 77 |
| 5 | `app/src/app/App.svelte` | toàn tệp | 1–336 | 1.086 |

## Mục tiêu

Vẽ các màn tác giả thấy khi có sự cố, theo canvas A19:

1. **Chip "Đang lưu trước khi đóng…"** trên dải khung khi cổng kết phiên quá `[cua_so] hien_dang_luu_khi_dong` (đề xuất 600 ms). Hộp xác nhận đóng của P-B10 đổi chữ theo hình 2e: tiêu đề "Chưa lưu được phần đang viết", nút "Đóng và bỏ phần chưa lưu" (kiểu nguy hiểm), "Tiếp tục viết" (mặc định, Esc).
2. **Màn mở lại** (hình 2a): nền giấy, dấu L, "Đang mở lại chỗ bạn đang viết…" trong lúc khởi động đọc điểm Viết tiếp.
3. **Dải sau tự tải lại** (hình 2b): khi địa chỉ có dấu tải lại của P-B16 bất biến 6. Nằm trên vùng viết, không chặn gõ, không tự tắt, tắt bằng "Đã hiểu"; "Xem chi tiết" mở Trợ giúp › Chẩn đoán.
4. **Trang cửa sổ sự cố** (hình 2c, 3a): một tuyến riêng của app mà adapter nạp vào cửa sổ sự cố, hai loại "lỗi lặp lại" và "không phản hồi"; khung chỉ có nút Đóng (P-B21). Nút mặc định: "Thoát Lilikan" cho lỗi lặp lại, "Đợi thêm" cho không phản hồi. Enter chọn nút mặc định, Esc như Đóng.
5. **Màn Chưa mở kho** (hình 4a–4c) thay giao diện hiện có ở `App.svelte`: chưa chọn kho, kho bị chương trình khác giữ, không thấy thư mục kho. Chữ mới cho `loi.vault.locked`: "Kho đang bị một chương trình khác giữ."
6. **Dải lần mở sau đóng dự phòng** (hình 2d), nếu chốt dòng Cần chốt thứ hai.

Ví dụ: điểm Viết tiếp ghi lúc 14:32, WebView2 lỗi lúc 14:35 → trang tải lại vào Chương 12 với dải "Lilikan vừa mở lại giao diện… theo lần lưu lúc 14:32…"; bấm Đã hiểu → dải mất, con trỏ ở đúng chỗ, gõ tiếp được ngay cả khi chưa bấm.

## Bất biến

1. **Một giọng cho mọi thông báo sự cố:** nói việc gì xảy ra, phần nào an toàn (giờ lưu bền gần nhất), phần nào mất, một việc nên làm. Không biết giờ lưu thì bỏ cụm giờ, không đoán. Ví dụ: không đọc được giờ của điểm → "Bạn đang ở đúng chỗ, theo lần lưu gần nhất."
2. **Dải không chặn viết.** Dải 2b, 2d không lấy focus khỏi vùng viết và không khóa vùng viết; chỉ hiện một lần cho mỗi lần tải lại hoặc mỗi lần đóng dự phòng.
3. **Chữ qua `t()`**, kể cả trang cửa sổ sự cố. Hộp dự phòng phía Rust (P-B16 bất biến 7) dùng cùng chữ; nguồn chữ phía Rust ghi trong Bàn giao.
4. **Màn Chưa mở kho giữ hành vi B05-R3:** Thử lại giữ `op_id`; Hủy hộp chọn về màn này; không đổi lệnh.

## Bảng ca

| Ca | Trạng thái vào | Thao tác | Kết quả |
|---|---|---|---|
| B22-1 | Đóng, cổng kết phiên xong sau 200 ms | — | Không hiện chip |
| B22-2 | Đóng, cổng kết phiên chờ 2 s | — | Chip hiện từ 600 ms tới khi cửa sổ hủy |
| B22-3 | Đóng, lưu lỗi | — | Hộp 2e; Esc → Tiếp tục viết, vùng viết mở |
| B22-4 | Địa chỉ có dấu tải lại, có điểm Viết tiếp | khởi động | Studio đúng chỗ + dải 2b có giờ lưu |
| B22-5 | Như B22-4 | gõ chữ trước khi bấm Đã hiểu | Chữ vào vùng viết, dải vẫn còn |
| B22-6 | Địa chỉ có dấu tải lại, `point = null` | khởi động | Thư viện + dải 2b ở đầu Thư viện, không có cụm giờ |
| B22-7 | Trang sự cố loại lỗi lặp lại | Enter | Gửi "Thoát Lilikan" cho adapter |
| B22-8 | Trang sự cố loại không phản hồi | Esc | Như Đóng = Đợi thêm |
| B22-9 | Khởi động, hủy hộp chọn kho | — | Màn 4a |
| B22-10 | `vault_open` trả `vault.locked` | Thử lại | Gọi lại cùng `op_id`; vẫn khóa → giữ màn 4b |
| B22-11 | `vault_status` báo `vault.not_found` | Để sau, vẫn viết | Vào bản làm việc như hiện nay |

## Phạm vi sửa

`app/src/app/`, `app/src/lib/features/`, `app/src/lib/ui/`, `app/src/lib/i18n/vi.json`, `app/tests/`; `docs/phat-trien/hop-dong/loi.toml` chỉ cột `mo_ta` của `vault.locked` nếu cần khớp chữ (qua PR TL nếu chạm hợp đồng).

## Hợp đồng

Không thêm lệnh, trừ khi chốt dòng Cần chốt thứ hai.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; năm chủ đề; khổ cửa sổ từ hẹp nhất app cho phép tới toàn màn hình.
- Ngoài miền: tiến trình chính treo hẳn; lần mở thứ hai kèm đường dẫn (A19 §3).
- **Cần chốt trước `san_sang`:** bốn tham số `[cua_so]` của A19 §5 vào `tham_so_mac_dinh.toml` (cùng lúc với P-B16, P-B17).
- **Cần chốt trước `san_sang`:** dải 2d cần đọc kết cục lần chạy trước (`diag_runs.outcome = forced_close`) lúc khởi động; hiện chưa có đường đọc. Đề xuất: thêm một lệnh đọc ở N6 (tên theo `lenh_nen_v0.toml`, qua PR TL), hoặc bỏ 2d ở v0.

## Tiến độ

- [ ] Chip đang lưu và chữ hộp xác nhận đóng
- [ ] Màn mở lại, dải 2b
- [ ] Trang cửa sổ sự cố hai loại
- [ ] Màn Chưa mở kho ba trạng thái, chữ `vault.locked`
- [ ] Dải 2d (nếu chốt)
- [ ] Ảnh chụp đặt cạnh A19 §2–§4
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Ca B22-1 đến B22-11 có bộ thử
- [ ] Ảnh chụp khớp canvas A19 ở chủ đề Sáng và Tối
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Cơ chế phát hiện lỗi, tải lại, đóng dự phòng, single-instance ([P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md), [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md)); dải khung ([P-B21](P-B21-khung-cua-so-rieng.md)).

## Bàn giao

(Người làm điền khi xong)
