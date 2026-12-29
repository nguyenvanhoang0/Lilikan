# P-C29 · Bộ cài Windows chạy được trên máy sạch

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** phát hành.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa theo mô phỏng [#1145](https://github.com/nguyenvanhoang0/Lilikan/pull/1145) 29/12. Chủ dự án chốt 29/12 16:04: bản thử chưa ký số, chưa tự cập nhật. [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1530.md), mục 1, 2.

- **Làn** C · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** — · **Mô phỏng** #1145 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md), [P-E67](P-E67-phien-ban-o-tro-giup.md)

## Mục lục đọc

**4 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C29`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/tauri.conf.json` | dòng 1–18 | 1–18 | 41 |
| 2 | `src-tauri/src/main.rs` | dòng 279–324 | 279–324 | 139 |
| 3 | `src-tauri/src/vault.rs` | dòng 195–255 | 195–255 | 288 |
| 4 | `docs/hien-hanh/Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md` | dòng 17–41 | 17–41 | 695 |

## Mục tiêu

Người thử tải một tệp cài, cài trên Windows chưa có WebView2 và không có quyền quản trị, mở Lilikan, viết, gỡ cài: kho truyện vẫn còn.

## Bất biến

1. **Cài đè, lên bản mới, gỡ cài không xóa bản thảo.** Bản làm việc nằm ở `%LOCALAPPDATA%\<identifier>` (`vaults/`, `vaults.json`), không nằm ở thư mục kho tác giả chọn: thư mục đó chỉ giữ bộ tệp sao lưu.
2. **Bộ gỡ không có ô «Xóa dữ liệu ứng dụng».** Bộ gỡ mặc định của Tauri có ô này; tick vào là xóa cả thư mục trên. Dùng mẫu NSIS riêng: bỏ ô, bỏ tham số `/DELETEAPPDATA` nếu bản Tauri đang dùng có, bỏ hai lệnh xóa thư mục. Cài đè cũng đi qua trang đó, vì «gỡ bản cũ trước khi cài» được chọn sẵn.
3. **`identifier` không đổi** sau bản đầu tiên phát hành: đổi là app không thấy dữ liệu cũ.
4. **Bộ cài không tắt ngang app đang mở:** đòi tác giả tự đóng Lilikan rồi bấm Thử lại, kể cả khi cài im lặng (mẫu mặc định tắt hẳn tiến trình).
5. Một số phiên bản cho mọi nơi: app, lõi, bộ cài, tệp chẩn đoán.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Cài trên Windows sạch, tài khoản thường, máy đang mất mạng | cài được, mở được, viết được |
| 2 | Viết 1.000 tiếng, cài đè cùng số, cài đè bản mới hơn, giữ mọi lựa chọn mặc định | `vaults/`, `vaults.json`, cấu hình và thư mục kho nguyên tổng kiểm |
| 3 | Gỡ cài với **mọi** lựa chọn bộ gỡ đưa ra; cài lại | như ca 2; mở lại thấy đủ truyện |
| 4 | Gõ xong rồi chạy bộ cài, bộ gỡ ngay khi app đang mở; cài im lặng | nhắc đóng app, không tắt tiến trình; chữ còn đủ |
| 5 | Bản cũ mở kho đã nâng cấp | `vault.format_newer`, không ghi |
| 6 | Máy đã có WebView2 | bỏ qua bước cài WebView2 |

## Phạm vi sửa

`src-tauri/tauri.conf.json`, mẫu hoặc móc NSIS của bộ cài, biểu tượng, `Cargo.toml` gốc và của hai crate (số phiên bản chung), `src-tauri/build.rs` (commit lúc dựng), một workflow dựng bộ cài chạy tay ở `.github/workflows/`, tài liệu cài. Không đổi bước CI hiện có.

## Hợp đồng

- Cài theo người dùng, không đòi quyền quản trị; **kèm sẵn trình cài WebView2 ngoại tuyến** (quyết định 11/12, thay `downloadBootstrapper` ở 12; bộ cài nặng thêm khoảng 127 MB).
- Phiên bản lấy từ một chỗ, commit đưa vào bản dựng. Phần hiện ở Trợ giúp: [P-E67](P-E67-phien-ban-o-tro-giup.md). Tài liệu cài chỉ thư mục dữ liệu cho người muốn xóa sạch.
- Cài đè bản mới giữ kho và cấu hình; bản cũ mở kho đã nâng cấp thì báo đúng, không ghi.
- **Bản thử chưa ký số, chưa tự cập nhật** (chủ dự án chốt 29/12 16:04): trang tải nói rõ cảnh báo của Windows; ký trước khi phát hành công khai (12).

## Miền hỗ trợ

- Trong miền: Windows 11 x64. Windows 10 22H2: thử một lượt, ghi kết quả.
- **Ngoài miền:** macOS, Linux, ARM; cửa hàng ứng dụng.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Workflow dựng ra bộ cài và chạy ca 2, 3, 5 ở chế độ im lặng, so tổng kiểm trước và sau.
- [ ] Ca 2, 3 đỏ với bộ gỡ mặc định khi tick ô xóa dữ liệu.
- [ ] **Người kiểm:** ca 1, 4, 6 trên hai máy thật, một máy chưa có WebView2.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Trang tải; thu thập số liệu.

## Bàn giao

Điền trước khi mở PR.
