# P-C29 · Bộ cài Windows chạy được trên máy sạch

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** phát hành.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** C · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B52](P-B52-on-dinh-ca-tauri-windows-b17-b33-b34.md), [P-B54](P-B54-vong-doi-worker-tim-kiem.md); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**3 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C29`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/tauri.conf.json` | dòng 1–18 | 1–18 | 41 |
| 2 | `docs/hien-hanh/Lilikan-14-Phan-ra-cong-viec-va-thu-tu-trien-khai.md` | dòng 20–36 | 20–36 | 744 |
| 3 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | dòng 30–55 | 30–55 | 443 |

## Mục tiêu

Người thử tải một tệp cài, cài trên Windows chưa có WebView2 và không có quyền quản trị, mở Lilikan, viết, gỡ cài: kho truyện vẫn còn.

## Phạm vi sửa

`src-tauri/tauri.conf.json`, biểu tượng, một workflow dựng bộ cài chạy tay ở `.github/workflows/`, tài liệu cài. Không đổi bước CI hiện có.

## Hợp đồng

- Cài theo người dùng, không đòi quyền quản trị; kèm cách lấy WebView2 khi máy ngoại tuyến.
- Phiên bản lấy từ một chỗ, hiện ở Trợ giúp cùng commit.
- Cài đè bản mới giữ kho và cấu hình; bản cũ mở kho đã nâng cấp thì báo đúng, không ghi.
- Gỡ cài không đụng thư mục kho.
- **Cần chủ dự án chốt trước `san_sang`:** có ký số không và ai giữ chứng thư; có tự cập nhật không.

## Miền hỗ trợ

- Trong miền: Windows 10 22H2, Windows 11, x64.
- **Ngoài miền:** macOS, Linux, ARM; cửa hàng ứng dụng.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Workflow dựng ra bộ cài, cài và mở được trên máy ảo Windows sạch.
- [ ] Cài đè, gỡ cài: kho còn nguyên, so tổng kiểm.
- [ ] **Người kiểm:** cài trên hai máy thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Trang tải; thu thập số liệu.

## Bàn giao

Điền trước khi mở PR.
