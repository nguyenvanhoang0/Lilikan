# P-F90 · Dời Chương xong biết ngay sinh ra việc gì; đóng nhiều việc ở Cần xử lý một lượt

- **Tạo lúc** 2026-12-31 15:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, Cần xử lý.
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 15:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1518-can-xu-ly.md), MD-276, MD-277. TL sửa 31/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1630.md). TL sửa 1/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0830.md). Ca 12 từ [đối chiếu mục đích 1/1 12:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1212-bo-cong-cu.md) (MD-359). TL sửa 1/1 theo [đối chiếu mục đích 1/1 17:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1715-can-xu-ly.md). TL sửa 1/1 theo mô phỏng [#1874](https://github.com/nguyenvanhoang0/Lilikan/pull/1874). TL sửa 1/1 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1830.md). TL sửa 1/1 theo mô phỏng [#1883](https://github.com/nguyenvanhoang0/Lilikan/pull/1883).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng, UI/UX · **Mô phỏng** #1883 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F67](P-F67-can-xu-ly-mo-dung-cho.md), [P-E91](P-E91-sap-lai-trang-quyen.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F90`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 334–564 | 334–564 | 835 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 29–42 | 29–42 | 62 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 400–448 | 400–448 | 211 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/core_events.rs` | dòng 51–96 | 51–96 | 124 |

## Mục tiêu

Kéo Chương 5 ra sau Chương 14: «Đã dời Chương 5. 3 việc mới ở Cần xử lý · Xem · Hoàn tác». Muốn để sau thì mở Cần xử lý, chọn cả nhóm mười hai việc, «Bỏ qua 12 việc», một thông báo, một Hoàn tác. Nay lượt dời im lặng, và đóng mười hai việc phải bấm hai mươi tư lần.

## Bất biến

1. Số trong thông báo là số việc **lượt đó** vừa mở hoặc mở lại, không phải tổng đang có.
2. Đóng nhiều việc là một giao dịch: xong hết hoặc không đổi việc nào; Hoàn tác trả đúng trạng thái cũ của từng việc.
3. Không thêm hộp hỏi, không chặn lượt dời.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím | như Mục tiêu |
| 2 | Lượt dời không sinh việc nào | thông báo như nay |
| 3 | Dời nhiều Chương, dời cả Quyển, dời Chương vào Quyển mới, gom Chương, đổi thứ tự bằng kéo | mỗi lượt một thông báo, một số |
| 4 | «Xem» | mở Cần xử lý, chỉ các việc của lượt đó, có «Bỏ lọc»; Quay lại về đúng chỗ |
| 5 | Hoàn tác lượt dời | việc lượt đó mở tự đóng như nay; số ở tab và thanh trạng thái giảm theo |
| 6 | Chọn việc bằng Ctrl, Shift; «Chọn cả nhóm» ở đầu mỗi nhóm | trang đọc là bảng lệnh cho nhóm: «Bỏ qua 12 việc», «Đánh dấu xong 12 việc». Nhóm toàn việc đã đóng chỉ có «Mở lại» |
| 7 | Nhóm có 600 việc, danh sách mới tải một lô | «Chọn cả nhóm» lấy đủ 600, theo bộ lọc đang đặt |
| 8 | Một việc trong nhóm vừa đổi ở nơi khác | `conflict.stale`, không đóng việc nào; đọc lại, giữ các việc còn được chọn |
| 9 | Hoàn tác sau khi một việc trong nhóm đã được mở lại hay đóng lại | `conflict.state`, nêu việc đó, không trả nửa lượt |
| 10 | Gửi lại cùng `op_id`; kho chỉ đọc; việc của công cụ đang tắt | một lượt; lệnh mờ kèm lý do; không nằm trong nhóm được chọn |
| 11 | Sau khi đóng cả nhóm | focus về việc kế tiếp, không về đầu trang |
| 12 | Dời Chương có cảnh sang Quyển đang tắt Timeline | bước Xem trước có một dòng «Quyển 2 đang tắt Timeline: 5 cảnh của Chương chỉ xem được.»; không hộp hỏi, không chặn |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; `src-tauri/src/library.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (các lệnh ở Hợp đồng, phiếu cho phép), `docs/phat-trien/sqlite/danh_muc_ma.toml` (một mã sự kiện, phiếu cho phép), `crates/lilikan-core/src/foundation/n1_vault/core_events.rs`; `app/src/lib/features/review-queue/`, `app/src/lib/features/structure/`, `app/src/lib/features/library/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `lib_chapter_move`, `lib_chapters_move`, `lib_volume_chapters_move` ([P-G80](P-G80-doi-quyen-thi-chuong-di-theo.md)), `lib_chapters_move_undo` trả thêm `opened_review_ids`: việc mở hoặc mở lại trong đúng giao dịch của lượt đó, lấy bằng cách so trạng thái trước và **sau** khi mọi điểm nối của mô-đun đã chạy, không lọc theo giờ tạo. P-G80 chưa gộp thì chừa lệnh của nó, bên gộp sau nối. `lib_volume_move` chỉ dời Quyển nên không đổi. Mô-đun không phải đổi gì; [P-G13](P-G13-chuyen-nguoi-giu-va-bao-khi-doi-chuong.md), [P-G55](P-G55-doi-chuong-ma-trang-thai-khac-truoc.md), [P-E51](P-E51-nen-tren-man-menh-de.md) tự có khi gộp.
- Lệnh mới `lib_review_resolve_many` { `op_id`, `items`: danh sách ID kèm trạng thái đang thấy, `state` }, và lệnh Hoàn tác `lib_review_resolve_many_undo` { `op_id`, `resolve_op_id` }, khuôn `lib_chapters_move_undo`. Lệnh một việc hôm nay không lưu `op_id` hay trạng thái cũ, nên lượt này ghi một sự kiện `review.resolved_many` vào `core_events` trong cùng giao dịch: `op_id`, ID, trạng thái cũ, giờ đóng, ai đóng. Hoàn tác và gửi lại đọc từ đó, trong hạn giữ sự kiện (90 ngày); quá hạn thì `conflict.state`, chấp nhận. «Mở lại» cả nhóm chỉ áp cho việc đã xong hay đã bỏ qua.
- **Ca 12:** màn tự tính ở bước Xem trước bằng hai lệnh sẵn có, `tl_chapter_scenes_get` và `cfg_scope_get`; không thêm lệnh, N2 không đọc Timeline. Đích là «Quyển mới» thì hỏi theo Truyện.
- `lib_review_list` thêm `item_ids` (ca 4: chỉ các việc của lượt; [P-K25](P-K25-viec-can-xem-sau-khi-gop-ho-so.md) dùng chung, bên gộp trước thêm) và một kiểu trả chỉ gồm ID kèm trạng thái, không cắt trang, cho «Chọn cả nhóm» (ca 7). Kiểu trả đầy đủ vẫn tối đa 200 mỗi lần.
- Chọn nhiều dùng lại phần P-E91 Phần 3 dựng. Câu thông báo dùng chung với lượt **cất** Chương của [P-E42](P-E42-noi-man-menh-de.md); phiếu này cũng cho lệnh Lưu trữ Chương trả `opened_review_ids`.
- A26 mục 1 chưa vẽ bảng lệnh cho nhóm: theo cách của P-T25, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** xem trước danh sách việc Cần xử lý ngay trong hộp Dời; gộp nhiều việc thành một ở lõi; ghi lý do khi bỏ qua.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Lõi và lệnh
- [ ] Thông báo ở lượt dời; chọn nhiều ở Cần xử lý
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 5 qua lệnh thật với dữ kiện theo Chương.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách lõi tạo việc.

## Bàn giao

Điền trước khi mở PR.
