# P-E56 · Dọn các lỗi nhỏ trên màn đã nối kho thật

- **Tạo lúc** 2026-12-29 08:15 (UTC+07:00)
- **Ảnh hưởng đến** xuất Markdown, Timeline, Tìm và thay, Hành trình viết, Cần xử lý, Cài đặt soạn thảo, thành phần chung.
- **Bản sửa của** Không có. Gom các mục Nên sửa còn lại sau khi gộp (duyệt PR #572, #607, #672, #719, #777, #778, #831, #833, #954, #971), TL đối chiếu mã trên `main` 29/12; chủ dự án đồng ý 29/12 08:09. Chưa chạy lại từng lỗi: mục nào không tái hiện được thì ghi vào Bàn giao và bỏ qua.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B97](P-B97-xuat-markdown-that.md), [P-E01](P-E01-danh-sach-timeline-that.md), [P-B74](P-B74-tim-va-thay-trong-chuong.md), [P-E10](P-E10-noi-man-can-xu-ly.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E56`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/transfer/export-session.ts` | dòng 90–258 | 90–258 | 597 |
| 2 | `app/src/lib/features/scene-forms/Timelines.svelte` | dòng 1–73 | 1–73 | 238 |
| 3 | `app/src/lib/editor/FindBar.svelte` | dòng 110–250 | 110–250 | 368 |
| 4 | `app/src/lib/editor/find-replace.ts` | dòng 264–280 | 264–280 | 68 |
| 5 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 110–160 | 110–160 | 160 |
| 6 | `app/src/lib/features/review-queue/QueuePanel.svelte` | dòng 60–115 | 60–115 | 114 |
| 7 | `app/src/lib/features/settings-writing/lists.ts` | dòng 225–310 | 225–310 | 393 |
| 8 | `app/src/lib/ui/basic/EditableTitle.svelte` | dòng 60–100 | 60–100 | 165 |
| 9 | `app/src/lib/ui/basic/SegmentedControl.svelte` | dòng 40–78 | 40–78 | 83 |
| 10 | `app/src/lib/features/tool-rail/RailButton.svelte` | dòng 45–86 | 45–86 | 122 |

## Mục tiêu

Tác giả xuất cả Quyển ra Markdown. Kho bận đúng lúc app hỏi tiến độ: thẻ vẫn báo đang xuất, rồi báo xong. Hôm nay thẻ báo hỏng trong khi việc vẫn chạy, và bấm Xuất lần nữa thì có hai lượt.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Xuất, lần hỏi tiến độ thứ hai trả `db.busy` | giữ thẻ đang chạy, hỏi lại cùng `job_id`, như `SettingsPage.svelte`; chỉ `phase` của việc mới kết luận hỏng |
| 2 | Bấm Hủy khi lệnh hủy lỗi | thẻ còn chạy, có câu báo lỗi, bấm Hủy lại được |
| 3 | Tạo Timeline xong mà đọc lại danh sách lỗi | hộp đóng, Timeline không tạo lần hai; danh sách có Thử lại, chỉ đọc lại |
| 4 | Tìm và thay: bấm Thay, Ctrl+Z, rồi Ctrl+Y hoặc Ctrl+Shift+Z khi tiêu điểm còn ở nút | làm lại được |
| 5 | Không có kết quả nào | «Thay», «Thay tất cả…» mờ |
| 6 | Chương một đoạn: Ctrl+A rồi Ctrl+F | ô tìm có sẵn chữ đang chọn |
| 7 | Hành trình viết: «Đặt lại bộ lọc», «Thử lại» bằng Enter | tiêu điểm về tiêu đề, không rơi về `body` |
| 8 | Cần xử lý: chọn nguồn bằng bàn phím mà đọc lỗi | tiêu điểm về nút Thử lại |
| 9 | Cần xử lý: bỏ qua việc duy nhất ở trang 2 của 25 việc, lệnh chưa về | không hiện «Không còn việc nào» cạnh «25 việc» |
| 10 | Độ dài Chương 9.000 tiếng, dự kiến 2.000 | «Độ dài 450 %» |
| 11 | Truyện Tham chiếu có nhãn «Đò ngang» trùng tên Thư viện, bấm «Chuyển thành bản riêng…» | mở hộp xem trước như «Áp bộ của Thư viện…», không tự nối |
| 12 | Rời trang khi đang lưu tên | không có lỗi trong bảng điều khiển |
| 13 | Tương phản cao: lựa chọn bị khóa ở `SegmentedControl` | màu chữ `GrayText` |
| 14 | Rê chuột trên ray công cụ ở bốn chủ đề sáng | chữ nhãn đạt 4,5:1 |

## Phạm vi sửa

Mười tệp ở Mục lục đọc, `app/src/lib/features/resume/status.ts` và bộ thử của nó, `StorySettings*.svelte`, `LiveQueue.svelte`, `app/tests/`, chữ của các tính năng đó. Không Rust, không lệnh mới. [P-E19](P-E19-timeline-va-arc-that.md) đang sửa `Timelines.svelte`: bên gộp sau lấy `main`.

## Hợp đồng

- Mỗi ca một bộ thử đỏ trước khi sửa. Sửa ở đúng chỗ gây lỗi, không thêm thành phần chung mới.
- Ca 10 đổi kỳ vọng ở `resume.test.js`; các ca khác không sửa kỳ vọng sẵn có.
- Ca 11: dùng lại hộp và phép tính xem trước đã có.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề và Tương phản cao; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** các màn hồ sơ Wiki ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md), [P-E30](P-E30-noi-gop-ho-so-wiki.md)), Mệnh đề ([P-E42](P-E42-noi-man-menh-de.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa; ca không tái hiện được có ghi cách đã thử.
- [ ] Ca 14 ghi số đo ở từng chủ đề.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xuất một Quyển thật và tìm, thay một Chương trên Windows.

## Không làm

Đổi bố cục; sửa lõi.

## Bàn giao

Điền trước khi mở PR.
