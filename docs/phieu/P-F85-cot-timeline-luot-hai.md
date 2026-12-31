# P-F85 · Cột Timeline trong Soạn thảo: đọc lỗi vẫn có lối về, bấm lại không trúng nút khác

- **Tạo lúc** 2026-12-31 08:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Timeline.
- **Bản sửa của** Không có. [Đối chiếu giao diện 31/12 8:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0810-cot-cong-cu.md), HD-323 đến HD-326, HD-328, HD-330. TL sửa 31/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0930.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F85`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/scene-forms/ChapterScenes.svelte` | dòng 420–480 | 420–480 | 137 |
| 2 | `app/src/lib/features/scene-forms/ScenePanel.svelte` | dòng 80–240 | 80–240 | 504 |
| 3 | `app/src/lib/features/scene-forms/SceneEntry.svelte` | dòng 190–225 | 190–225 | 58 |
| 4 | `app/src/lib/features/tool-rail/ToolRail.svelte` | dòng 90–125 | 90–125 | 130 |

## Mục tiêu

Đang viết Chương 2, xem cột của Chương 1 mà lượt đọc lỗi: đầu cột vẫn có ‹ ›, «Về chương đang viết», và câu lỗi nói là của Chương 1. Bấm đúp một cảnh: bật rồi tắt tô ngay tại chỗ, không trúng «Tạo cảnh từ các đoạn này».

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Đọc Chương khác lỗi: cả đầu cột bị thẻ lỗi thay, focus về `body` (HD-323) | hàng ‹ ›, «Đang xem cột…», nút về ở trên thẻ lỗi; câu nêu tên Chương; focus ở nút vừa bấm |
| 1b | Chương đang xem ở Lưu trữ; Chương đã xóa | cũng giữ đầu cột và nút về |
| 2 | Thanh «Đang tô…» đẩy danh sách xuống 40 px; bấm lần hai trúng nút khác (HD-324) | danh sách không xê dịch: thanh nằm ở **chỗ chừa sẵn** ở đáy cột, chưa tô thì để trống, nên vùng cuộn không đổi cỡ; luôn thấy «Bỏ tô». Đổi hàng 10 của P-F14 |
| 3 | Bấm cảnh trong cửa sổ lớn: cửa sổ đóng, focus về `body` (HD-325) | focus về thẻ của cảnh đó ở cột |
| 4 | «0 cảnh» lúc đang tải; «Timeline này chưa có cảnh» khi chỉ Chương này chưa có (HD-326) | đang tải chỉ hiện tên Chương và số đoạn; «Chương này chưa có cảnh.» |
| 5 | Kho chỉ đọc: câu báo hiện hai lần cách nhau 112 px, ở cột Timeline, Ý tưởng, Phiên bản (HD-328) | trang đã có dải thì cột và cửa sổ lớn không lặp |
| 6 | Viền đứt của cảnh dự kiến 1,28 : 1 (HD-330) | `--color-control-line`, từ 3 : 1 ở sáu chủ đề |

## Phạm vi sửa

`app/src/lib/features/scene-forms/`, `app/src/lib/features/tool-rail/`, `app/src/lib/features/ideas/`, `app/src/lib/features/versions/` (chỉ câu chỉ đọc), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Ca 2 thử bằng bấm đúp ở nửa trên của thẻ, ở thẻ cuối sát đáy, và bỏ tô khi đang cuộn hết cỡ.
- Ca 6: A0 vẽ viền bằng `--line`: ghi Chỗ lệch.
- [P-F67](P-F67-can-xu-ly-mo-dung-cho.md) sửa dòng «Cần gắn lại» ở cùng thẻ: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** vị trí ray và cột.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi nội dung thẻ cảnh.

## Bàn giao

Điền trước khi mở PR.
