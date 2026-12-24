# P-B96 · Bảng lệnh và Mở nhanh chạy thật trong Soạn thảo

- **Tạo lúc** 2026-12-24 21:53 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md) (gán phím); màn Wiki khi nối lệnh (tiền tố `@`, `#`).
- **Bản sửa của** Không có. Phiếu nối của [P-B83](P-B83-bang-lenh-va-mo-nhanh.md). Chủ dự án đồng ý 24/12 21:45. App chưa gọi lệnh nào của Ý tưởng, Wiki, Timeline, Hành trình viết, Đối chiếu bản dịch; đây là một trong các phiếu nối màn đợt 3 với lệnh thật.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) (tab, khung, mở Doc); [P-B83](P-B83-bang-lenh-va-mo-nhanh.md) đã gộp #718; **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B96`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/command-palette/CommandPalette.svelte` | dòng 22–50 | 22–50 | 97 |
| 2 | `app/src/lib/features/command-palette/commands.ts` | dòng 1–141 | 1–141 | 528 |
| 3 | `app/src/lib/features/command-palette/palette.ts` | dòng 1–75 | 1–75 | 249 |
| 4 | `app/src/lib/features/command-palette/CommandPaletteSample.svelte` | dòng 25–130 | 25–130 | 386 |
| 5 | `docs/phieu/P-B83-bang-lenh-va-mo-nhanh.md` | dòng 38–54 | 38–54 | 601 |

TL thêm mục đọc của khung Soạn thảo khi P-B95 gộp.


## Mục tiêu

Đang viết Chương 12 trong app thật, tác giả bấm Ctrl+P, gõ «11», Enter: Chương 11 mở, chữ vừa gõ ở Chương 12 đã lưu. Bấm Ctrl+Shift+P, gõ «>hai cot», Enter: tab đổi sang Hai cột và con trỏ về đúng chỗ. Bấm Ctrl+P rồi Enter: về chỗ Viết tiếp.

## Phạm vi sửa

`app/src/lib/features/command-palette/` (nguồn thật, bảng nối mã lệnh với việc làm), `app/src/app/` (chỗ gắn khung và hai phím ở Soạn thảo), `app/tests/`. Không đổi Rust, không thêm lệnh Tauri.

## Hợp đồng

- **Chỉ hiện lệnh chạy được.** Một bảng nối `code` của `commands.ts` với hàm; mã chưa có hàm thì không vào danh sách của app thật. Bản mẫu ở `#/p/command-palette` giữ đủ danh mục.
- **Lệnh có ở phiếu này:** Hoàn tác, Làm lại, Cắt và mọi lệnh định dạng, kiểu đoạn, chèn ký hiệu mà `FormatBar` đang có; Tìm và thay; năm bố cục và Bố cục kế tiếp; Tab mới, Đóng tab, Đổi tên tab; Đặt làm chính, Đổi chỗ; Mở nhanh, Đổi tên, Sao chép toàn chương, Xuất Markdown; mỗi màn ở `register.ts` không cần tham số một lệnh «Mở <tên màn>».
- **Cùng đích, cùng điều kiện với nút.** Lệnh gọi đúng hàm mà nút hay phím đang gọi, kể cả hộp hỏi và cổng kết phiên. Lệnh ghi mờ khi khung có focus không giữ quyền sửa hoặc kho chỉ đọc.
- **Mở nhanh** lấy Chương và bản thảo của Truyện chứa bản chính (`lib_chapter_list`, `lib_draft_list` mọi trang); bản chính là bản thảo cấp Thư viện thì lấy bản thảo của Thư viện. Đọc lại mỗi lần mở khung, không giữ bản cũ. Đang đọc thì hiện `loading`, gõ trước vẫn giữ chữ.
- **«Viết tiếp»** từ `ed_resume_get` cấp không gian; không có điểm thì không có dòng này. Dòng ghi «Viết tiếp · <nhãn Doc>», bỏ số bản và số đoạn vì lệnh chưa trả.
- **Gần đây:** Doc và lệnh đã mở trong lần mở app này, mới nhất trước, tối đa 8.
- **Mở Doc** theo Hợp đồng của P-B95: Doc đang mở thì tới khung đó, chưa mở thì vào khung Chính.
- **Tiền tố `@`, `#`** chưa có màn đích: không ghi ở dòng gợi ý; gõ thì hiện câu không có kết quả.
- **Hai phím** chỉ chạy trong Soạn thảo, chặn In của WebView2, không chạy khi hộp khác đang mở hay đang ghép chữ.
- Lỗi đọc danh sách: hiện `ErrorState` trong khung kèm Thử lại; lệnh vẫn dùng được.

## Miền hỗ trợ

- Trong miền: Truyện 3.000 Chương; Telex, VNI; cửa sổ từ 840 px.
- Ngoài miền: Truyện khác; tìm trong nội dung (Tìm kiếm); lệnh do tác giả tự đặt.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu trên cầu mẫu
- [ ] Nguồn thật, bảng nối lệnh
- [ ] Phím, focus, lỗi
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu; Chương 12 có đúng một lượt lưu trước khi mở Chương 11.
- [ ] Lưu lỗi khi mở Doc khác từ khung: ở lại, chữ còn nguyên, lỗi hiện như bấm từ Thư viện.
- [ ] Ca duyệt bảng nối: mọi mã hiện trong app thật đều có hàm; mọi mã không có hàm đều vắng.
- [ ] Bôi chữ, mở khung, chạy In đậm: đúng vùng đã bôi; Hoàn tác một lần là hết.
- [ ] Khung chỉ đọc đang có focus: lệnh ghi mờ, có lý do; lệnh bố cục vẫn chạy.
- [ ] 3.000 Chương: gõ liên tục không mất ký tự.
- [ ] Vừa đổi tên Chương rồi mở Mở nhanh: thấy tên mới.
- [ ] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** Ctrl+P trong app Windows không mở hộp In.

## Không làm

Đổi phím; hồ sơ và thẻ Wiki; nút Bảng lệnh ở đầu vùng viết.

## Bàn giao
