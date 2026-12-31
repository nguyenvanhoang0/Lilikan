# P-G62 · Mô-đun đọc được trạng thái ngay trước khi mạch kể đổi (điểm gọi ở lõi)

- **Tạo lúc** 2026-12-31 09:50 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện; Mệnh đề, Dữ kiện theo mốc về sau.
- **Bản sửa của** Không có. [Báo cáo định kỳ 31/12 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md), mục 9: N2 chỉ báo **sau khi** đã ghi vị trí mới, nên P-E51 Phần 2 và P-G55 không đọc được giá trị cũ. TL sửa 31/12 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1030.md). TL sửa 31/12 theo mô phỏng [#1634](https://github.com/nguyenvanhoang0/Lilikan/pull/1634).

- **Làn** A · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Mô phỏng** #1634 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-G13](P-G13-chuyen-nguoi-giu-va-bao-khi-doi-chuong.md), [P-E51](P-E51-nen-tren-man-menh-de.md), [P-G55](P-G55-doi-chuong-ma-trang-thai-khac-truoc.md)

## Mục lục đọc

**9 mục · khoảng 4.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G62`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 40–140 | 40–140 | 468 |
| 2 | `docs/phieu/P-A84-diem-noi-chung-cua-lenh.md` | dòng 24–80 | 24–80 | 1.317 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 345–480 | 345–480 | 418 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 1–401 | 1–401 | 1.609 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 343–400 | 343–400 | 206 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 296–342 | 296–342 | 128 |
| 7 | `crates/lilikan-core/src/contracts/scene_change.rs` | dòng 1–66 | 1–66 | 371 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/scene_change.rs` | dòng 1–86 | 1–86 | 371 |
| 9 | `src-tauri/src/module_hooks.rs` | dòng 41–58 | 41–58 | 44 |

## Mục tiêu

Một mô-đun đăng ký nghe mạch kể. Tác giả dời Chương 24 lên trước Chương 22: mô-đun được gọi hai lần trong **cùng** giao dịch, trước khi ghi (đọc ra thứ tự cũ) và sau khi ghi (thứ tự mới), và lần sau nhận lại đúng thứ nó đã giữ ở lần trước.

## Bất biến

1. Lần gọi trước không ghi gì, và chạy trước mọi thay đổi vị trí, Lưu trữ hay khôi phục của lượt.
2. Lượt không đổi mạch kể thì không gọi lần sau; thứ đã giữ bị bỏ.
3. Mô-đun không khai lần gọi trước thì chạy y như nay, không thêm câu SQL nào.
4. Lỗi ở lần nào cũng quay lui cả lượt.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Dời một Chương; dời nhiều Chương; dời mọi Chương của một Quyển bằng `lib_chapters_move` | mỗi lượt một cặp gọi, biết trước các Chương sẽ đổi chỗ |
| 1b | Đổi chỗ hai Quyển trong danh sách (P-A96) | không gọi: mạch kể không đổi |
| 2 | Lưu trữ, khôi phục Chương, Quyển; lấy lại Quyển | như ca 1 |
| 3 | Đảo hai cảnh trong Chương, dời cảnh sang Chương khác | một cặp gọi ở điểm nối của cảnh; lần trước đọc ra thứ tự cũ |
| 4 | Dời về đúng chỗ cũ; gửi lại cùng `op_id` | không gọi lần sau; với Chương, Quyển thì không gọi lần nào. Với cảnh, `op_id` được kiểm bên trong thân lượt nên lần trước có thể đã gọi: chỉ cần không gọi lần sau |
| 5 | Hoàn tác lượt dời | là một lượt mới, có đủ cặp gọi |
| 6 | Mô-đun ở lần gọi trước báo lỗi | không gì được ghi |
| 7 | 3.000 Chương, không mô-đun nào khai | số câu SQL và thời gian như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (`narrative.rs`, `chapter.rs`, `chapter_moves.rs`, `volume*.rs`), `crates/lilikan-core/src/modules/m04_tl/` (chỗ báo dời cảnh), `crates/lilikan-core/src/contracts/scene_change.rs`, `src-tauri/src/module_hooks.rs` và bộ thử. Không mô-đun nào dùng ở phiếu này, trừ một mô-đun giả trong bộ thử. Không migration, không lệnh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Có **hai** điểm nối: Chương đi qua `NarrativeChangeHook`, cảnh đi qua `SceneChangeHook`. Thêm cùng một kiểu hàm có thân mặc định vào cả hai, để mô-đun đang có không phải sửa. Thứ được giữ giữa hai lần sống trong lượt gọi, không lưu xuống kho.
- [P-A99](P-A99-chia-chuong-loi.md) chia Chương cũng đổi mạch kể: bên gộp sau dùng điểm gọi này.
- Với cảnh, `with_scene_hooks` chỉ biết cảnh nào đổi sau khi đã ghi: lần gọi trước chỉ nhận ngữ cảnh, mô-đun tự giữ phần nó cần.
- **Hình dạng hàm:** cả hai điểm nối đang giữ dạng `&dyn`, nên không dùng kiểu gắn theo trait. Thêm hai hàm có thân mặc định: `before` trả `Option<Box<dyn Any>>` (mặc định không giữ gì), `apply_after` nhận lại hộp đó (mặc định gọi `apply`). Giữ nguyên `apply` và các trường của `NarrativeChange`, `SceneChange`.
- `before` của Chương nhận danh sách Chương sẽ đổi khi đã biết; Lưu trữ, khôi phục chưa tính được trước thì truyền rỗng. Ở `volume.rs`, `before` chạy trước khi dời các Chương; nếu lượt rẽ sang xóa Quyển trống thì bỏ thứ đã giữ (Bất biến 2).

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06.
- **Ngoài miền:** xem trước khi đang kéo.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3 với kho nhiều Quyển.
- [x] Bộ thử của P-A84, P-M69, P-M70 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1649 đã duyệt Đạt.

## Không làm

Mở việc nào ở Cần xử lý.

## Bàn giao

- **Đã đọc 9/9.** Đọc thêm: thân `lib_chapter_move_with_hooks`, `move_before`, `place_chapter` (`chapter.rs`), `delete_volume` (`volume.rs`), `apply`, `undo_position` (`narrative.rs`) vì phiếu sửa chính các chỗ này; `volume_undo.rs` để biết hoàn tác xóa Quyển không đổi mạch kể; bộ thử `narrative.rs`, `chapter_moves.rs`, `m04_tl/tests/scene_change.rs`, `src-tauri/src/tests/module_hooks.rs`; báo cáo #1634.
- **Điểm nối.** `NarrativeChangeHook` và `SceneChangeHook` thêm hai hàm có thân mặc định: `before` (mặc định không giữ gì) và `apply_after` (mặc định gọi `apply`). Mô-đun cần giá trị cũ thì khai cả hai; mô-đun đang có không phải sửa. `before` của Chương nhận `(tx, context_id, chapters)`, của cảnh nhận `(tx, context_id)`.
- **Lượt dời Chương** tính thứ tự kể mới trong bộ nhớ trước khi ghi (`order_after_steps`, `order_after_undo`). Nhờ vậy lượt không đổi gì thì không gọi lần nào, và `chapters` đúng bằng danh sách `Moved` ở lần sau. Phiếu sau dời Chương bằng đường mới ([P-A99](P-A99-chia-chuong-loi.md)) thì gọi `Listeners::before_move` trước khi ghi.
- **Lưu trữ, khôi phục** truyền `chapters` rỗng theo Hợp đồng: rỗng nghĩa là chưa biết, không phải là không có Chương nào đổi.
- **Ca 1b, đổi chỗ Quyển:** lệnh không nhận danh sách điểm nối nên không gọi được; có ca IPC giữ điều này.
- **Bất biến 1, phần «không ghi gì»** là giao ước ghi ở chú thích hàm. Lõi không chặn mô-đun ghi ở lần gọi trước.
- **Bộ thử:** `n2_library/tests/narrative_before.rs`, `m04_tl/tests/scene_change/before.rs`, một ca IPC ở `module_hooks.rs`. Bảng «ca → bộ thử → đỏ» ở thân PR.
- **Ngoài Phạm vi sửa:** không. `src-tauri/src/module_hooks.rs` không phải đổi.
- **Kiểm tại máy:** xem thân PR. Ba ca `n5_search::rebuild_faults` đỏ khi chạy bằng root vì root bỏ qua quyền chỉ đọc; chạy bằng người dùng thường thì đạt.
- **Câu hỏi cho TL:** không có câu nào chặn. Lưu trữ thật ra tính trước được danh sách Chương; đã giữ rỗng theo Hợp đồng, phiếu nào cần thì mở rộng sau.
- **Tiêu hao:** một phiên; phần trăm hạn mức không đọc được từ phiên tự động.

**Đóng phiếu (TL, 1/1):** PR #1649 đã gộp vào `main` qua PR ghép #1680. Mô-đun đọc được trạng thái trước khi mạch kể đổi. Ca thử với kho nhiều Quyển: hàng 5 của P-F94.
