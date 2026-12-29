# P-C29 · Bộ cài Windows chạy được trên máy sạch

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** phát hành.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa theo mô phỏng [#1145](https://github.com/nguyenvanhoang0/Lilikan/pull/1145) 29/12. Chủ dự án chốt 29/12 16:04: bản thử chưa ký số, chưa tự cập nhật. [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1530.md), mục 1, 2. TL sửa theo mô phỏng [#1187](https://github.com/nguyenvanhoang0/Lilikan/pull/1187) 29/12.

- **Làn** C · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** — · **Mô phỏng** #1187 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md), [P-E67](P-E67-phien-ban-o-tro-giup.md)

## Mục lục đọc

**4 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C29`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/tauri.conf.json` | dòng 1–18 | 1–18 | 43 |
| 2 | `src-tauri/src/main.rs` | dòng 286–331 | 286–331 | 139 |
| 3 | `src-tauri/src/vault.rs` | dòng 195–255 | 195–255 | 288 |
| 4 | `docs/hien-hanh/Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md` | dòng 17–41 | 17–41 | 695 |

## Mục tiêu

Người thử tải một tệp cài, cài trên Windows chưa có WebView2 và không có quyền quản trị, mở Lilikan, viết, gỡ cài: kho truyện vẫn còn.

## Bất biến

1. **Cài đè, lên bản mới, gỡ cài không xóa bản thảo.** Bản làm việc nằm ở `%LOCALAPPDATA%\<identifier>` (`vaults/`, `vaults.json`), không nằm ở thư mục kho tác giả chọn: thư mục đó chỉ giữ bộ tệp sao lưu.
2. **Bộ gỡ không có ô «Xóa dữ liệu ứng dụng».** Bộ gỡ mặc định của Tauri có ô này; tick vào là xóa cả thư mục trên. Dùng mẫu NSIS riêng: bỏ ô, bỏ hai lệnh xóa thư mục. Tauri 2.11.5 không có tham số `/DELETEAPPDATA`; kiểm lại mỗi lần nâng Tauri và chép lại mẫu. Cài đè cũng đi qua trang đó, vì «gỡ bản cũ trước khi cài» được chọn sẵn.
3. **`identifier` không đổi** sau bản đầu tiên phát hành: đổi là app không thấy dữ liệu cũ.
4. **Bộ cài không tắt ngang app đang mở:** áp cho cả bộ cài và bộ gỡ (mẫu mặc định tắt hẳn tiến trình). Có giao diện: hộp Thử lại / Hủy, lặp tới khi app đóng. Im lặng (`/S`, `/P`): thoát mã khác 0, **không đổi tệp nào**, nên phép kiểm đứng trước cả bước cài WebView2.
5. Một số phiên bản cho mọi nơi: app, lõi, bộ cài, tệp chẩn đoán.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Cài trên Windows sạch, tài khoản thường, máy đang mất mạng | cài được, mở được, viết được |
| 2 | Viết 1.000 tiếng, cài đè cùng số, cài đè bản mới hơn, giữ mọi lựa chọn mặc định | `vaults/`, `vaults.json`, cấu hình và thư mục kho nguyên tổng kiểm |
| 3 | Gỡ cài với **mọi** lựa chọn bộ gỡ đưa ra; cài lại | như ca 2; mở lại thấy đủ truyện |
| 4 | Gõ xong rồi chạy bộ cài, bộ gỡ ngay khi app đang mở | có giao diện: hộp Thử lại / Hủy; im lặng: thoát mã khác 0, không đổi tệp nào. Cả hai không tắt tiến trình, chữ còn đủ |
| 5 | Bản cũ mở kho đã nâng cấp | `vault.format_newer`, không ghi: bằng chứng là ca thử sẵn có của lõi; workflow chỉ kiểm bộ cài bản cũ không đổi tệp nào của kho |
| 6 | Máy đã có WebView2 | bỏ qua bước cài WebView2 |

## Phạm vi sửa

`src-tauri/tauri.conf.json`, mẫu NSIS riêng của bộ cài và tệp chữ của nó, biểu tượng, `Cargo.toml` gốc và của ba crate (số phiên bản chung), `Cargo.lock`, `src-tauri/build.rs` (commit lúc dựng), một workflow dựng bộ cài chạy tay ở `.github/workflows/`, tài liệu cài. Không đổi bước CI hiện có.

## Hợp đồng

- Cài theo người dùng, không đòi quyền quản trị; **kèm sẵn trình cài WebView2 ngoại tuyến** (quyết định 11/12, thay `downloadBootstrapper` ở 12; bộ cài nặng thêm khoảng 127 MB).
- `publisher` là «Lilikan» (chủ dự án chốt 29/12 18:17), không đổi sau bản đầu; để trống thì Windows hiện nhà phát hành là «github» và khóa registry mang tên đó.
- Phiên bản lấy từ `[workspace.package]`. Commit qua **biến môi trường do workflow đặt**, `build.rs` chuyển vào bản dựng; không có thì trống, để [P-E67](P-E67-phien-ban-o-tro-giup.md) ghi «bản thử trên máy».
- **Workflow bộ cài** chạy tay và chạy theo `pull_request` có `paths` chỉ gồm tệp của bộ cài, để kiểm được trước khi gộp. Dữ liệu của ca 2, 3 là một vùng dữ liệu mẫu đặt sẵn; **không mở app giữa hai lần đo**, vì mở app là ghi thêm dòng chẩn đoán. Phần hiện ở Trợ giúp: [P-E67](P-E67-phien-ban-o-tro-giup.md). Tài liệu cài chỉ thư mục dữ liệu cho người muốn xóa sạch.
- Cài đè bản mới giữ kho và cấu hình; bản cũ mở kho đã nâng cấp thì báo đúng, không ghi.
- **Bản thử chưa ký số, chưa tự cập nhật** (chủ dự án chốt 29/12 16:04): trang tải nói rõ cảnh báo của Windows; ký trước khi phát hành công khai (12).

## Miền hỗ trợ

- Trong miền: Windows 11 x64. Windows 10 22H2: thử một lượt, ghi kết quả.
- **Ngoài miền:** macOS, Linux, ARM; cửa hàng ứng dụng.

## Tiến độ

- [x] Kế hoạch (bỏ qua theo lam-tu-dong.md mục 4)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Workflow dựng hai số phiên bản, đặt dữ liệu mẫu, chạy im lặng: cài đè, gỡ rồi cài bản mới, gỡ rồi cài lại, cài bản cũ đè bản mới; tổng kiểm vùng dữ liệu không đổi.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1225 đã duyệt Đạt).
- [x] Ca tĩnh trên mẫu (không có `DeleteAppData`, không có `RmDir /r` chạm thư mục dữ liệu) đỏ với mẫu gốc của Tauri. Chế độ im lặng không hiện ô xóa, nên bộ gỡ mặc định vẫn qua ca 2, 3 của workflow; ca tĩnh mới là ca bắt lỗi.
- [ ] **Người kiểm:** ca 1, 4, 6 và phần giao diện của ca 2, 3 trên hai máy thật, một máy chưa có WebView2. Một lượt đối chứng: bản dựng bằng mẫu gốc, tick ô, thấy `vaults/` mất.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1225 đã duyệt Đạt.

## Không làm

Trang tải; thu thập số liệu.

## Bàn giao

- **Đã đọc:** 4/4, và hai báo cáo mô phỏng. Đọc thêm: `installer.nsi`, `utils.nsh`, `mod.rs` của Tauri 2.11.5 để làm mẫu riêng.
- **Đã xong:**
  - `src-tauri/windows/`: mẫu NSIS và chữ tiếng Việt chép từ đúng thẻ, chỗ khác mẫu gốc ghi «Lilikan:». Bỏ ô và hai lệnh xóa dữ liệu. Không còn đoạn tắt app; phép kiểm đứng ở `.onInit`, `un.onInit` và trước bước WebView2.
  - Số phiên bản ở `[workspace.package]`, ba crate kế thừa. Commit qua `LILIKAN_BUILD_COMMIT` (P-E67 đọc bằng `env!`).
  - Workflow `bo-cai.yml` và `verify-installer.ps1`.
  - [Tài liệu cài](../phat-trien/Lilikan-Cai-dat-Windows-2026-12-29.md).
- **Kiểm:**
  - `src-tauri/tests/installer.rs`: 6 ca; ba ca của mẫu đỏ với mẫu gốc.
  - Chạy thử bằng Wine với tệp `.exe` giả: mẫu gốc tắt app ở cả năm lượt im lặng khi app mở; mẫu này giữ app, dữ liệu và tệp đã cài. Đã đi giao diện cài đè, lên bản mới, gỡ, Thử lại, Hủy.
  - Trên Windows: kết quả workflow ở bình luận PR.
  - Ca Người kiểm còn chờ đủ; Wine không thay được máy thật, và chưa thử trình cài WebView2 ngoại tuyến.
- **Khác mẫu gốc ngoài yêu cầu:** khóa WebView2 ghi `0.0.0.0` tính là chưa cài, vì máy đã gỡ runtime sẽ cài xong mà không mở được app.
- **Còn mở:** dòng 17 của tài liệu 12 vẫn ghi `downloadBootstrapper` (ngoài Phạm vi sửa). P-E67.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL:** gọi `uninstall.exe /S` khi app đang mở thì không đổi gì, nhưng mã thoát là 0: NSIS chép bộ gỡ ra chỗ tạm rồi tiến trình đầu thoát ngay. Mã 2 chỉ đọc được khi thêm `_?=<thư mục cài>`. Đã ghi vào tài liệu cài và kiểm cả hai cách. Có chấp nhận không?

**Đóng phiếu (TL, 30/12):** PR #1225 đã gộp vào `main` qua PR ghép #1263. TL trả lời: chấp nhận. **Ngoại lệ của Bất biến 4:** `uninstall.exe /S` gọi thẳng khi app đang mở không đổi tệp nào nhưng trả mã 0, vì NSIS chép bộ gỡ ra chỗ tạm; muốn đọc mã thật thì thêm `_?=<thư mục cài>`.
