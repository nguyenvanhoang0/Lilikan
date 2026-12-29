# P-E67 · Trợ giúp hiện phiên bản và mã bản dựng

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Trợ giúp, báo lỗi của người thử.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1145](https://github.com/nguyenvanhoang0/Lilikan/pull/1145).

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Thẳng · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C29](P-C29-dong-goi-cai-dat-windows.md) (một nguồn số phiên bản, commit lúc dựng); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E67`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings-general/HelpGroup.svelte` | dòng 1–129 | 1–129 | 373 |
| 2 | `src-tauri/src/main.rs` | dòng 287–332 | 287–332 | 139 |

## Mục tiêu

Người thử mở Cài đặt › Trợ giúp, thấy «Lilikan 0.1.0 · a1b2c3d», bấm Sao chép rồi dán vào báo lỗi.

## Phạm vi sửa

`app/src/lib/features/settings-general/HelpGroup.svelte`, `vi.json` của thư mục, `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `src-tauri/src/main.rs`: đưa số phiên bản và commit vào thông tin khởi động sẵn có, không thêm lệnh nếu có chỗ (nêu ở PR); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test` nếu phải thêm.

## Hợp đồng

- Một dòng: tên app, phiên bản, commit bảy ký tự; nút Sao chép dòng đó. Bản dựng trên máy người làm không có commit thì ghi «bản thử trên máy».
- Hiện cả khi kho khóa hay mất mạng.

## Miền hỗ trợ

- Trong miền: MHT-05; sáu chủ đề.
- **Ngoài miền:** kiểm bản mới; ghi chú phát hành.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu; kho chưa mở vẫn hiện.
- [ ] Số ở Trợ giúp bằng số ghi trong tệp chẩn đoán và số ghi vào kho.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Tự cập nhật.

## Bàn giao

Điền trước khi mở PR.
