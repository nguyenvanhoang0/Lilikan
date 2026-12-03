# P-B04 · Editor Tiptap gõ tiếng Việt ổn định, xuất nội dung có cấu trúc

- **Làn** B · **Bước** 3 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B01](P-B01-dung-vo-tauri-svelte.md) · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

`app/src/lib/editor/`: Tiptap 3, đoạn, tiêu đề, đậm, nghiêng, dấu phân cảnh; nội dung theo `noi_dung.schema.json`; undo/redo.

## Đọc

- 03 Yêu cầu soạn thảo (KT-ED), 04 Đa ngôn ngữ (IME)
- `docs/phat-trien/sqlite/json/noi_dung.schema.json`
- Bảng A14, T1 ở `docs/thiet-ke/`

## Phạm vi sửa

`app/src/lib/editor/`

## Hợp đồng

Không đổi.

## Dữ liệu

Chương mẫu 20.000 từ để thử.

## Nghiệm thu

- [ ] Gõ Telex, VNI qua Unikey và IME Windows không mất, không nhân đôi ký tự
- [ ] Chương 20.000 từ gõ không giật
- [ ] Nội dung xuất qua schema JSON đạt
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không lưu thật (P-B05).

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
