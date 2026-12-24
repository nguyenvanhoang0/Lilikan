# Lilikan · Nợ hình theo phiếu

- **Tạo lúc** 2026-12-24 16:50 (UTC+07:00)
- **Ảnh hưởng đến** [phien-code.md](../../quy-trinh/phien-code.md) §1 (chế độ khung tạm); [Sổ nợ hình cũ](../Lilikan-No-hinh.md) đóng, không thêm dòng mới.
- **Bản sửa của** Không có.

Mỗi PR gộp theo chế độ khung tạm thêm **một tệp mới** ở thư mục này, tên là mã phiếu, ví dụ `P-B60.md`. Trước 24/12 mọi PR giao diện cùng thêm dòng vào cuối một sổ, nên gộp PR này thì PR kia xung đột và phải chạy lại CI.

Không lập danh sách tệp ở đây, vì danh sách chung cũng gây xung đột. Xem các mục còn nợ: `grep -l "chưa duyệt" docs/phat-trien/no-hinh/P-*.md`.

## Mẫu

```markdown
# Nợ hình · P-B60

- **Tạo lúc** 2026-12-24 16:50 (UTC+07:00)
- **Ảnh hưởng đến** [P-B60](../../phieu/P-B60-<tên tệp phiếu>.md)
- **Bản sửa của** Không có.

- **PR** #767
- **Phiên bản canvas của bản sao** A24 `1797939879-0320`
- **Chỗ chưa đối chiếu** màn, trạng thái, chủ đề, cỡ cửa sổ chưa so với canvas
- **Kết quả duyệt lô** chưa duyệt
```

Người duyệt lô thay «chưa duyệt» ở dòng cuối bằng kết quả và ngày. Lỗi tìm ra thành phiếu sửa hình riêng.
