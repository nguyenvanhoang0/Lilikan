# P-E61 · Duyệt nhanh ý tưởng trên kho thật

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1161](https://github.com/nguyenvanhoang0/Lilikan/pull/1161). TL sửa 30/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2130.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-T25](P-T25-danh-sach-va-trang-doc.md), [P-F73](P-F73-khung-danh-sach-va-trang-doc.md) ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) #1042, [P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md), [P-B46](P-B46-noi-trang-y-tuong.md) đã gộp) ([P-E52](P-E52-lenh-tauri-duyet-nhanh.md) đã gộp #1138); **Mở khóa** [P-E46](P-E46-dua-y-vao-wiki-tren-man.md)
- **Tạm giữ** (chủ dự án 29/12 21:23): chờ [P-T25](P-T25-danh-sach-va-trang-doc.md) áp kiểu danh sách mới. TL viết lại phần danh sách theo bảng mới rồi mới mở.

## Mục lục đọc

**5 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E61`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/idea-capture/IdeaTriage.svelte` | dòng 1–165 | 1–165 | 474 |
| 2 | `app/src/lib/features/idea-capture/ideas.ts` | dòng 1–60 | 1–60 | 264 |
| 3 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 20–90 | 20–90 | 303 |
| 4 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 147–176 | 147–176 | 131 |
| 5 | `docs/phieu/P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md` | dòng 44–56 | 44–56 | 384 |

## Mục tiêu

Tối đến, ở trang Ý tưởng tác giả bấm «Duyệt nhanh» với bộ lọc đang có, mười ý. Chấm ba thẻ bằng phím: giữ hai, lưu trữ một; hoàn tác rồi chấm lại thẻ 3. Dừng ở thẻ 4, đóng app, mở lại thì tiếp từ thẻ 4.

## Phạm vi sửa

`app/src/lib/features/idea-capture/` (phần Duyệt nhanh), `app/src/lib/features/ideas/` (nút «Duyệt nhanh», mở thẳng một ý bằng địa chỉ), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`. Không sửa lõi.

## Hợp đồng

- Đăng ký màn `idea-triage` ở `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md); bản mẫu đổi ID có đuôi `-sample`. Giữ cách hiện; các hàm ghi đổi sang trả kết quả sau, nút khóa khi đang chờ.
- **Thứ tự lệnh** của [P-E52](P-E52-lenh-tauri-duyet-nhanh.md): `idea_review_open` → hỏi Tiếp tục hay Bắt đầu lại (chưa chấm thẻ nào thì không hỏi) → `idea_review_next` → chấm → `next`. Sau `open` phải `next` mới chấm. Kho chỉ đọc thì chỉ `open`.
- «Dừng và lưu vị trí», rời màn, đóng app: **không gọi lệnh nào**. Bắt đầu lại: `idea_review_begin`. Chỉ gọi `idea_review_close` khi rời màn lúc đã hết thẻ. **Chỉ mục đang cập nhật khác hết thẻ:** nêu câu riêng, không `close`.
- Gửi lại một lượt ghi phải xong trước khi gọi lệnh ghi khác của cùng lượt duyệt, kể cả `next`.
- **Tên thẻ khi ý không có tiêu đề:** dòng đầu của nội dung. Câu từ chối hoàn tác chỉ có `last_step.title`: trống thì đọc thêm `idea_get`.
- **Nơi dùng trên thẻ:** gọi `idea_use_list` cho thẻ đang hiện; thẻ hiện trước, dòng nơi dùng tới sau.
- Lượt mới lấy từ trang Ý tưởng **phạm vi và vòng đời**; thẻ và chữ tìm chưa mang theo (Chỗ lệch).
- `idea.review` tắt: ẩn lối vào; đang duyệt mà tắt thì vẫn hoàn tác được. `idea.quick` tắt mà `idea.review` bật: vẫn duyệt, nút và phím Lưu trữ mờ kèm lý do.
- «Mở ý đầy đủ»: trang Ý tưởng nhận `?id=<ID>` và mở đúng ý; Quay lại về đúng thẻ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; 1.000 ý.
- **Ngoài miền:** gắn thẻ ngay trên thẻ duyệt; duyệt cạnh bản văn.

## Việc thêm khi viết lại

- Tính năng duyệt ý tắt thì ẩn cả ô «Vòng đời» lẫn câu báo, không để một ô mờ ở mọi ý (MD-29, [đối chiếu 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2112-y-tuong.md)). Truyện mới bật sẵn tính năng này (chủ dự án chốt 29/12 22:00, Phần 2 của [P-F11](P-F11-ghi-y-khong-mat-chu.md)); mục này vẫn cần cho Truyện mà tác giả đã tắt.
- Theo [đối chiếu 7:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0710-ghi-duyet-y.md): chấm lỗi thì thẻ ở nguyên, câu báo và «Thử lại» (cùng `op_id`) hiện ngay ở thẻ, focus ở lại thẻ (HD-141); viền bốn nút chấm dùng `--color-control-line` (HD-143); «Thử lại» xong focus về thẻ (HD-144); duyệt ý của Truyện thì đường dẫn ghi tên Truyện (HD-145).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu chỉ bằng bàn phím, qua lệnh thật.
- [ ] Thẻ đang dừng bị xóa ở nơi khác, mở lại rồi bấm Giữ; bấm Giữ hai lần nhanh: chỉ một thẻ được chấm.
- [ ] Hoàn tác hết hạn chờ rồi gửi lại: lùi đúng một bước. Chỉ mục đang cập nhật: không mất vị trí.
- [ ] Ý không tiêu đề ở thẻ và ở câu từ chối hoàn tác đều có tên.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Ghi ý nhanh, bảng cạnh bản văn ([P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md)).

## Bàn giao

Điền trước khi mở PR.
