# P-B90 · Chủ đề Sáng là lựa chọn riêng

- **Tạo lúc** 2026-12-23 09:40 (UTC+07:00)
- **Ảnh hưởng đến** `ui.theme` trong `danh_muc_ma.toml`, `tokens.css`, trang danh mục thành phần, màn [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md).
- **Bản sửa của** Không có. L3 §8 có Sáng là một chủ đề riêng, mã chỉ có `sys`. Chủ dự án đồng ý mở phiếu 23/12 09:08.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ; **Mở khóa** [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md)

## Mục lục đọc

**6 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B90`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/ui/token/tokens.css` | dòng 79–110 | 79–110 | 112 |
| 2 | `app/src/lib/ui/token/tokens.css` | dòng 225–254 | 225–254 | 110 |
| 3 | `app/src/lib/ui/token/appearance.ts` | dòng 1–24 | 1–24 | 129 |
| 4 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 256–256 | 256–256 | 24 |
| 5 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 8 · Chủ đề | 95–108 | 232 |
| 6 | `app/tests/rail-theme.spec.js` | dòng 1–75 | 1–75 | 288 |

## Mục tiêu

Windows đang ở chế độ Tối. Tác giả chọn chủ đề Sáng: ứng dụng dùng bảng màu sáng và giữ nguyên khi Windows đổi Sáng, Tối. Chọn lại «Theo hệ thống» thì ứng dụng về màu tối theo Windows.

## Phạm vi sửa

`app/src/lib/ui/token/` (`tokens.css`, `appearance.ts`), `app/src/lib/ui/catalog/`, hai khóa chữ ở `app/src/lib/i18n/vi.json`, bộ thử liên quan trong `app/tests/`; dòng `ui.theme` của `danh_muc_ma.toml` và ca thiết lập ở `n6_framework/configuration/tests.rs` (ngoài làn B, phiếu cho phép, ghi lý do trong PR).

## Hợp đồng

- Mã mới **`sang`**, nhãn «Sáng». Thứ tự ở `ui.theme.chon` và `THEMES`: `sys`, `sang`, `nga`, `dong_co`, `giay_am`, `dark`. Mặc định vẫn `sys`.
- `sang` dùng **đúng bảng màu của `sys` khi Windows sáng**, khai chung một khối CSS, không chép màu lần hai. Khối `prefers-color-scheme: dark` chỉ áp cho `sys`.
- Kho đang lưu `ui.theme = "sys"` không đổi gì. Không migration.
- Ảnh chụp cho các phiếu màn từ nay có thể dùng `sang` thay cho `sys` khi máy sáng.

## Miền hỗ trợ

Windows sáng, tối, đổi khi ứng dụng đang mở; ba kiểu trình bày; chế độ tương phản của Windows giữ như các chủ đề khác. Bản app cũ mở kho đã chọn `sang` là ngoài miền (chưa phát hành).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Mã, màu, chữ
- [ ] Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu, giả lập `colorScheme` tối rồi sáng rồi tối khi trang đang mở.
- [ ] Mọi biến màu của `sang` bằng của `sys` khi máy sáng.
- [ ] Ghi `ui.theme = "sang"` rồi đọc lại được; giá trị lạ vẫn bị từ chối.
- [ ] Các ca tương phản đang chạy cho năm chủ đề chạy thêm `sang`.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** đổi Sáng, Tối của Windows khi ứng dụng đang mở.

## Không làm

Màn chọn chủ đề (P-B77); đổi màu chủ đề đã có; «Mặt giấy riêng».

## Bàn giao
