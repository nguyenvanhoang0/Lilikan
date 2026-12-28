# P-E46 · Đưa một ý tưởng vào hồ sơ Wiki từ màn Ý tưởng

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Ý tưởng, Duyệt nhanh, trang hồ sơ.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md), [P-T23](P-T23-thiet-ke-hop-dua-vao-wiki.md), [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md), [P-E31](P-E31-noi-trang-soan-ho-so.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E46`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 741–753 | 741–753 | 569 |
| 2 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 1–90 | 1–90 | 366 |
| 3 | `app/src/lib/features/idea-capture/IdeaTriage.svelte` | dòng 1–70 | 1–70 | 272 |

## Mục tiêu

Ở ý «Lá thư trong mái chèo», tác giả chọn một câu, bấm Đưa vào Wiki, chọn Ông Sáu và trường Bí mật. Ý hiện «Đã đưa vào Wiki · Ông Sáu»; bấm vào mở đúng hồ sơ và mục.

## Phạm vi sửa

`app/src/lib/features/ideas/`, `features/idea-capture/`, `features/wiki-browse/` (nơi hiện nguồn), `app/src/lib/bridge/`, `app/tests/`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Theo thiết kế của [P-T23](P-T23-thiet-ke-hop-dua-vao-wiki.md), lệnh của [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md). Giá trị trường đã đổi: nêu giá trị mới, giữ lựa chọn khác, cho chọn lại.
- Hồ sơ trùng tên: gợi ý trước khi tạo.
- Nguồn mất chỗ vẫn mở được ý.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** hoàn tác cả lượt sau khi đã sửa hồ sơ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu qua lệnh thật, bằng chuột và bàn phím.
- [ ] Thử lại sau lỗi: không tạo hai hồ sơ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Gợi ý trường tự động.

## Bàn giao

Điền trước khi mở PR.
