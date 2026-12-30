# Lilikan · Cài đặt và gỡ cài trên Windows

- **Tạo lúc** 2026-12-29 19:37 (UTC+07:00)
- **Ảnh hưởng đến** [12 · Công nghệ và lộ trình nền tảng](../hien-hanh/Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md) §1, dòng «Hiển thị Windows»: bộ cài kèm sẵn WebView2 thay cho `downloadBootstrapper` (quyết định 11/12), dòng đó chưa sửa.
- **Bản sửa của** Không có.

## Cho người thử

**Cần có:** Windows 11 x64. Không cần quyền quản trị, không cần mạng lúc cài.

1. Chạy `Lilikan_<phiên bản>_x64-setup.exe`. Bản thử **chưa ký số**, nên Windows có thể hiện cảnh báo «Windows đã bảo vệ PC của bạn». Đối chiếu SHA-256 với tệp `.sha256` đi kèm, rồi bấm «Thông tin thêm», «Vẫn chạy».
2. Máy chưa có WebView2 thì bộ cài tự cài bản kèm sẵn. Máy đã có thì bỏ qua bước này.
3. **Lên bản mới:** chạy bộ cài mới, giữ các lựa chọn có sẵn. Bản thử không tự cập nhật.
4. Lilikan đang mở thì bộ cài và bộ gỡ chờ bạn đóng; chúng không tự tắt app.

**Gỡ cài không xóa truyện.** Bộ gỡ chỉ bỏ chương trình; cài lại là thấy đủ truyện.

| Thư mục | Giữ gì |
|---|---|
| `%LOCALAPPDATA%\Lilikan` | Chương trình; bộ gỡ xóa tệp của nó |
| `%LOCALAPPDATA%\io.github.nguyenvanhoang0.lilikan` | **Bản thảo đang viết**, danh sách kho, thiết lập theo máy |
| Thư mục kho bạn đã chọn | Bộ tệp sao lưu |

Muốn xóa sạch: gỡ cài, rồi tự xóa hai thư mục cuối. Xóa rồi thì không lấy lại được, kể cả phần chưa kịp sao lưu.

**Chạy im lặng:** `/S`. App đang mở thì bộ cài thoát với mã 2 và không đổi tệp nào. Bộ gỡ cũng không đổi gì, nhưng muốn đọc mã thoát phải gọi `uninstall.exe /S _?=<thư mục cài>`: gọi thường thì NSIS chép bộ gỡ ra chỗ tạm rồi trả mã 0 ngay.

## Cho người dựng

- Dựng: chạy tay workflow «Bộ cài Windows» (`.github/workflows/bo-cai.yml`); tệp cài và SHA-256 nằm ở mục Artifacts của lượt chạy. Workflow cũng tự chạy ở PR sửa tệp của bộ cài.
- **Số phiên bản** chỉ sửa ở `[workspace.package]` của `Cargo.toml` gốc. Commit đi vào bản dựng qua biến `LILIKAN_BUILD_COMMIT`; dựng trên máy người làm thì trống.
- **Không đổi** `identifier` và `publisher` trong `src-tauri/tauri.conf.json` sau bản đầu tiên phát hành: app sẽ không thấy dữ liệu cũ, bộ cài không thấy bản đã cài.
- **Nâng `@tauri-apps/cli`:** chép lại `installer.nsi` và `Vietnamese.nsh` của đúng thẻ, làm lại các chỗ ghi «Lilikan:», sửa thẻ ở dòng đầu. Workflow báo lỗi khi hai bên lệch; `src-tauri/tests/installer.rs` báo lỗi khi ô xóa dữ liệu hay đoạn tắt app lọt lại.
