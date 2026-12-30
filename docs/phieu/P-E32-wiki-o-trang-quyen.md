# P-E32 · Wiki ở trang Quyển và chọn Quyển khi tạo hồ sơ

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** trang Quyển, danh sách hồ sơ.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 4 (TL 29/12).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B65](P-B65-wiki-danh-sach-va-trang-ho-so.md) đã gộp) ([P-M87](P-M87-ho-so-wiki-theo-quyen.md) đã gộp #1197) ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã gộp #1249); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E32`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M87-ho-so-wiki-theo-quyen.md` | dòng 28–60 | 28–60 | 493 |
| 2 | `app/src/lib/features/wiki-browse/WikiBrowse.svelte` | dòng 1–89 | 1–89 | 321 |
| 3 | `app/src/lib/features/library/VolumePage.svelte` | dòng 1–69 | 1–69 | 393 |
| 4 | `docs/thiet-ke/van-ban/B3-Chi-tiet-quyen.md` | dòng 1–37 | 1–37 | 169 |

## Mục tiêu

Ở trang Quyển 2, tác giả mở Wiki và thấy hồ sơ của Quyển 2 cùng hồ sơ chung của Truyện, có nhãn nguồn. Tạo hồ sơ «Người gác đèn» ở Quyển 2; danh sách của Quyển 1 không có hồ sơ đó.

## Phạm vi sửa

`app/src/lib/features/wiki-browse/` (danh sách, ô chọn Quyển ở trang `wiki-new` của [P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md)), `features/library/VolumePage.svelte` (một lối vào), `app/src/lib/bridge/`, `app/tests/`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Danh sách theo Quyển và nhãn nguồn theo đúng hợp đồng của [P-M87](P-M87-ho-so-wiki-theo-quyen.md); không tự lọc ở giao diện.
- Ô chọn Quyển mặc định theo nơi mở. ⋯ của hồ sơ có «Đổi Quyển…» gọi `wiki_profile_volume_set`; Hoàn tác bằng `previous_volume_id` mà lệnh trả.
- Quyển tắt Wiki: ẩn lối vào ở trang Quyển, không cho chọn Quyển đó; lõi trả `module.off` thì báo.
- Quyển vào Lưu trữ: hồ sơ của nó theo luật của [P-M87](P-M87-ho-so-wiki-theo-quyen.md), câu báo nêu rõ.
- Gửi lại `wiki_profile_volume_set` trả `previous_volume_id` là chỗ **mới**: màn tự giữ chỗ cũ, nếu không nút Hoàn tác sau lượt gửi lại không làm gì (duyệt [#1197](https://github.com/nguyenvanhoang0/Lilikan/pull/1197)).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 300 hồ sơ, 10 Quyển.
- **Ngoài miền:** quyền xem theo Quyển.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đổi Quyển rồi Hoàn tác. Quyển 2 tắt Wiki: không có lối vào, không chọn được.
- [ ] Đi hết Mục tiêu qua lệnh thật.
- [ ] Mở từ trang Truyện: thấy đủ hồ sơ mọi Quyển, có nhãn.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đặt Ý tưởng theo Quyển.

## Bàn giao

Điền trước khi mở PR.
