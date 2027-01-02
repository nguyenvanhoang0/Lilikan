# P-E46 · Đưa một ý tưởng vào hồ sơ Wiki từ màn Ý tưởng

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Ý tưởng, trang hồ sơ.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 6, 7 (TL 29/12). TL sửa 1/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0330.md). TL sửa 2/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0830.md).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K54](P-K54-hoan-tac-dung-nhu-cu-o-loi.md) ca 7, [P-K50](P-K50-go-luot-dua-y-vao-wiki.md), [P-T23](P-T23-thiet-ke-hop-dua-vao-wiki.md), [P-E61](P-E61-duyet-nhanh-that.md) ([P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md) đã gộp #1313) ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đã gộp #1475) ([P-E31](P-E31-noi-trang-soan-ho-so.md) đã gộp #1398); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E46`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 741–753 | 741–753 | 586 |
| 2 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 1–94 | 1–94 | 487 |
| 3 | `app/src/lib/features/idea-capture/IdeaTriage.svelte` | dòng 1–70 | 1–70 | 272 |

## Mục tiêu

Ở ý «Lá thư trong mái chèo», tác giả chọn một câu, bấm Đưa vào Wiki, chọn Ông Sáu và trường Bí mật. Ý hiện «Đã đưa vào Wiki · Ông Sáu»; bấm vào mở đúng hồ sơ và mục.

## Phạm vi sửa

`app/src/lib/features/ideas/`, `features/idea-capture/`, `features/wiki-browse/` (nơi hiện nguồn), `app/src/lib/bridge/`, `app/tests/`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Theo thiết kế của [P-T23](P-T23-thiet-ke-hop-dua-vao-wiki.md), lệnh của [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md). Giá trị trường đã đổi: nêu giá trị mới, giữ lựa chọn khác, cho chọn lại.
- **Trường đang có giá trị:** làm theo bảng kiểu trường ở [P-T23](P-T23-thiet-ke-hop-dua-vao-wiki.md); mỗi kiểu một ca, và một ca «chọn Thay ở Bí mật: hộp hiện trọn chữ sắp mất».
- **Gỡ lượt đưa nhầm** bằng lệnh của [P-K50](P-K50-go-luot-dua-y-vao-wiki.md), nút ở danh sách nguồn của hồ sơ.
- **Lưu ý xong mới mở hộp;** lưu lỗi thì dừng, giữ chữ. Vùng chọn gửi theo vị trí ký tự trong nội dung ý, đúng dạng [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) nhận.
- Ô nội dung là `textarea`, không tô được chữ: câu đã đưa vào hiện thành dòng trích dưới ô, kèm tên hồ sơ.
- Hai lối vào: ⋯ ở trang đọc của trang Ý tưởng, và ý cạnh bản văn (màn Duyệt nhanh riêng đã bỏ, P-E61). Đang chấm mà mở hộp thì G, S, A là chữ thường; đóng hộp thì vẫn ở đúng ý đó: một ca. Xong thì thông báo kèm «Mở hồ sơ», không có Hoàn tác.
- Hồ sơ trùng tên: gợi ý trước khi tạo.
- Nguồn mất chỗ vẫn mở được ý.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** mọi hoàn tác của lượt đưa vào (09, M2 §2).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Gõ thêm rồi bấm Đưa vào Wiki ngay; câu có emoji; vùng chọn qua hai đoạn: hồ sơ nhận đúng câu.
- [ ] Đi hết Mục tiêu qua lệnh thật, bằng chuột và bàn phím.
- [ ] Thử lại sau lỗi: không tạo hai hồ sơ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Gợi ý trường tự động.

## Bàn giao

Điền trước khi mở PR.
