# P-E69 · Nút xuất một Truyện thành tệp gói

- **Tạo lúc** 2026-12-29 16:10 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, Cài đặt › Dữ liệu.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 16:04, đi cùng [P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md). [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 9 (TL 29/12).

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md) ([P-B97](P-B97-xuat-markdown-that.md) đã gộp #833); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E69`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/transfer/ExportMarkdownView.svelte` | dòng 1–141 | 1–141 | 531 |
| 2 | `app/src/lib/features/transfer/export-session.ts` | dòng 1–133 | 1–133 | 565 |
| 3 | `docs/phieu/P-B97-xuat-markdown-that.md` | dòng 28–70 | 28–70 | 726 |

## Mục tiêu

Ở khối Nhập và xuất trong Cài đặt, tác giả chọn «Mùa gió chướng», bấm «Xuất gói Truyện…», chọn nơi lưu; thẻ việc chạy rồi báo «Đã xuất Mua-gio-chuong.zip, 4,2 MB».

## Phạm vi sửa

`app/src/lib/features/transfer/`, `app/src/lib/bridge/`, cầu mẫu, `app/tests/`. Không sửa lõi.

## Hợp đồng

- Nút nằm cạnh Xuất Markdown, dùng lại phiên việc của `export-session.ts` (đổi kho thì bỏ, chưa có trả lời thì gửi lại cùng `op_id`), không viết phiên thứ hai.
- Một câu phân biệt hai lối: Markdown để đọc ở nơi khác; gói để mở lại bằng Lilikan ở máy khác.
- Tệp trùng tên: hộp lưu tệp của Windows đã hỏi; app chỉ hỏi khi lệnh trả `exists` (tệp xuất hiện sau đó). Lỗi theo câu của `loi.toml`.
- Bản thiết kế B4 chưa vẽ nút này: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** xuất nhiều Truyện một lượt.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu, hủy giữa chừng, tệp trùng tên, đổi kho khi đang chạy.
- [ ] Kho chỉ đọc vẫn xuất được.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Nhập gói (P-E28).

## Bàn giao

Điền trước khi mở PR.
