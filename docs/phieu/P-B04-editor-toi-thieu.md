# P-B04 · Editor Tiptap gõ tiếng Việt ổn định, xuất nội dung có cấu trúc

- **Làn** B · **Bước** 3 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B01](P-B01-dung-vo-tauri-svelte.md) · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

`app/src/lib/editor/`: Tiptap 3, đoạn, tiêu đề, đậm, nghiêng, dấu phân cảnh; nội dung theo `noi_dung.schema.json`; undo/redo.

## Đọc

- [03 · Yêu cầu soạn thảo](../hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md) §2 dòng ED-01, ED-02, ED-03; §4 ca KT-ED-01 và KT-ED-07
- [04 · Đa ngôn ngữ](../hien-hanh/Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md) §2 dòng Việt · vi-VN, §3 dòng NN-03, §5 ca KT-NN-04
- `docs/phat-trien/sqlite/json/noi_dung.schema.json`
- [A14 · Bộ định dạng vai trò](../thiet-ke/van-ban/A14-Bo-dinh-dang-vai-tro.md), [T1 · Bộ công cụ](../thiet-ke/van-ban/T1-Bo-cong-cu.md)

## Phạm vi sửa

`app/src/lib/editor/`

## Hợp đồng

Không đổi.

## Dữ liệu

Chương mẫu 20.000 từ để thử.

## Miền hỗ trợ
Chỉ các mã MHT ([mien-ho-tro.md](../quy-trinh/mien-ho-tro.md)).

## Tiến độ

- [ ] Tiptap 3 với các nút theo `noi_dung.schema.json`
- [ ] Đậm, nghiêng, tiêu đề, dấu phân cảnh, undo/redo
- [ ] Xuất và nạp lại nội dung qua schema
- [ ] Thử chương dài

## Nghiệm thu

- [ ] Bộ thử tự động: chuỗi sự kiện composition (bắt đầu, cập nhật, chốt) không mất, không nhân đôi ký tự
- [ ] **Người kiểm:** gõ Telex, VNI qua Unikey và IME Windows không mất, không nhân đôi ký tự
- [ ] Bộ thử nạp chương 20.000 từ và đo thời gian một giao dịch gõ, ghi số vào Bàn giao
- [ ] **Người kiểm:** chương 20.000 từ gõ không giật
- [ ] Nội dung xuất qua schema JSON đạt
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không lưu thật (P-B05).

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
