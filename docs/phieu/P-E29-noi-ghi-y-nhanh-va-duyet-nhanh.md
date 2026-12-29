# P-E29 · Ghi ý nhanh, Duyệt nhanh và Ý tưởng cạnh bản văn trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, trang Ý tưởng.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 2. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa tiếp theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 8, 9, 13. [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0930.md), mục 4.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B48](P-B48-noi-timeline-canh.md) (gắn ray công cụ vào Soạn thảo thật), [P-E52](P-E52-lenh-tauri-duyet-nhanh.md) ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md), [P-B46](P-B46-noi-trang-y-tuong.md) đã gộp) ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp #1042); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E29`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/idea-capture/QuickIdea.svelte` | dòng 1–60 | 1–60 | 237 |
| 2 | `app/src/lib/features/idea-capture/IdeaTriage.svelte` | dòng 1–70 | 1–70 | 272 |
| 3 | `app/src/lib/features/idea-capture/ideas.ts` | dòng 1–60 | 1–60 | 264 |
| 4 | `docs/thiet-ke/van-ban/M03b-Duyet-nhanh.md` | dòng 1–24 | 1–24 | 139 |
| 5 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 72–88 | 72–88 | 530 |

## Mục tiêu

Đang viết Chương 12, tác giả ghi nhanh «Ông Sáu còn giữ một lá thư nữa», con trỏ về đúng chỗ đang gõ. Tối đến, mở Duyệt nhanh mười ý, chấm ba thẻ bằng phím: giữ hai, lưu trữ một; hoàn tác rồi chấm lại thẻ 3. Dừng ở thẻ 4, đóng app, mở lại thì tiếp từ thẻ 4.

## Phạm vi sửa

`app/src/lib/features/idea-capture/`, chỗ gắn cột ở `features/tool-rail/`, `app/src/lib/bridge/`, `app/tests/idea-capture.spec.js`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Dùng lệnh `idea_*` đã có: tạo, sửa, thẻ, nơi dùng, lưu trữ. Ý ghi khi đang ở một Chương thì kèm nơi dùng «Tham khảo» theo [P-E06](P-E06-noi-dung-va-the-y-tuong.md), bỏ được trước khi lưu.
- Lưu lỗi: chữ vừa gõ còn nguyên trong ô, có Thử lại. Đóng ô khi còn chữ thì hỏi.
- Duyệt nhanh dùng `idea_review_*` của [P-E52](P-E52-lenh-tauri-duyet-nhanh.md), không ghép bằng `idea_lifecycle_set`; gắn thẻ làm ở «Mở ý đầy đủ». «Dừng và lưu vị trí», rời màn, đóng app: **không gọi lệnh nào**. Bắt đầu lại: `idea_review_begin`, lượt cũ tự bị thay. Chỉ gọi `idea_review_close` khi rời màn lúc đã hết thẻ. `idea.review` tắt: ẩn lối vào Duyệt nhanh, Ghi ý nhanh vẫn chạy; đang duyệt mà tắt thì vẫn hoàn tác được. Giữ vị trí khi một ý bị đổi ở nơi khác; hết hàng thì nói đã xong bao nhiêu.
- «Mở ý đầy đủ» mở trang Ý tưởng của [P-B46](P-B46-noi-trang-y-tuong.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 1.000 ý.
- **Ngoài miền:** ghi ý khi app thu nhỏ (phím tắt toàn hệ thống).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu chỉ bằng bàn phím.
- [ ] Ghi ý khi lõi lỗi: không mất chữ, không tạo hai ý khi Thử lại.
- [ ] Bấm «Dừng và lưu vị trí» rồi mở lại: đúng thẻ, còn hoàn tác được.
- [ ] M1 tắt: không có lối vào nào. Chỉ `idea.review` tắt: còn Ghi ý nhanh, không có Duyệt nhanh.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đưa ý vào Wiki ([P-E46](P-E46-dua-y-vao-wiki-tren-man.md)); chép ý sang Truyện khác.

## Bàn giao

Điền trước khi mở PR.
