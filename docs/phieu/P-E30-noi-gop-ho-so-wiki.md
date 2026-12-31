# P-E30 · Xem trước ảnh hưởng, gộp hồ sơ Wiki và hoàn tác trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** trang hồ sơ Wiki, Cần đối chiếu.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 4. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 5. TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 5. Loại của mục cần xem lấy từ [P-K12](P-K12-loai-cua-muc-can-xem-khi-gop.md). TL sửa 30/12 theo [đối chiếu 10:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1010-wiki-dung.md), HD-164 đến HD-169. TL sửa 30/12 theo mô phỏng [#1407](https://github.com/nguyenvanhoang0/Lilikan/pull/1407). TL chốt 30/12 theo mô phỏng vòng 2 [#1417](https://github.com/nguyenvanhoang0/Lilikan/pull/1417).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1417 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md), [P-M82](P-M82-gop-ho-so-chuyen-gia-tri-quan-he.md), [P-M83](P-M83-hoan-tac-gop-moi-nhat-truoc.md) đã gộp) ([P-K12](P-K12-loai-cua-muc-can-xem-khi-gop.md) đã gộp #1196) ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã gộp #1249) ([P-G32](P-G32-xem-truoc-va-gop-ho-so-lenh.md) đã gộp #1473); **Mở khóa** [P-K22](P-K22-gop-ho-so-giu-du-truong.md)

## Mục lục đọc

**9 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E30`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/wiki-usage/WikiUsage.svelte` | dòng 1–70 | 1–70 | 277 |
| 2 | `app/src/lib/features/wiki-usage/usage.ts` | dòng 1–60 | 1–60 | 261 |
| 3 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–77 | 1–77 | 489 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 135–136 | 135–136 | 63 |
| 5 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 90–133 | 90–133 | 285 |
| 6 | `docs/thiet-ke/van-ban/F7-Xoa-Quyen-gop-ho-so.md` | dòng 88–152 | 88–152 | 600 |
| 7 | `app/src/lib/features/wiki-usage/MergeDialog.svelte` | dòng 1–149 | 1–149 | 363 |
| 8 | `app/src/lib/features/wiki-browse/WikiProfileView.svelte` | dòng 1–224 | 1–224 | 917 |
| 9 | `app/src/lib/features/wiki-usage/UsageDialog.svelte` | dòng 1–167 | 1–167 | 503 |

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
| 4 | Sửa **trường trỏ tới hồ sơ khác** đã chuyển sang hồ sơ đích rồi hoàn tác | `conflict.state`, không đổi gì |
| 5 | Tắt Mệnh đề, Quan hệ rồi gộp; bật lại | đã chuyển; số ở xem trước có tính |
| 6 | Gửi lại cùng `op_id` | một lượt gộp |
| 7 | Hồ sơ có 2.000 chỗ dùng | số câu SQL xem trước không tăng theo số chỗ |
| 9 | Bấm Gộp khi chưa đếm xong chỗ dùng | nút mờ, không gửi lệnh |
| 10 | Mở từ «Ông lái đò» (9 chỗ dùng), chọn «Ông Sáu» (30 chỗ dùng) | mặc định giữ «Ông Sáu» (A1.2 #73: bên có nhiều trường và liên kết hơn); có «Đổi bên giữ lại», đổi xong xem trước tính lại |
| 11 | Nhãn trong hộp | ô chọn «Hồ sơ sẽ gộp với «Ông Sáu»»; dưới ô luôn có dòng «Giữ «Ông Sáu». «Ông lái đò» thành bí danh.»; nút «Gộp vào «Ông Sáu»» |
| 12 | Muốn biết hồ sơ bị gộp đang dùng ở đâu | danh sách nhóm mở được, dùng lại `PlaceGroups.svelte` của hộp Lưu trữ |
| 13 | Hai hồ sơ không có quan hệ với nhau và tên, bí danh không chung từ nào (so sau khi bỏ dấu) | hỏi lần hai, nêu đúng hai lý do đó; không hiện điểm số. Chưa xét «cùng cảnh»: chưa có hợp đồng đọc cho việc này (TL 31/12: phần «không có quan hệ» viết ngược với F7, sửa ở hàng 10 của [P-K22](P-K22-gop-ho-so-giu-du-truong.md)) |
| 14 | Hồ sơ đang ở Lưu trữ | không có Gộp; ⋯ chỉ còn «Khôi phục» như P-E05 |

## Phạm vi sửa

`app/src/lib/features/wiki-usage/`, `app/src/lib/features/wiki-browse/`, `app/src/lib/bridge/` (gồm `sample-commands.ts`), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Lõi và bốn lệnh ở [P-G32](P-G32-xem-truoc-va-gop-ho-so-lenh.md) (tách 30/12 theo mô phỏng #1407). Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần.
- **Chỉ đưa hộp Gộp và thẻ «Đang được dùng»** sang trang hồ sơ thật ở `wiki-browse/`. Màn mẫu giữ `register.sample.ts`, không vào bản phát hành ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md)).
- `features/` không được import nhau (RG-06): `PlaceGroups.svelte` và phần nó cần **chép** sang `wiki-browse/`, như `NoticeBand.svelte`.
- **Trường:** P-K22 chưa gộp thì bỏ chữ «trường» khỏi câu trong hộp và nêu «3 trường ở lại hồ sơ cũ».
- `needs_review` mang loại (P-K12): quan hệ, mệnh đề, bậc, kỹ năng. Ghi loại và số lượng, không hiện ID.
- Lõi trả lý do không gộp được (hồ sơ nguồn có bài mà [P-K09](P-K09-gop-ho-so-co-bai-viet.md) chưa gộp; hai loại hồ sơ khác nhau): nút Gộp mờ ngay từ xem trước, kèm lý do.
- **Đang đếm chỗ dùng thì chưa gộp được:** khóa nút khi `seen.usage` còn trống, hiện `wiki_usage.checking`.
- Hoàn tác sau khi mở lại app: trang hồ sơ giữ lại có dòng «Đã gộp «Ông lái đò» · Hoàn tác» lấy từ `wiki_merge_list`.
- Dải «đã đổi», «đang bận» đặt ngoài phần cuộn hoặc cuộn tới.
- Lượt mất phản hồi giữ `op_id` qua lúc kho bận: dùng `PendingOp` sẵn có (`wiki-browse/pending-op.ts`, hay `bridge/pending-op.ts` khi #1398 đã gộp), không sửa bản ở `ideas/`; thêm một ca.
- Ca 2, 4, 5, 6, 7: phần lõi và số câu SQL kiểm ở P-G32; phiếu này kiểm phần màn. Màn gộp nêu «1 bài sẽ nằm trong mục đang ẩn «Ngoại hình»», gộp xong có nút «Hiện mục» ([P-K09](P-K09-gop-ho-so-co-bai-viet.md) ca 12).
- Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hồ sơ có 2.000 chỗ dùng.
- **Ngoài miền:** gộp ba hồ sơ một lượt; gộp khác phạm vi.

## Tiến độ

- [x] Kế hoạch: không nộp riêng (lam-tu-dong.md mục 4)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa. Riêng ca 14 là ca hồi quy.
- [x] Bộ thử gộp sẵn có của M2, M3, M6, M7 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1568 đã duyệt Đạt.
- [ ] **Người kiểm:** thử trên Windows với kho thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi luật gộp; gợi ý hồ sơ trùng tự động.

## Bàn giao

- **Đã đọc** 9/9. Đọc thêm `m02_wiki/lifecycle/preview.rs`, `undo_merge_with_hooks` (nghĩa của từng số, `detail` của `conflict.state`), P-K09 ca 12.
- **Đã xong:** ⋯ của hồ sơ có «Gộp với hồ sơ khác…»; hộp xem trước, đổi bên, hỏi lần hai, gộp; Hoàn tác ở thông báo và ở dòng «Đã gộp …», còn sau khi mở lại kho.
- **Mã ở đâu** (`features/wiki-browse/`): `merge.ts` (gửi lệnh, hoàn tác, câu), `MergeDialog.svelte`, `MergeLog.svelte`, `PlaceGroups.svelte` (chép). Cầu mẫu: `bridge/sample-wiki-merge.ts`.
- **Khung hộp dùng chung** (`ProfileDialog.svelte`): rời trang giữa lúc ghi thì nay vẫn báo kết quả một lần, cả khi đổi tên và Lưu trữ.
- **Màn mẫu** `wiki-usage/`: khóa nút Gộp khi còn đang đếm.
- **Chưa kiểm:** kho thật trong cửa sổ Tauri (ô Người kiểm). Bộ thử giao diện chạy trên cầu mẫu.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Thẻ «Đang được dùng» trên trang | số theo bốn nhóm | bỏ khỏi phiếu | TL 30/12: sang [P-G50](P-G50-cho-dung-cua-mot-ho-so.md) |
| Danh sách nhóm trong hộp | từng chỗ dùng | số, mở ra là phần đó đi đâu | như trên |
| Độ khớp, bảng Trường | có | không | phiếu bỏ điểm số; trường thuộc P-K22 |
| Chọn sẵn hồ sơ | hồ sơ đầu | để trống | lõi chưa đề xuất hồ sơ trùng |

**Vòng 2** (Quyết định TL 30/12 23:32, lấy `main` có [P-K09](P-K09-gop-ho-so-co-bai-viet.md))

- Hồ sơ có bài gộp đi được; hộp nêu số bài sẽ chuyển. Bài khuất vì **mục lớn** đang ẩn cũng được nêu, «Hiện mục» mở đủ hai cấp.
- Sáu ca bài viết đỏ trên mã cũ. Ca 9 sau khi đổi bên là hồi quy, đỏ khi bỏ `!looking`.
- TL đã trả lời: bỏ thẻ «Đang được dùng»; hai bên bằng nhau thì giữ hồ sơ đang mở.

**Câu hỏi cho TL:** hai lệnh xem trước và gộp chỉ trả **số** bài khuất, chưa trả `hidden_bodies` của lõi, mà phiếu cấm sửa Rust. Màn tự tìm tên mục theo cùng luật; lệch số của lõi (có bài chưa viết chữ nào) thì chỉ nêu số, không có «Hiện mục». Thêm trường này vào lệnh ở [P-K22](P-K22-gop-ho-so-giu-du-truong.md)?

**Môi trường:** mạng chặn `cdn.playwright.dev`; dùng Chromium có sẵn.

**Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 31/12):** PR #1568 đã gộp vào `main` qua PR ghép #1612.
