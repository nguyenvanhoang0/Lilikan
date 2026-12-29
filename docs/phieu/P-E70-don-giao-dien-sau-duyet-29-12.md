# P-E70 · Dọn các lỗi nhỏ sau duyệt ngày 29/12: Viết tiếp, cảnh, thuật ngữ, thẻ xuất

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** các màn nêu ở Hợp đồng.
- **Bản sửa của** Không có. TL gom 29/12 từ mục Nên sửa của duyệt [#1153](https://github.com/nguyenvanhoang0/Lilikan/pull/1153), [#1137](https://github.com/nguyenvanhoang0/Lilikan/pull/1137), [#1156](https://github.com/nguyenvanhoang0/Lilikan/pull/1156), câu hỏi của [#1158](https://github.com/nguyenvanhoang0/Lilikan/pull/1158), ca chập chờn ở [#1139](https://github.com/nguyenvanhoang0/Lilikan/pull/1139) và MD-04 của [đối chiếu 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md). Hàng 14, 15 từ duyệt [#1176](https://github.com/nguyenvanhoang0/Lilikan/pull/1176), [#1166](https://github.com/nguyenvanhoang0/Lilikan/pull/1166).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E26](P-E26-noi-viet-tiep.md), [P-B48](P-B48-noi-timeline-canh.md), [P-E17](P-E17-sua-hinh-vung-viet-va-thanh-phan-chung.md) đã gộp #1185) ([P-E12](P-E12-thuat-ngu-ban-dich.md) đã gộp #1156) ([P-E18](P-E18-sua-hinh-khung-cua-so.md) đã gộp #1176) ([P-E56](P-E56-don-loi-nho-tren-man.md) đã gộp #1166); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E70`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 120–200 | 120–200 | 279 |
| 2 | `app/src/app/StudioStatus.svelte` | dòng 190–227 | 190–227 | 92 |
| 3 | `app/src/app/LiveResumeCard.svelte` | dòng 1–124 | 1–124 | 420 |
| 4 | `app/src/lib/features/scene-forms/ChapterScenes.svelte` | dòng 55–110 | 55–110 | 235 |
| 5 | `app/src/lib/features/scene-forms/NewTimelineDialog.svelte` | dòng 40–75 | 40–75 | 105 |
| 6 | `app/tests/editor.spec.js` | dòng 378–399 | 378–399 | 115 |

## Mục tiêu

Mỗi hàng ở bảng dưới hết lỗi, kèm một ca đỏ trước khi sửa. Không đổi hành vi nào khác.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Thanh trạng thái: «Thử lại» lưu xong thì focus rơi, chữ gõ tiếp bị mất | focus về vùng viết, chữ gõ tiếp vào đúng chỗ |
| 2 | Thẻ Viết tiếp ghi «Điểm trên máy này» khi `point_source` là `main_pane` | câu riêng: mở bản viết gần nhất, chưa có điểm đã lưu; cầu mẫu có ca này |
| 3 | Bản thảo không tên ở thẻ Viết tiếp ghi «Bản thảo chưa đặt tên» | lấy dòng đầu, như danh sách bản thảo |
| 4 | Hai chỗ chưa có ca: thanh trạng thái theo khung Phụ đang sửa; lưu lỗi có dấu định dạng rồi gõ tiếp và thử lại | có ca, mỗi dấu gửi đúng một lần |
| 5 | Đọc danh sách Chương lỗi thì cột Cảnh báo «Truyện chưa có Chương» | báo lỗi kèm Thử lại |
| 6 | Cột Cảnh trên kho thật chưa có ca «Truyện chưa có Chương», «Bản thảo này chưa thuộc Chương nào…», «Dự kiến của Quyển»; ca Lưu trữ Quyển còn tiêm lỗi | có đủ ba ca; cầu mẫu lưu trữ Quyển thật |
| 7 | Thuật ngữ: bỏ gắn hồ sơ đã xóa vĩnh viễn rồi Hoàn tác thì dừng ở bước đầu | trả nội dung và trạng thái, không gắn lại, nói rõ hồ sơ không còn |
| 8 | Thuật ngữ: đổi cặp mà đọc lỗi thì hiện cả lỗi lẫn «Chưa có thuật ngữ» | chỉ hiện lỗi |
| 9 | Ô chọn hồ sơ của thuật ngữ: tìm xong trước khi trang đầu về thì trùng hàng, màn hỏng | mỗi hồ sơ một hàng |
| 10 | Thẻ xuất Markdown lỗi ở Soạn thảo chỉ có «Đóng» | thêm «Đổi nơi lưu…», «Thử lại», như thẻ ở Cài đặt; Thử lại giữ `op_id` |
| 11 | Hộp tạo Timeline trên kho chưa có Truyện chọn sẵn «Thuộc Truyện», nút Tạo mờ | chọn sẵn «Độc lập» |
| 12 | Ca `keeps row height and readable labels` ở `picker.spec.js` có thể đo chủ đề mặc định | đặt chủ đề sau khi app đã áp chủ đề đã lưu; ca kiểm đúng chủ đề đang đo |
| 13 | `editor.spec.js` «keeps a paragraph id while its text is edited or split» đỏ khoảng một phần tư số lượt khi máy tải nặng, cả trên `main` | tìm nguyên nhân bằng chạy lặp 120 lượt. Do bộ thử thì sửa bộ thử; do editor đổi ID đoạn thật thì **dừng, báo TL** |
| 14 | Vừa mở trang, focus ở `body` hoặc ở thanh điều hướng: Page Down, Space, End không cuộn trang; ca `E18-6 scroll keys` ở `page-scroll.spec.js` chập chờn khi máy tải nặng | phím cuộn chạy với vùng cuộn chính, trừ khi focus ở ô nhập hay nút dùng phím đó; ca đạt 50/50 lượt có tải |
| 15 | Tìm và thay: thay chỗ khớp cuối cùng rồi giữ Enter thì chèn đoạn trống vào bài (`FindBar.svelte`) | Enter bị giữ không tới vùng viết; focus chỉ về bài sau khi nhả phím |

## Phạm vi sửa

`app/src/lib/features/{resume,scene-forms,timeline,translation}/`, `app/src/lib/shell/`, `app/src/lib/editor/FindBar.svelte`, `app/src/app/` (`StudioStatus`, `LiveResumeCard`, `StudioPage`), `app/src/lib/workspace/autosave.test.js`, `app/src/lib/bridge/` (chỉ cầu mẫu), `app/src/lib/i18n/vi.json`, bộ thử tương ứng ở `app/tests/`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đổi hình.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười lăm hàng đạt; hàng 1, 2, 3, 5, 7, 8, 9, 10, 11, 14, 15 có ca đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mã lõi.

## Bàn giao

Điền trước khi mở PR.
