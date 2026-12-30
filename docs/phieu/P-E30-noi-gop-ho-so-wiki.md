# P-E30 · Xem trước ảnh hưởng, gộp hồ sơ Wiki và hoàn tác trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** trang hồ sơ Wiki, Cần đối chiếu.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 4. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 5. TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 5. Loại của mục cần xem lấy từ [P-K12](P-K12-loai-cua-muc-can-xem-khi-gop.md). TL sửa 30/12 theo [đối chiếu 10:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1010-wiki-dung.md), HD-164 đến HD-169.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md), [P-M82](P-M82-gop-ho-so-chuyen-gia-tri-quan-he.md), [P-M83](P-M83-hoan-tac-gop-moi-nhat-truoc.md) đã gộp) ([P-K12](P-K12-loai-cua-muc-can-xem-khi-gop.md) đã gộp #1196) ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã gộp #1249); **Mở khóa** [P-K22](P-K22-gop-ho-so-giu-du-truong.md), [P-F64](P-F64-chon-truong-khi-gop.md)

## Mục lục đọc

**6 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E30`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/wiki-usage/WikiUsage.svelte` | dòng 1–70 | 1–70 | 277 |
| 2 | `app/src/lib/features/wiki-usage/usage.ts` | dòng 1–60 | 1–60 | 261 |
| 3 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–77 | 1–77 | 363 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 127–128 | 127–128 | 101 |
| 5 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | dòng 57–106 | 57–106 | 337 |
| 6 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 93–136 | 93–136 | 285 |

## Mục tiêu

Tác giả nhận ra «Sáu lái đò» và «Ông Sáu» là một. Hộp gộp nêu 4 quan hệ, 2 mệnh đề, 7 chỗ trong bản văn sẽ chuyển và một quan hệ thành tự trỏ. Gộp, đọc lại, rồi hoàn tác trả đủ.

## Bất biến

1. Xem trước không ghi gì. Số ở xem trước bằng số thật khi hai hồ sơ chưa đổi.
2. Từ lúc xem trước tới lúc gộp mà hai hồ sơ hoặc chỗ dùng đã đổi: `conflict.stale`, không gộp, xem trước lại. Chữ trong bài viết không tính vào dấu này; mục nào có bài thì tính.
3. Hoàn tác theo thứ tự lượt mới nhất trước ([P-M83](P-M83-hoan-tac-gop-moi-nhat-truoc.md)); lượt cũ hơn bị chặn thì nêu lượt đang chặn.
4. Mô-đun đang tắt vẫn được tính và vẫn chuyển; hộp ghi rõ công cụ đang tắt.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho rồi hoàn tác | như Mục tiêu, trả đủ |
| 2 | Thêm một quan hệ sau khi xem trước | `conflict.stale` |
| 3 | Gộp A vào B, B vào C, hoàn tác lượt đầu | nêu lượt B vào C đang chặn |
| 4 | Sửa **trường** đã chuyển sang hồ sơ đích rồi hoàn tác | `conflict.state`, không đổi gì |
| 5 | Tắt Mệnh đề, Quan hệ rồi gộp; bật lại | đã chuyển; số ở xem trước có tính |
| 6 | Gửi lại cùng `op_id` | một lượt gộp |
| 7 | Hồ sơ có 2.000 chỗ dùng | số câu SQL xem trước không tăng theo số chỗ |
| 8 | Sửa **bài viết** ở hồ sơ đích rồi hoàn tác (sau P-K09) | được, theo Bất biến 7 của P-K09 |
| 9 | Bấm Gộp khi chưa đếm xong chỗ dùng | nút mờ, không gửi lệnh |
| 10 | Mở từ «Ông lái đò» (9 chỗ dùng), chọn «Ông Sáu» (30 chỗ dùng) | mặc định giữ «Ông Sáu» (A1.2 #73: bên có nhiều trường và liên kết hơn); có «Đổi bên giữ lại», đổi xong xem trước tính lại |
| 11 | Nhãn trong hộp | ô chọn «Hồ sơ sẽ gộp với «Ông Sáu»»; dưới ô luôn có dòng «Giữ «Ông Sáu». «Ông lái đò» thành bí danh.»; nút «Gộp vào «Ông Sáu»» |
| 12 | Muốn biết hồ sơ bị gộp đang dùng ở đâu | danh sách nhóm mở được, dùng lại `PlaceGroups.svelte` của hộp Lưu trữ |
| 13 | Hai hồ sơ không có quan hệ với nhau, không cùng cảnh nào, tên không giống | hỏi lần hai, nêu đúng các lý do đó; không hiện điểm số |
| 14 | Hồ sơ đang ở Lưu trữ | không có Gộp; ⋯ chỉ còn «Khôi phục» như P-E05 |

## Phạm vi sửa

`app/src/lib/features/wiki-usage/`, `features/wiki-browse/` (lối vào), `app/src/lib/bridge/`; lõi: một hàm **chỉ đọc** xem trước và tham số dấu đã xem của hàm gộp ở `m02_wiki/` cùng điểm đếm ở mỗi mô-đun nhận hook gộp (phiếu cho phép); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`; `src-tauri/src/wiki.rs`.

## Hợp đồng

- Lệnh mới `wiki_merge_preview` (query): số chỗ chuyển theo mô-đun, danh sách mục sẽ vào Cần đối chiếu, số bài viết sẽ chuyển và số bài thành mục nhỏ ([P-K09](P-K09-gop-ho-so-co-bai-viet.md), khi đã gộp), và một **dấu trạng thái** của hai hồ sơ. `wiki_profile_merge`, `wiki_merge_undo` mới có tên trong danh mục: phiếu này làm cả kiểu `Req`, `Res`, adapter, với đủ điểm nối của M3, M6, M7. Hàm gộp của lõi nhận thêm dấu đã xem và so **trong cùng giao dịch ghi**; gửi lại cùng `op_id` trả kết quả cũ trước khi so dấu.
- Xem trước và gộp thật dùng chung luật; bộ thử so hai bên.
- **Chỉ đưa hộp Gộp và thẻ «Đang được dùng»** sang trang hồ sơ thật ở `wiki-browse/`; không chuyển cả màn mẫu, vì trang thật đã có Đổi tên và Lưu trữ (P-E05), chuyển cả thì một hồ sơ có hai trang.
- **Trường:** lõi nay để lại trường riêng của hồ sơ bị gộp. P-K22 làm phần chọn trường; P-K22 chưa gộp thì bỏ chữ «trường» khỏi câu trong hộp và nêu «3 trường ở lại hồ sơ cũ».
- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- `needs_review` mang loại (P-K12): quan hệ, mệnh đề, bậc, kỹ năng. Ghi loại và số lượng, không hiện ID.
- Hồ sơ nguồn có bài mà [P-K09](P-K09-gop-ho-so-co-bai-viet.md) chưa gộp: `wiki_merge_preview` trả lý do không gộp được, nút Gộp mờ ngay từ xem trước.
- **Đang đếm chỗ dùng thì chưa gộp được:** ở màn mẫu, `MergeDialog` vẫn sáng nút khi `seen.usage` còn trống (duyệt PR #653). Khóa nút, hiện `wiki_usage.checking`.
- Dải «đã đổi», «đang bận» nằm cuối phần cuộn nên cửa sổ thấp không thấy: đặt ngoài phần cuộn hoặc cuộn tới.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hồ sơ có 2.000 chỗ dùng.
- **Ngoài miền:** gộp ba hồ sơ một lượt; gộp khác phạm vi.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử gộp sẵn có của M2, M3, M6, M7 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi luật gộp; gợi ý hồ sơ trùng tự động.

## Bàn giao

Điền trước khi mở PR.
