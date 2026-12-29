# P-E77 · Cài đặt › Dữ liệu: «Chuyển kho…» có xem trước

- **Tạo lúc** 2026-12-29 18:22 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 18:17, câu 3 của [đối chiếu mục đích 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md).

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A93](P-A93-chuyen-thu-muc-kho.md); **Mở khóa** [P-E78](P-E78-lan-dau-mo-app-viet-ngay.md)

## Mục lục đọc

**4 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E77`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/F7-Xoa-Quyen-gop-ho-so.md` | dòng 153–163 | 153–163 | 163 |
| 2 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 20–48 | 20–48 | 177 |
| 3 | `app/src/lib/features/settings/RestoreDialog.svelte` | dòng 1–218 | 1–218 | 460 |
| 4 | `app/src/lib/features/transfer/export-session.ts` | dòng 1–90 | 1–90 | 388 |

## Mục tiêu

Ở Cài đặt › Dữ liệu, tác giả bấm «Chuyển kho…», chọn `D:\Viết\Lilikan`. Hộp ghi «1,8 GB · 3 Truyện, 7 bản thảo độc lập · ổ đích còn 120 GB». Bấm Chuyển, thẻ việc nền chạy; xong thì mục Kho hiện đường dẫn mới và có nút mở thư mục cũ.

## Phạm vi sửa

`app/src/lib/features/settings/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/backup-settings.spec.js`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- Hộp mở sau khi chọn thư mục; mọi lý do không chuyển được của `vault_move_preview` hiện ở hộp kèm «Chọn thư mục khác…».
- Đóng thẻ việc nền không hủy việc; Hủy là nút riêng, nói rõ kho vẫn ở chỗ cũ. Mỗi lượt một `op_id`, Thử lại dùng lại.
- Xong thì nói thư mục cũ **còn nguyên**, kèm «Mở thư mục cũ». Hai lựa chọn «Tự xóa sau», «Thùng rác» của F7 chưa làm, ghi Chỗ lệch.
- Kho chỉ đọc, thư mục đang mất: nút mờ kèm lý do.

## Miền hỗ trợ

- Trong miền: MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** xóa thư mục cũ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím; hủy giữa chừng; lỗi rồi Thử lại.
- [ ] **Người kiểm:** chuyển kho thật giữa hai ổ trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mã lõi.

## Bàn giao

Điền trước khi mở PR.
