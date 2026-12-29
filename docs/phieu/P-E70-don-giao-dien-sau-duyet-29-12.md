# P-E70 · Dọn các lỗi nhỏ sau duyệt ngày 29/12: Viết tiếp, cảnh, thẻ xuất

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** các màn nêu ở Hợp đồng.
- **Bản sửa của** Không có. TL gom 29/12 từ mục Nên sửa của duyệt [#1153](https://github.com/nguyenvanhoang0/Lilikan/pull/1153), [#1137](https://github.com/nguyenvanhoang0/Lilikan/pull/1137), [#1156](https://github.com/nguyenvanhoang0/Lilikan/pull/1156), câu hỏi của [#1158](https://github.com/nguyenvanhoang0/Lilikan/pull/1158), ca chập chờn ở [#1139](https://github.com/nguyenvanhoang0/Lilikan/pull/1139) và MD-04 của [đối chiếu 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md). Hàng 14, 15 từ duyệt [#1176](https://github.com/nguyenvanhoang0/Lilikan/pull/1176), [#1166](https://github.com/nguyenvanhoang0/Lilikan/pull/1166). Tách 29/12 19:50 theo mô phỏng [#1221](https://github.com/nguyenvanhoang0/Lilikan/pull/1221): hàng thuật ngữ, phím cuộn, Tìm và thay sang [P-E89](P-E89-don-thuat-ngu-phim-cuon-tim-thay.md); lỗi Enter ở đầu đoạn sang [P-E88](P-E88-enter-dau-doan-giu-id.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1221 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E26](P-E26-noi-viet-tiep.md), [P-B48](P-B48-noi-timeline-canh.md), [P-E17](P-E17-sua-hinh-vung-viet-va-thanh-phan-chung.md) đã gộp #1185) ([P-E12](P-E12-thuat-ngu-ban-dich.md) đã gộp #1156) ([P-E18](P-E18-sua-hinh-khung-cua-so.md) đã gộp #1176) ([P-E56](P-E56-don-loi-nho-tren-man.md) đã gộp #1166); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E70`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 120–200 | 120–200 | 279 |
| 2 | `app/src/app/StudioStatus.svelte` | dòng 190–227 | 190–227 | 92 |
| 3 | `app/src/app/LiveResumeCard.svelte` | dòng 1–124 | 1–124 | 420 |
| 4 | `app/src/lib/features/scene-forms/NewTimelineDialog.svelte` | dòng 40–75 | 40–75 | 105 |
| 5 | `app/src/lib/features/scene-forms/ChapterScenes.svelte` | dòng 55–110 | 55–110 | 235 |
| 6 | `app/src/app/StudioPage.svelte` | dòng 395–440 | 395–440 | 149 |
| 7 | `app/src/app/StudioPage.svelte` | dòng 606–634 | 606–634 | 115 |
| 8 | `app/src/app/StudioPage.svelte` | dòng 1114–1153 | 1114–1153 | 102 |
| 9 | `app/src/app/StudioPage.svelte` | dòng 1411–1445 | 1411–1445 | 82 |
| 10 | `app/src/lib/features/transfer/export-session.ts` | dòng 84–97 | 84–97 | 70 |
| 11 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 460–500 | 460–500 | 184 |

## Mục tiêu

Mỗi hàng ở bảng dưới hết lỗi, kèm một ca đỏ trước khi sửa. Không đổi hành vi nào khác.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Thanh trạng thái: «Thử lại» lưu xong thì focus rơi, chữ gõ tiếp bị mất | focus về vùng viết, chữ gõ tiếp vào đúng chỗ |
| 2 | Thẻ Viết tiếp ghi «Điểm trên máy này» khi `point_source` là `main_pane` | `point_source` là `main_pane`: máy chưa có điểm thì «Bản viết gần nhất · máy này chưa có điểm đã lưu»; điểm có mà Chương đã mất (`reason` khác rỗng) thì «Bản viết gần nhất · chỗ viết trước không còn mở được». Cầu mẫu trả `main_pane` qua lỗi giả đặt sẵn, không đổi mặc định |
| 3 | Bản thảo không tên ở thẻ Viết tiếp ghi «Bản thảo chưa đặt tên» | lấy dòng đầu, như danh sách bản thảo |
| 4 | Hai chỗ chưa có ca: thanh trạng thái theo khung Phụ đang sửa; lưu lỗi có dấu định dạng rồi gõ tiếp và thử lại | có ca, mỗi dấu gửi đúng một lần |
| 5 | Đọc danh sách Chương lỗi thì cột Cảnh báo «Truyện chưa có Chương» | báo lỗi kèm Thử lại |
| 6 | Cột Cảnh trên kho thật chưa có ca «Truyện chưa có Chương», «Bản thảo này chưa thuộc Chương nào…», «Dự kiến của Quyển» | có đủ ba ca (cầu mẫu lưu trữ Quyển thật để [P-E33](P-E33-luu-tru-tu-trang-truyen.md)) |
| 7 | Thẻ xuất Markdown lỗi ở Soạn thảo chỉ có «Đóng» | thêm «Đổi nơi lưu…», «Thử lại», theo cách của `export-session.ts`: chưa có trả lời thì gửi lại đúng `op_id`; việc đã hỏng thì là lượt mới, để không xuất lại bản chữ cũ; đổi nơi lưu luôn là lượt mới |
| 8 | Hộp tạo Timeline trên kho chưa có Truyện chọn sẵn «Thuộc Truyện», nút Tạo mờ | chọn sẵn «Độc lập» |

## Phạm vi sửa

`app/src/lib/features/{resume,scene-forms,timeline}/`, `app/src/app/` (`StudioStatus`, `LiveResumeCard`, `StudioPage` gồm cả đọc danh sách Chương), `app/src/lib/workspace/autosave.test.js`, `app/src/lib/bridge/` (chỉ cầu mẫu), `app/src/lib/i18n/vi.json`, bộ thử tương ứng ở `app/tests/`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đổi hình.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Tám hàng đạt; hàng 1, 2, 3, 5, 7, 8 có ca đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mã lõi.

## Bàn giao

Điền trước khi mở PR.
