# P-E56 · Dọn các lỗi nhỏ trên màn đã nối kho thật

- **Tạo lúc** 2026-12-29 08:15 (UTC+07:00)
- **Ảnh hưởng đến** xuất Markdown, Timeline, Tìm và thay, Hành trình viết, Cần xử lý, Cài đặt soạn thảo, thành phần chung.
- **Bản sửa của** Không có. Gom các mục Nên sửa còn lại sau khi gộp (duyệt PR #572, #607, #672, #719, #777, #778, #831, #833, #954, #971), TL đối chiếu mã trên `main` 29/12; chủ dự án đồng ý 29/12 08:09. Chưa chạy lại từng lỗi: mục nào không tái hiện được thì ghi vào Bàn giao và bỏ qua. TL sửa theo mô phỏng [#1120](https://github.com/nguyenvanhoang0/Lilikan/pull/1120) (mười ca đã tái hiện trên trình duyệt) và [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0830.md), mục 1, 2.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1120 đã duyệt 29/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B97](P-B97-xuat-markdown-that.md), [P-E01](P-E01-danh-sach-timeline-that.md), [P-B74](P-B74-tim-va-thay-trong-chuong.md), [P-E10](P-E10-noi-man-can-xu-ly.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**14 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E56`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/transfer/export-session.ts` | dòng 90–258 | 90–258 | 597 |
| 2 | `app/src/lib/features/scene-forms/Timelines.svelte` | dòng 1–83 | 1–83 | 291 |
| 3 | `app/src/lib/editor/FindBar.svelte` | dòng 110–250 | 110–250 | 368 |
| 4 | `app/src/lib/editor/find-replace.ts` | dòng 264–280 | 264–280 | 68 |
| 5 | `app/src/lib/features/journey/JourneyPage.svelte` | dòng 110–256 | 110–256 | 383 |
| 6 | `app/src/lib/features/review-queue/QueuePanel.svelte` | dòng 60–115 | 60–115 | 114 |
| 7 | `app/src/lib/features/settings-writing/lists.ts` | dòng 225–310 | 225–310 | 393 |
| 8 | `app/src/lib/ui/basic/EditableTitle.svelte` | dòng 60–100 | 60–100 | 165 |
| 9 | `app/src/lib/ui/basic/SegmentedControl.svelte` | dòng 40–78 | 40–78 | 83 |
| 10 | `app/src/lib/features/tool-rail/RailButton.svelte` | dòng 45–86 | 45–86 | 122 |
| 11 | `app/src/app/StudioPage.svelte` | dòng 530–580 | 530–580 | 174 |
| 12 | `app/src/lib/features/transfer/JobCard.svelte` | dòng 45–60 | 45–60 | 48 |
| 13 | `app/src/lib/features/journey/Journal.svelte` | dòng 210–228 | 210–228 | 45 |
| 14 | `app/src/lib/features/settings-writing/ApplyDialog.svelte` | dòng 1–80 | 1–80 | 256 |

## Mục tiêu

Tác giả xuất cả Quyển ra Markdown. Kho bận đúng lúc app hỏi tiến độ: thẻ vẫn báo đang xuất, rồi báo xong. Hôm nay thẻ báo hỏng trong khi việc vẫn chạy, và bấm Xuất lần nữa thì có hai lượt.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Xuất, hỏi tiến độ trả `db.busy` ba lần liền rồi đọc được | thẻ giữ «Đang chạy», rồi báo xong; chỉ `phase` của việc mới kết luận hỏng; như vậy ở cả Soạn thảo |
| 2 | Bấm Hủy khi lệnh hủy lỗi | thẻ còn chạy, có câu báo lỗi, bấm Hủy lại được |
| 3 | Tạo Timeline xong mà đọc lại danh sách lỗi | hộp đóng, không gửi lệnh tạo lần hai; danh sách có Thử lại, chỉ đọc lại |
| 4 | Tìm và thay: bấm Thay, Ctrl+Z, rồi Ctrl+Y hoặc Ctrl+Shift+Z khi tiêu điểm còn ở nút | làm lại được |
| 5 | Không có kết quả nào; Chương có một chỗ khớp, bấm Thay, Ctrl+Z, Ctrl+Y | «Thay», «Thay tất cả…» mờ; chữ cũ trở lại, rồi lại thành chữ mới |
| 6 | Chương một đoạn: Ctrl+A rồi Ctrl+F; Chương hai đoạn | ô tìm có sẵn chữ đang chọn; nhiều đoạn thì ô tìm trống như nay |
| 7 | Hành trình viết: «Đặt lại bộ lọc», «Thử lại» bằng Enter | tiêu điểm về tiêu đề, không rơi về `body` |
| 8 | Cần xử lý: chọn nguồn bằng bàn phím mà đọc lỗi | tiêu điểm về nút Thử lại |
| 9 | (bỏ: `main` đã sửa, có bộ thử ở `live-review.spec.js`) | — |
| 10 | Độ dài Chương 9.000 tiếng, dự kiến 2.000 | «Độ dài 450 %» |
| 11 | Truyện Tham chiếu có nhãn «Đò ngang» trùng tên Thư viện, bấm «Chuyển thành bản riêng…» | mở hộp xem trước như «Áp bộ của Thư viện…», không tự nối |
| 12 | Rời trang khi đang lưu tên | không có lỗi trong bảng điều khiển |
| 13 | Tương phản cao: lựa chọn bị khóa ở `SegmentedControl` | màu chữ `GrayText` |
| 14 | Rê chuột trên ray công cụ ở bốn chủ đề sáng | chữ nhãn đạt 4,5:1 |

## Phạm vi sửa

Mười tệp ở Mục lục đọc, `app/src/lib/features/resume/status.ts` và bộ thử của nó, `StorySettings*.svelte`, `JobCard.svelte`, `transfer.ts`, `Journal.svelte`, `ApplyDialog.svelte`, `app/src/app/StudioPage.svelte` (chỉ chỗ hỏi tiến độ xuất), `app/tests/`, chữ của các tính năng đó. Không Rust, không lệnh mới. [P-E19](P-E19-timeline-va-arc-that.md) đang sửa `Timelines.svelte`: bên gộp sau lấy `main`.

## Hợp đồng

- Mỗi ca một bộ thử đỏ trước khi sửa. Sửa ở đúng chỗ gây lỗi, không thêm thành phần chung mới.
- Ca 10 đổi kỳ vọng ở `resume.test.js`; các ca khác không sửa kỳ vọng sẵn có.
- **Ca 1:** `db.busy`, `op.timeout` thì tự hỏi lại theo `chu_ky_hoi_tien_do`. Lỗi khác, hoặc bận mười lần liền: giữ thẻ, hiện câu lỗi và nút «Kiểm tra lại», chỉ đọc lại việc cũ, không gửi lượt xuất mới. Đổi kho thì thôi hỏi. Không chép `SettingsPage.svelte`: trang đó dừng hỏi khi gặp lỗi. Sửa cả chỗ hỏi ở `StudioPage.svelte`. Số mười là hằng trong tệp, không phải tham số.
- **Ca 4, 5:** nút sắp mờ mà đang giữ tiêu điểm thì đưa tiêu điểm về vùng viết, như sau «Thay tất cả».
- Ca 11: dùng `ApplyDialog`, mở thẳng bước xem trước với cách «Bản riêng»; không có mục trùng tên thì giữ `ConvertDialog` như nay. Màn này mới có bản mẫu, chưa nối kho thật.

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
