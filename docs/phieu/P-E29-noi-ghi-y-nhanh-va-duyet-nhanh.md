# P-E29 · Ghi ý nhanh, Duyệt nhanh và Ý tưởng cạnh bản văn trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, trang Ý tưởng.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E06](P-E06-noi-dung-va-the-y-tuong.md), [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) ([P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md), [P-B46](P-B46-noi-trang-y-tuong.md) đã gộp); **Mở khóa** —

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

Đang viết Chương 12, tác giả ghi nhanh «Ông Sáu còn giữ một lá thư nữa», con trỏ về đúng chỗ đang gõ. Tối đến, mở Duyệt nhanh, đi qua mười ý bằng phím, gắn thẻ hai ý, lưu trữ một ý.

## Phạm vi sửa

`app/src/lib/features/idea-capture/`, chỗ gắn cột ở `features/tool-rail/`, `app/src/lib/bridge/`, `app/tests/idea-capture.spec.js`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Dùng lệnh `idea_*` đã có: tạo, sửa, thẻ, nơi dùng, lưu trữ. Ý ghi khi đang ở một Chương thì kèm nơi dùng «Tham khảo» theo [P-E06](P-E06-noi-dung-va-the-y-tuong.md), bỏ được trước khi lưu.
- Lưu lỗi: chữ vừa gõ còn nguyên trong ô, có Thử lại. Đóng ô khi còn chữ thì hỏi.
- Duyệt nhanh giữ vị trí khi một ý bị đổi ở nơi khác; hết hàng thì nói đã xong bao nhiêu.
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
- [ ] M1 tắt: không có lối vào nào.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đưa ý vào Wiki ([P-E46](P-E46-dua-y-vao-wiki-tren-man.md)); chép ý sang Truyện khác.

## Bàn giao

Điền trước khi mở PR.
