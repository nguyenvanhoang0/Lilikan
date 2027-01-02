# P-K02 · Dữ kiện bắt đầu ở giữa Chương, gắn với đoạn văn (lõi)

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** M7, `timeline.v1`, `moc.v1`.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0130.md), mục 8. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1530.md), mục 5, 6 (TL 29/12). TL sửa 30/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1530.md). Phần nguồn (từ P-K21 cũ) tách ra P-K23, để phiếu đợt 4 không chờ phiếu đợt 5 (báo cáo 17:30 mục 11). TL sửa 30/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1730.md). TL sửa 30/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1930.md). TL sửa 31/12 theo câu 2 của duyệt [#1536](https://github.com/nguyenvanhoang0/Lilikan/pull/1536). TL sửa 31/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1130.md). TL sửa 31/12 theo mô phỏng [#1758](https://github.com/nguyenvanhoang0/Lilikan/pull/1758). TL sửa 31/12 theo mô phỏng [#1766](https://github.com/nguyenvanhoang0/Lilikan/pull/1766). TL sửa 1/1 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0630.md). TL sửa 2/1 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0530.md). TL sửa 31/12 theo mô phỏng [#1766](https://github.com/nguyenvanhoang0/Lilikan/pull/1766). TL sửa 1/1 theo mô phỏng [#1965](https://github.com/nguyenvanhoang0/Lilikan/pull/1965). TL sửa 31/12 theo mô phỏng [#1965](https://github.com/nguyenvanhoang0/Lilikan/pull/1965). TL sửa 2/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0730.md).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N10), Hợp đồng · **Mô phỏng** #1965 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M85](P-M85-codec-goi-du-kien-theo-moc.md) đã gộp #1536) ([P-G36](P-G36-canh-giu-cho-theo-hai-dau.md) đã gộp #1462) ([P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md) đã gộp #1651) ([P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md) đã gộp #1821); **Mở khóa** [P-K01](P-K01-du-kien-theo-moc-the-gioi.md)

## Mục lục đọc

**12 mục · khoảng 5.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K02`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m07_moc/0002_bo_sung_bien_va_dong.sql` | dòng 1–110 | 1–110 | 709 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 21–241 | 21–241 | 683 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 270–365 | 270–365 | 399 |
| 4 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 1–217 | 1–217 | 1.043 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 80–185 | 80–185 | 306 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 325–385 | 325–385 | 175 |
| 7 | `crates/lilikan-core/src/modules/m07_facts/package/rows.rs` | dòng 1–106 | 1–106 | 273 |
| 8 | `crates/lilikan-core/src/modules/m07_facts/package/rows.rs` | dòng 485–512 | 485–512 | 90 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 240–375 | 240–375 | 577 |
| 10 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 165–225 | 165–225 | 257 |
| 11 | `crates/lilikan-core/src/modules/m07_facts/chapter_marks.rs` | dòng 18–175 | 18–175 | 645 |
| 12 | `crates/lilikan-core/src/modules/m07_facts/line.rs` | dòng 1–74 | 1–74 | 305 |

## Mục tiêu

Ở đoạn 7 của Chương 12, Ông Sáu mất hai ngón tay. Tra tại cảnh nằm ở đoạn 1–5 ra «đủ ngón»; tại cảnh từ đoạn 8 ra «cụt hai ngón». Chèn ba đoạn phía trên: kết quả không đổi.

## Bất biến

1. So hai chỗ trong cùng Chương bằng vị trí trong bản văn hiện hành, không bằng lúc ghi.
2. Neo của dữ kiện là **vùng hai đầu** như cảnh ([P-G36](P-G36-canh-giu-cho-theo-hai-dau.md)): sửa chữ trong đoạn không làm mất. Neo mất: dữ kiện vào Cần gắn lại (loại việc `moc_unresolved`); trong lúc chờ coi như bắt đầu ở đầu Chương và ghi «không chắc».
3. **Một chỗ, một neo:** ở trường **một giá trị**, ghi dữ kiện mới từ giữa Chương cũng đóng dữ kiện trước ở đúng chỗ đó. Biên cuối của dữ kiện trước và biên đầu của dữ kiện sau dùng **chung một neo**; gắn lại một lần thì cả hai theo. Biên cuối mất chỗ cũng coi là đầu Chương, «không chắc». Đọc bằng lần gắn hiện hành, không bằng `binding_no` lúc ghi. Trường **nhiều điều cùng lúc** ([P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md)): thêm một điều không đóng điều nào, mỗi điều có neo riêng.
4. (Luật này [P-G79](P-G79-du-kien-gia-tri-chung-va-chi-trong-chuong.md) ca 12 làm trước; chưa gộp thì bên gộp sau nối. Ở phiếu này chỉ thêm phần neo ở đoạn văn.) Tra ở mức Chương là tra tới **hết** Chương, cùng luật với bậc, kỹ năng, quan hệ, nơi chốn ([P-K45](P-K45-quan-he-hieu-moc-canh.md)): dữ kiện bắt đầu giữa Chương 12 đã có hiệu lực khi hỏi tại Chương 12. Thay cách tra của [P-M47](P-M47-trang-thai-theo-moc.md) (đơn vị đầu tiên của Chương), áp cho cả dữ kiện bắt đầu ở một cảnh; tra tại cảnh giữ như nay. Cách ghi biên không đổi. Màn ghi «Tính tới Chương 12».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, lưu qua đường thật của N3 | như Mục tiêu |
| 1b | Sửa một chữ trong đoạn 7 | vẫn chắc, không việc nào |
| 2 | Xóa đoạn 7 | Cần gắn lại; không chắc |
| 2b | Xóa đoạn 7, lưu, Ctrl+Z, lưu | dữ kiện về đúng chỗ cũ, việc `moc_unresolved` tự đóng |
| 3 | Dời đoạn 7 lên đầu Chương | cả hai cảnh ra «cụt hai ngón» |
| 4 | Tra tại Chương 11; tại Chương 12, không nêu cảnh; tại cảnh đứng trước đoạn 7 | «đủ ngón»; «cụt hai ngón»; «đủ ngón» |
| 4b | Hai dữ kiện của một trường bắt đầu ở cảnh một và cảnh hai của Chương 12; tra tại Chương 12 | dữ kiện sau cùng |
| 5 | Khôi phục một mốc cũ (`ver_restore`), hoặc viết tiếp ở phiên bản khác | neo tìm lại theo N3 khi lưu; mất thì như ca 2. Neo đi theo bản **đang viết**; đổi dấu «bản chính» không đổi chữ đang viết nên không dò lại |
| 6 | Dời Chương 12 ra sau Chương 14 | theo thứ tự kể mới |
| 7 | Timeline tắt, lưu Chương, rồi bật lại | tra trả `module.off`, `tl.lin`, như Bất biến 11 của P-M47; neo vẫn đi theo chữ khi lưu; bật lại tra ra như cũ |
| 8 | Xóa đoạn 7, gắn lại vào đoạn 9, tra cảnh trước và sau đoạn 9 | «đủ ngón» rồi «cụt hai ngón», không chồng, không hở |
| 9 | Trường nhiều điều: Hạnh đang «gãy tay», từ đoạn 5 Chương 7 thêm «sốt» | cả hai còn |
| 10 | Dữ kiện bắt đầu ở đoạn 7 của Chương 9, và một điều «chỉ trong Chương 9» | điều «chỉ trong Chương này» thắng trong **trọn** Chương 9; dữ kiện kia có hiệu lực từ đoạn 7, nhưng hỏi tại Chương 9 thì điều «chỉ trong Chương này» thắng; từ Chương 10 là dữ kiện kia. Không báo mâu thuẫn |
| 11 | Cảnh đang mất chỗ trong bài, tra dữ kiện bắt đầu giữa chính Chương đó | «không chắc»: chưa biết cảnh đứng trước hay sau |
| 12 | Cất Chương 12; khôi phục | «cụt hai ngón» tính từ đầu Chương kế còn lại, «không chắc», như [P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md) ca 12d; về đúng đoạn 7, hết «không chắc» |
| 13 | Đếm và chuyển mốc của Chương 12 (P-G71 ca 16) | gồm cả mốc ở đoạn văn; chuyển thì thành đầu Chương đích, cả hai bản ghi dùng chung neo cùng đổi, một Hoàn tác |
| 14 | Hai mốc ở đoạn 3 và đoạn 7 của cùng Chương, cất Chương đó | tính theo thứ tự cũ giữa chúng; bản ghi sau thắng từ Chương kế, không «Cần đối chiếu» |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` gồm codec; `contracts/timeline.rs` và `m04_tl/reader.rs`: thêm chỗ bắt đầu của cảnh trong Chương (phiếu cho phép); `crates/lilikan-core/src/contracts/facts.rs`, `moc.v1`, `timeline.v1` (mô tả, schema, bản giả có một Chương nhiều cảnh), `docs/phat-trien/hop-dong/kiem_hop_dong.py` (`moc_state_at`); `crates/lilikan-core/src/foundation/n2_library/review.rs` (mở, đóng việc `moc_unresolved`); bộ thử; `src-tauri/src/state.rs` (đăng ký điểm nối neo).

## Hợp đồng

- Biên `anchor` là neo của N3, chủ `m07_moc`, trên bản **đang viết** của Chương, cùng bản mà `anchor::paragraph_order` đọc.
- **Bất biến 4, với biên là Chương c:** trước = `first(c) - 1`, trong = `last(c)`, sau = `last(c) + 1`. `View::index` vẫn trả `first(c)` cho đường **ghi**. `relations_at` đổi theo cùng luật. Câu «Tính tới Chương 12» trên màn do [P-E44](P-E44-noi-wiki-x-timeline.md), [P-F36](P-F36-ho-so-hien-gia-tri-tai-chuong-dang-viet.md) ghi.
- **Ca 12 đến 14:** `FactSnapshot`, `Chain::write` giữ cả `anchor_id` lẫn số lần gắn để Hoàn tác đủ; Chương đã cất thì xếp hai neo bằng `anchor::paragraph_order` trên bài của chính Chương đó; `close_reviews` và `FactReviewPlaces` nhận thêm `moc_unresolved`. `moc_relation_states` chưa mang neo ở phiếu này: tách danh sách «đọc được» để không đè hàng neo.
- `timeline.v1.narrative_units` trả thêm, đều tùy chọn: phần bản văn và thứ tự của phần đó trong Chương, mã đoạn, độ lệch, và cờ cảnh đang mất chỗ. `moc.v1` thêm biên `anchor` kèm `anchor_id`, trường tùy chọn, vắng ở các dạng biên khác.
- M7 có điểm nối khi lưu Doc để neo đi theo chữ: khai vai neo ở `span_roles`, đăng ký ở **cuối** `anchor_hooks` của `state.rs` (nay chỉ có Timeline và Wiki). Chưa đăng ký thì neo đứng yên trong app dù bộ thử lõi xanh.
- Codec [P-M85](P-M85-codec-goi-du-kien-theo-moc.md) (giữ số phiên bản 1, gói cũ vắng cột thì trống) **phải mang được neo ngay ở phiếu này**: từ chối sao lưu vì một dữ kiện là không chấp nhận được. Phép kiểm «được đè khi nhập» đang dùng chung danh sách dạng đọc được: tách ra, danh sách «mang được trong gói» riêng với «đọc được», để lượt nhập không đè mất hàng ở dạng gói chưa mang được. Làm hai phần, mỗi phần một commit: đọc ghi neo và hợp đồng; rồi codec, việc `moc_unresolved`, đăng ký ở `state.rs`.
- **Nếu phiếu này ghi `evidence_id`:** dữ kiện có bằng chứng gắn vào hồ sơ hay quan hệ thì sao lưu, phục hồi được nhưng nhập gói báo `io.unreadable`, vì N1 ghi bằng chứng sau dữ kiện. Khi đó thêm phần sửa thứ tự ghi ở `n1_vault/import/` vào Phạm vi (phiếu cho phép) cùng một ca nhập gói.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12.
- **Ngoài miền:** lệnh và nút gắn lại cho dữ kiện (phiếu sau; ca 8 thử bằng hàm của lõi); dấu «đổi giữa Chương» ở lưới (phiếu nối màn thêm sau, vì lưới lấy Chương làm cột); neo ở bản dịch, hoặc ở phiên bản không phải bản đang viết.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đỏ trước khi sửa.
- [ ] Bộ thử neo của N3, M4 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh, giao diện; nguồn của dữ kiện ([P-K23](P-K23-nguon-cua-du-kien.md)).

## Bàn giao

Điền trước khi mở PR.
