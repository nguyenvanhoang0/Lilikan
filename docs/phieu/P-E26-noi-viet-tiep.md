# P-E26 · Viết tiếp và thanh trạng thái trong Soạn thảo thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** mở app, Thư viện, thanh trạng thái Soạn thảo.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Thanh trạng thái tách hai mục theo chủ dự án chốt 29/12 08:09. TL soát và mở 29/12 08:45: phiếu trước đã gộp, số dòng tính lại; chưa mô phỏng.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md), [P-E07](P-E07-noi-muc-tieu-viet.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E26`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/resume/resume.ts` | dòng 1–80 | 1–80 | 349 |
| 2 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 1–60 | 1–60 | 214 |
| 3 | `src-tauri/src/editor.rs` | dòng 195–287 | 195–287 | 350 |
| 4 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 121–143 | 121–143 | 221 |
| 5 | `docs/hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md` | dòng 139–140 | 139–140 | 43 |

## Mục tiêu

Tác giả gõ ở khung Chương 11, đóng app. Mở lại, thẻ Viết tiếp mở Chương 11 đúng chỗ. Nếu bản đó không còn (bộ thử dựng bằng cách sửa kho), dải báo nói rõ mất phiên bản nào và đang mở bản nào thay.

## Phạm vi sửa

`app/src/lib/features/resume/`, chỗ gắn ở Thư viện và Soạn thảo, `app/src/lib/bridge/`, `app/tests/resume.spec.js`; `features/settings-general/` chỉ để thêm mã `today_goal` vào danh sách mục (thiết lập `ui.status_items` bỏ qua mã lạ khi đọc). Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Viết tiếp theo **khung đang sửa**, không theo bản chính (chốt 28/12 08:38).
- Chọn câu: có `lost_version_id` thì là mất phiên bản, kể cả khi mở từ khung dự phòng; `notfound.object` không nói «đang ở Lưu trữ» và không có «Xem trong Lưu trữ»; không có gì để mở thì không hiện dải.
- Thanh trạng thái: số tiếng, đang lưu, chưa lưu tính **theo từng Doc**, không lấy của khung khác.
- **Hai mục riêng trên thanh trạng thái:**
  - «Độ dài chương dự kiến», mã `chapter_goal` sẵn có: phần trăm theo số tiếng của Chương, không chặn ở 100.
  - «Mục tiêu hôm nay», mã mới `today_goal`, tắt sẵn: đọc qua lệnh của [P-E07](P-E07-noi-muc-tieu-viet.md); mục tiêu ngày đã ghim của Truyện đang viết, không có thì của cả Thư viện, nhiều thì mục ghim trước. Không có mục tiêu ngày hoặc tắt M8 thì ẩn.
- Tên phiên bản đã mất: có thì hiện, không có thì dùng câu không tên riêng cho từng trường hợp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; bốn tab, tám khung.
- **Ngoài miền:** Viết tiếp giữa hai máy.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Bật cả hai mục: mỗi mục một số, đổi Truyện thì mục tiêu hôm nay đổi theo; tắt M8 thì chỉ còn độ dài Chương.
- [ ] Bốn trường hợp mở lại: đúng chỗ; mất phiên bản; Doc ở Lưu trữ; không còn gì.
- [ ] Hai khung cùng lưu, một khung lỗi: thanh trạng thái không nói «Đã lưu» cho Doc lỗi.
- [ ] Bản mẫu và bản thật cùng một bộ câu.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi cách lõi ghi điểm Viết tiếp.

## Bàn giao

Điền trước khi mở PR.
