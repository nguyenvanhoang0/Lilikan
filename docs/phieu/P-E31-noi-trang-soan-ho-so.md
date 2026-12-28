# P-E31 · Trang soạn hồ sơ Wiki: mục, trường và phần viết trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** trang hồ sơ Wiki.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 1, 12. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa tiếp theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 2, 3.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md), [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md), [P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) ([P-B66](P-B66-wiki-tao-va-soan-ho-so.md), [P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E31`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/wiki-edit/ProfileEditor.svelte` | dòng 1–110 | 1–110 | 416 |
| 2 | `app/src/lib/features/wiki-edit/SectionCard.svelte` | dòng 1–60 | 1–60 | 198 |
| 3 | `app/src/lib/features/wiki-edit/leave-guard.ts` | dòng 1–32 | 1–32 | 183 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 100–109 | 100–109 | 374 |
| 5 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 1–90 | 1–90 | 1.010 |

## Mục tiêu

Tác giả mở hồ sơ Ông Sáu, thêm mục nhỏ «Bí mật», điền Nghề nghiệp, viết hai đoạn ở mục Tổng quan, thêm trường tự đặt «Tên con đò». Đóng app mở lại đủ cả.

## Phạm vi sửa

`app/src/lib/features/wiki-edit/`, `features/wiki-browse/` (lối vào), `app/src/lib/bridge/`, `app/tests/wiki-edit.spec.js`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Lệnh: `wiki_section_*`, `wiki_attribute_set`, `wiki_definition_*`, `wiki_option_list` ([P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md)). ID trường lấy từ lõi, không từ `sample.ts`.
- Bài viết của mục: mỗi mục một Doc ([P-K07](P-K07-bai-viet-cua-muc-wiki.md), A15 §4), mở bằng `DocEditor` và đường lưu có sẵn, không lưu riêng. Cả cửa sổ chỉ có một quyền sửa: chỉ mục đang có con trỏ là sửa được, các mục khác chỉ đọc; sang mục khác thì lưu xong mới chuyển quyền, theo thứ tự ở Bất biến 2 của P-B95, kể cả khi Chương đang mở ở Soạn thảo. Tạo Doc khi con trỏ vào ô trống, giữ chữ trong ô tới khi Doc mở xong; rời đi mà chưa gõ thì để Doc rỗng, lần sau dùng lại.
- Trường lưu từng cái khi rời ô; lỗi hiện dưới ô, giữ chữ vừa gõ.
- Rời trang khi còn chữ chưa lưu: `leave-guard` hỏi một lần.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; hồ sơ 18 mục, 40 trường.
- **Ngoài miền:** trường theo mốc ([P-E44](P-E44-noi-wiki-x-timeline.md)); ảnh trong mục.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu; ẩn mục rồi hiện lại còn dữ liệu.
- [ ] Gõ Telex chữ đầu ở mục trống khi lệnh tạo chậm hoặc lỗi: còn đủ chữ. Sang mục khác khi đang gõ: hai bài đủ chữ.
- [ ] Lưu một trường lỗi không làm mất trường khác.
- [ ] Hai khung trong một cửa sổ cùng mở một hồ sơ: một khung sửa, khung kia chỉ đọc phần viết.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Gợi ý trường từ bản văn; đổi tên, bí danh ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md)).

## Bàn giao

Điền trước khi mở PR.
