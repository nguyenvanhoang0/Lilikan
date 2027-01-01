# P-G80 · Dời một Quyển thì các Chương bên trong đi theo (lõi và lệnh)

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, số Chương, mọi nơi theo thứ tự kể.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 45 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). MD-302. TL sửa 1/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0730.md). TL sửa 31/12 theo mô phỏng [#1794](https://github.com/nguyenvanhoang0/Lilikan/pull/1794). Ca 9, 9b theo Quyết định TL 1/1 15:36, ca 9c theo Quyết định TL 1/1 17:52 trên [#1834](https://github.com/nguyenvanhoang0/Lilikan/pull/1834).

- **Làn** D · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng · **Mô phỏng** #1794 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** — ([P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md) đã gộp #1296); **Mở khóa** [P-E91](P-E91-sap-lai-trang-quyen.md)

## Mục lục đọc

**8 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G80`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 40–246 | 40–246 | 916 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 246–350 | 246–350 | 507 |
| 3 | `docs/phieu/P-A96-chuong-moi-dung-cuoi-quyen.md` | dòng 95–110 | 95–110 | 302 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/volume_order.rs` | dòng 20–223 | 20–223 | 855 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 475–672 | 475–672 | 596 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 315–339 | 315–339 | 82 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 408–526 | 408–526 | 467 |
| 8 | `src-tauri/src/library.rs` | dòng 125–150 | 125–150 | 50 |

## Mục tiêu

Quyển 1 có Chương 1 đến 10, Quyển 2 có Chương 11 đến 20. Đưa Quyển 2 lên trước: mười Chương của nó thành Chương 1 đến 10, mười Chương của Quyển 1 thành 11 đến 20. Một lần Hoàn tác trả lại tất cả. Nay chỉ tên Quyển đổi chỗ, thứ tự đọc giữ nguyên.

## Bất biến

1. Chỉ đổi chỗ: không Chương nào đổi Quyển, ID hay nội dung.
2. Trong Quyển được dời, thứ tự giữa các Chương giữ nguyên; sau khi dời chúng đứng liền nhau. Thứ tự giữa các Chương còn lại giữ nguyên.
3. Một giao dịch cho Quyển và mọi Chương; một lần Hoàn tác trả đúng cả hai.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu; Hoàn tác | — | như Mục tiêu |
| 2 | Đưa Quyển 1 xuống sau Quyển 2, giữa hai Quyển có Chương 11, 12 ngoài Quyển | — | Chương của Quyển 1 đứng ngay sau Chương cuối của Quyển 2; hai Chương ngoài Quyển giữ thứ tự với các Chương khác |
| 3 | Đưa Quyển 3 lên trước Quyển 2 đang trống; mọi Quyển đứng sau chỗ mới đều trống | — | tính theo Quyển **có Chương** gần nhất sau chỗ mới; không có thì như ca 2, sau Chương cuối của Quyển có Chương đứng ngay trước |
| 3b | Mọi Quyển khác đều trống, trước Quyển được dời có Chương ngoài Quyển | — | chỉ tên Quyển đổi chỗ, không Chương nào đổi chỗ; một Hoàn tác |
| 4 | Chương của Quyển xen kẽ với Quyển khác; đưa lên, đưa xuống | — | sau khi dời thì liền nhau, theo thứ tự cũ; mốc chèn bỏ qua các Chương của chính nhóm |
| 5 | Quyển không có Chương đang dùng | — | `input.invalid` ở `volume_id`; màn dùng `lib_volume_move` như nay |
| 6 | Quyển đã ở đúng chỗ đó | — | `input.invalid`, không ghi; xét ca 5 trước ca 6 |
| 7 | Thứ tự kể đã đổi từ lúc xem trước | — | `conflict.stale`, không ghi |
| 8 | Hoàn tác sau khi một Chương trong nhóm đã dời tiếp, hay Quyển đã dời tiếp | — | Chương: `conflict.state`, như nay; chỉ Quyển dời tiếp: Chương về chỗ cũ, Quyển giữ chỗ mới |
| 9 | Chương của Quyển đang ở Lưu trữ | — | cũng nhận khóa mới, giữ thứ tự cũ trong nhóm, vẫn ở Lưu trữ và không tính vào số Chương xem trước: Quyển 2 có B1, B2, B3, cất B2, đưa Quyển 2 lên trước, lấy lại B2 thì mạch kể là B1, B2, B3, A1, A2, A3 (Quyết định TL 1/1 15:36, MD-365) |
| 9b | Hoàn tác lượt dời đó, Chương cất chưa hay đã được lấy lại ở giữa | — | trả lại cả khóa của các Chương này (Quyết định TL 1/1 15:36) |
| 9c | Chương ở mép của Quyển đích đang ở Lưu trữ: Chương đầu khi đi lên, Chương cuối khi đi xuống | — | Chương cất cũng là mốc, nhóm đứng trước (hay sau) cả nó: Quyển 1 có A1, A2, A3, cất A1, đưa Quyển 2 lên trước Quyển 1, lấy lại A1 thì mạch kể là B1, B2, B3, A1, A2, A3 (Quyết định TL 1/1 17:52) |
| 10 | Mất phản hồi, gửi lại cùng `op_id`; cùng `op_id` mà khác đích | sau khi ghi | kết quả cũ, không ghi thêm, kể cả khi sau đó đã có Chương mới; `conflict.state` |
| 11 | Ngắt giữa lượt ghi | sau khi dời nửa số Chương | như chưa dời |
| 12 | Quyển 500 Chương trong Truyện 3.000 Chương | — | ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; `src-tauri/src/library.rs`, `main.rs`, bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh, phiếu cho phép); `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Không migration, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Lệnh `lib_volume_chapters_move` { `op_id`, `story_id`, `context_id`, `stamp`, `volume_id`, `before_volume_id` }, trả `volumes`, `chapters` theo thứ tự mới và `stamp` mới. `stamp` lấy từ `lib_chapter_list`. `lib_volume_move` giữ nguyên nghĩa cũ.
- **Dùng lại lượt dời nhóm:** tách phần trong giao dịch của `move_chapters_with_hooks` thành một hàm nội bộ nhận `&Transaction` và dấu gửi lại của bên gọi, hai lệnh cùng gọi; hàm công khai cũ tự mở giao dịch và chỉ dời Quyển mới tạo nên không gọi thẳng được. Quyển nhận là chính Quyển đó. Ca 3b: kiểm phần Hoàn tác nhận một lượt chỉ có hàng Quyển. Hàng đổi chỗ Quyển ghi ngay sau các Chương, như lượt gom đang ghi, nên **Hoàn tác là `lib_chapters_move_undo`**, không thêm lệnh. Dấu nhận ra lượt gửi lại tính từ Truyện, nhánh, Quyển và `before_volume_id`, **không** từ các bước do lõi dựng, và xét trước ca 5, 6, 7: gửi lại khi Quyển đã ở chỗ mới vẫn là thành công.
- Đi **lên**: nhóm đứng ngay trước Chương đầu của Quyển có Chương gần nhất sau chỗ mới. Đi **xuống**: ngay sau Chương cuối của Quyển có Chương đứng ngay trước chỗ mới. Lên hay xuống xét theo danh sách Quyển, kể cả khi thứ tự đọc đang lệch danh sách vì lượt dời cũ.
- Báo mô-đun một lần, như lượt dời nhóm; phát cả sự kiện đổi chỗ của Quyển, như `lib_volume_move`. Cảnh dự kiến của Quyển đi theo Quyển, không phải ghi gì.
- Bản xem trước số Chương do màn tự tính từ danh sách, như hộp Gom ([P-E91](P-E91-sap-lai-trang-quyen.md)).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06.
- **Ngoài miền:** dời nhiều Quyển một lượt.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 3, 8 đỏ trước khi sửa. Bộ thử của P-A65, P-A96 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi `lib_volume_move`, `lib_chapters_move`.

## Bàn giao

- **Đã đọc:** 8/8 và mô phỏng #1794. Đọc thêm `narrative.rs`, `volume_undo.rs`, `volume_lifecycle.rs`, `archive_commands.rs` (phần đọc `structure_ops`), để hàng lịch sử mới không bị lệnh khác nhận nhầm.
- **Đã xong:** `lib_volume_chapters_move` ở `n2_library/volume_chapters_move.rs`. Phần trong giao dịch của `move_chapters_with_hooks` tách thành `write_round`, hai lệnh cùng gọi. Hoàn tác vẫn là `lib_chapters_move_undo`; nó nhận thêm lượt chỉ có hàng Quyển (ca 3b), phân biệt với lượt xóa Quyển bằng `before_volume_id`.
- **Ca 9, 9b theo Quyết định TL 1/1 15:36** (PR #1834): Chương của Quyển đang ở Lưu trữ đi theo nhóm, mỗi Chương một hàng lịch sử riêng có dấu `archived`. Hoàn tác trả khóa cũ dù Chương còn ở Lưu trữ hay đã lấy lại; Chương đã lấy lại thì mô-đun nghe tên nó. Chương lấy lại rồi tự dời riêng thì ở yên chỗ tác giả đặt (Quyết định TL 1/1 17:52, câu 1, giữ như đã làm).
- **Ca 9c theo Quyết định TL 1/1 17:52:** chỗ đặt nhóm tính trên cả mạch kể lẫn Chương đang cất (`group_seat`), nên Chương cất ở mép Quyển đích là mốc, và Chương cất của Quyển đứng sau chỗ mới không lọt lên trước nhóm. Cầu mẫu cũng vậy.
- **Kiểm:** 17 ca ở `tests/volume_chapters_move.rs`. Hai ca 9c đỏ trên mã trước lượt này (lấy lại A1 được A1, B1, B2, B3, A2, A3), cầu mẫu đỏ ba trong bốn ca 9c của tệp mẫu. Các ca khác: 13 ca đỏ trên bản tạm chỉ gọi `lib_volume_move`, ca 6 là hồi quy, ca 9, 9b đỏ trên bản làm theo phiếu cũ. Tệp mẫu `app/tests/fixtures/p-g80/volume-moves.json` chạy ở cả IPC lẫn cầu mẫu. Ca 12 (bản debug): dời 298 ms, Hoàn tác 183 ms.
- **Ngoài Phạm vi sửa:** `tools/ci_scope.sh` một dòng cho tệp mẫu (phien-code.md §3 cho phép).
- **Đã chọn cách hẹp:** đi xuống mà trước chỗ mới không Quyển nào có Chương thì theo Quyển có Chương kề sau, ngược với ca 3. Gửi lại trả danh sách và dấu **hiện có**, như `lib_volume_move`. Dấu cũ xét trước ca 5, 6. Quyển chỉ còn Chương cất cũng là mốc, vì nó không trống (`is_empty_volume` tính cả Chương cất); Quyển được dời thì vẫn cần Chương đang dùng (ca 5).
- **Câu hỏi cho TL:** khi Chương khác đứng xen giữa Chương cất ở mép và Chương đang dùng của Quyển đích (cất A1, mạch A1, X, A2), nhóm đứng trước cả X. Hộp xem trước của P-E91 tự tính từ danh sách nên sẽ báo nhóm đứng sau X, lệch với kết quả. Giữ vậy, hay P-E91 cần lõi trả chỗ đứng?
- **Còn mở:** màn ở P-E91.
- **Tiêu hao:** 2 phiên; không đo được % hạn mức và ngữ cảnh từ trong phiên.
