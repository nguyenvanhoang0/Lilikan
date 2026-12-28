# P-E33 · Lưu trữ Chương, bản thảo và cả Quyển từ trang Truyện

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, trang Lưu trữ.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 5. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa tiếp theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 6, 7.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A83](P-A83-xem-truoc-khi-luu-tru.md), [P-E11](P-E11-gom-chuong-va-nhan-chuong.md), [P-E20](P-E20-noi-trang-luu-tru.md) ([P-A74](P-A74-lenh-luu-tru-va-khoi-phuc.md), [P-B80](P-B80-luu-tru-xoa-khoi-phuc.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E33`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/archive/ArchiveDialog.svelte` | dòng 1–60 | 1–60 | 265 |
| 2 | `app/src/lib/features/archive/chapter-command.ts` | dòng 1–3 | 1–3 | 28 |
| 3 | `app/src/lib/features/archive/undo-toast.ts` | dòng 1–15 | 1–15 | 97 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 32–34 | 32–34 | 86 |
| 5 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 9–41 | 9–41 | 219 |
| 6 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 72–86 | 72–86 | 194 |

## Mục tiêu

Ở trang Truyện, tác giả bấm ⋯ của Chương 12 › Lưu trữ. Hộp nêu 2 bản thảo, 3 ghi chú đi cùng. Chương rời danh sách, Chương 13 thành 12, thông báo có Hoàn tác và «Xem trong Lưu trữ».

## Phạm vi sửa

`app/src/lib/features/archive/`, `features/structure/` và `features/library/` (mục menu), `app/src/lib/bridge/`, `app/tests/`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Lệnh `vault_archive` cho Chương, bản thảo; Quyển qua `lib_volume_delete` với lựa chọn đã chốt 24/12: bản thảo đi theo Quyển.
- Chương đang mở ở Soạn thảo: lưu chữ đang chờ trước, rồi khung đó đóng hoặc sang chỉ đọc theo luật của [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md); lưu lỗi thì không lưu trữ.
- `extra` sai: lưu trữ ngay, có Hoàn tác. Đúng: mở hộp, nhãn «Bản thảo cấu thành Chương». Quyển có `outcome` là `delete_empty`: câu và nút nói rõ là xóa hẳn, không có «Xem trong Lưu trữ», Hoàn tác bằng `lib_volume_delete_undo`.
- Số ở hộp đọc từ `vault_archive_preview` ([P-A83](P-A83-xem-truoc-khi-luu-tru.md)). Quyển có bản thảo đang mở: lưu chữ đang chờ của mọi khung thuộc Quyển trước, lỗi thì không gửi lệnh.
- Hủy ở hộp Lưu trữ mở từ hộp Xóa thì đóng hẳn (chốt 25/12).
- Hoàn tác trả đúng vị trí cũ; Chương khác đã đổi chỗ thì theo lõi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Truyện 3.000 Chương.
- **Ngoài miền:** xóa vĩnh viễn; lưu trữ nhiều Chương một lượt.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu; đang gõ dở ở Chương đó: không mất chữ.
- [ ] Số ở hộp bằng số ở trang Lưu trữ sau đó.
- [ ] Hoàn tác sau khi đã dời Chương khác.
- [ ] Lưu trữ Chương cuối cùng của Truyện: trang hiện trạng thái trống.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Xóa vĩnh viễn (chờ chủ dự án chốt).

## Bàn giao

Điền trước khi mở PR.
