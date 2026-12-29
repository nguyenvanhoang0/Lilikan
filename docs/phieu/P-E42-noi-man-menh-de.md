# P-E42 · Màn Mệnh đề trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** tab Mệnh đề, Soạn thảo.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Hoàn tác và bộ lọc sửa 29/12 theo mô phỏng [#1080](https://github.com/nguyenvanhoang0/Lilikan/pull/1080). TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 5, 6. Hai câu cuối theo mô phỏng [#1090](https://github.com/nguyenvanhoang0/Lilikan/pull/1090). Hai mục Nên sửa còn lại của [#1050](https://github.com/nguyenvanhoang0/Lilikan/pull/1050) (TL 29/12 08:15). TL sửa theo mô phỏng [#1172](https://github.com/nguyenvanhoang0/Lilikan/pull/1172) 29/12.

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1172 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B48](P-B48-noi-timeline-canh.md) (ngữ cảnh Soạn thảo), [P-E20](P-E20-noi-trang-luu-tru.md) (nút Khôi phục ở trang Lưu trữ), [P-E65](P-E65-lenh-danh-sach-canh-theo-thu-tu-ke.md), [P-E41](P-E41-lenh-tauri-menh-de.md), [P-E50](P-E50-diem-ket-thuc-menh-de.md) ([P-E21](P-E21-man-menh-de.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E42`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-E21-man-menh-de.md` | dòng 31–75 | 31–75 | 1.152 |
| 2 | `docs/thiet-ke/van-ban/A8-Menh-de.md` | dòng 42–75 | 42–75 | 360 |
| 3 | `app/src/lib/features/propositions/propositions.ts` | dòng 79–164 | 79–164 | 305 |
| 4 | `app/src/lib/features/propositions/propositions.ts` | dòng 356–417 | 356–417 | 227 |
| 5 | `app/src/lib/features/propositions/PropositionRow.svelte` | dòng 33–60 | 33–60 | 112 |
| 6 | `app/src/lib/features/propositions/PropositionsTab.svelte` | dòng 24–41 | 24–41 | 104 |
| 7 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 540–560 | 540–560 | 56 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/turn_types.rs` | dòng 171–188 | 171–188 | 76 |

## Mục tiêu

Như Mục tiêu của [P-E21](P-E21-man-menh-de.md) trên kho thật. Đang viết cảnh 20.4, bấm Thêm mệnh đề: cảnh bắt đầu là 20.4.

## Phạm vi sửa

`app/src/lib/features/propositions/`, `features/studio-tabs/StudioTabs.svelte`, `app/src/app/StudioPage.svelte` (tab thật đầu tiên, nay truyền tham số rỗng), `features/archive/` (nút Khôi phục), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md); bản mẫu đổi ID có đuôi `-sample`, giữ bộ thử trên dữ liệu mẫu. Giữ cách hiện; các hàm ghi đổi sang chờ lõi trả lời, hộp ở lại khi lỗi.
- **Lấy Truyện, Chương, cảnh từ ngữ cảnh Soạn thảo** của P-B48; bản thảo độc lập hiện câu trống. Danh sách cảnh đọc `tl_narrative_list` ([P-E65](P-E65-lenh-danh-sach-canh-theo-thu-tu-ke.md)). Timeline tắt, hoặc Chương chưa chia cảnh: ghi theo Chương.
- **Danh sách nhận hàng tóm tắt** của `prop_list` (số lượt, Chương đầu, cuối, người); dấu từng người và số người tin sai đọc bằng `prop_table_get` chỉ cho hàng đang hiện, nạp theo lô. Trang một mệnh đề mới đọc lượt, bảng, điểm đóng. Lọc người và khoảng Chương ở màn, trên dữ liệu `prop_list` trả; bộ lọc `chapter` của lõi chỉ xét Chương bắt đầu nên không dùng. Dải «đáp án xung đột» chưa có nguồn: không hiện, ghi Chỗ lệch. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Bỏ bảng tính sẵn: bảng, gợi ý đóng đọc từ lõi sau mỗi lượt ghi. Giữ hàng, cột đang chọn và chỗ cuộn.
- Bật tắt lượt được ở mọi lượt, qua `prop_turn_hidden_set`.
- **Hoàn tác đúng một thao tác,** thao tác mới thay thông báo cũ:

| Việc | Hoàn tác bằng |
|---|---|
| Thêm lượt; xóa lượt | `prop_turn_remove`; tạo lại cùng nội dung |
| Tạo mệnh đề | `prop_archive` |
| Đổi đáp án cuối | `prop_answer_final_set` với tập cũ |
| Ẩn, hiện, sửa lượt | đặt lại giá trị cũ |
| Đóng, mở, giữ đóng | `prop_closing_restore`, giữ trạng thái đọc được trước thao tác, theo P-E41 |
- Hai vai «biết đúng», «tin sai» của câu lọc cần [P-K10](P-K10-loc-menh-de-theo-nguoi-biet.md): chưa có thì ẩn hai lựa chọn đó.
- Câu «giả vờ, trong lòng không đổi» (`causeText` ở `labels.ts`) chỉ dùng khi lượt là **giả vờ**: người giả vờ rồi thấy bằng chứng thì điều hiện ra đổi mà điều tin không đổi, nay lượt bằng chứng cũng bị ghi câu đó (duyệt PR #1050).
- Đáp án trùng tên khác hoa thường: [P-E50](P-E50-diem-ket-thuc-menh-de.md) đã nhận.
- **Hộp Thêm mệnh đề không chọn sẵn ai:** chưa có chỗ nào để tác giả ghi ai có mặt ở cảnh. Làm sau khi có phiếu «Có mặt, được nhắc ở cảnh» (TL 29/12).
- **Trùng câu hỏi:** mọi `conflict.state` của M6 đều mang một ID ở `detail`. Chỉ mở mệnh đề ở `detail` khi ID đó khác `op_id` và khác ID lượt vừa gửi.
- Mệnh đề ở trang Lưu trữ có nút Khôi phục, gọi `prop_restore` (`vault_restore` không nhận loại này).
- Lượt mất cảnh hiện ở dải riêng, gắn lại hoặc ẩn.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 1.000 mệnh đề.
- **Ngoài miền:** như [P-E21](P-E21-man-menh-de.md).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Hai Truyện, mở tab ở Truyện thứ hai: đọc đúng Truyện. Bấm nhanh hai công tắc lượt: bảng theo lần cuối.
- [ ] 1.000 mệnh đề: mở danh sách chỉ đọc bảng của hàng đang hiện.
- [ ] Tạo mệnh đề mất phản hồi, Thử lại: một mệnh đề. Mệnh đề tắt: vẫn đọc được.
- [ ] Thêm một lượt, tắt lượt 7, bấm Hoàn tác của lượt thêm: lượt 7 vẫn tắt.
- [ ] Lưu trữ Chương chứa chỗ đóng: dải cần mở lại hiện «Chọn chỗ đóng khác»; chọn xong dải mất.
- [ ] Đi hết Mục tiêu qua lệnh thật.
- [ ] Dời Chương ở màn khác rồi quay lại: cột theo thứ tự mới.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Ô Mệnh đề ở cột công cụ Soạn thảo.

## Bàn giao

Điền trước khi mở PR.
