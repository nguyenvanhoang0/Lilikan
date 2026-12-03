# P-B05 · Luồng viết thật: Thư viện → viết → lưu → đóng → Viết tiếp

- **Làn** B · **Bước** 4 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A03](P-A03-cau-truc-thu-vien.md), [P-A04](P-A04-vong-ghi-ban-van.md), [P-A07](P-A07-hang-ghi-va-kiem-migration.md), [P-C01](P-C01-sinh-ts-lenh-va-ma.md), [P-B03](P-B03-vo-app-thu-vien.md), [P-B04](P-B04-editor-toi-thieu.md) · **Mở khóa** —

## Mục tiêu

Nối adapter thật cho Thư viện và Studio; tự lưu theo nhịp `tham_so [luu]`; điểm Viết tiếp.

## Đọc

- 15 §4 bước 4
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2

## Phạm vi sửa

`app/src/lib/bridge/`, `app/src/lib/workspace/`, `app/src/lib/features/thu_vien/`, `src-tauri/`

## Hợp đồng

Dùng lệnh `lib_*`, `ed_*` đã có; không thêm lệnh.

## Dữ liệu

Kho thật trong thư mục tác giả chọn.

## Nghiệm thu

- [ ] Tạo Truyện, Chương, gõ, đóng app, mở lại vào đúng chỗ
- [ ] Ngắt ngang (tắt tiến trình) mất tối đa phần chưa qua nhịp lưu
- [ ] SD-02, HP-01 ghi đúng
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không sao lưu, tìm kiếm.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
