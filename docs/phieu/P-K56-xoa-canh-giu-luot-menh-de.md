# P-K56 · Lõi: xóa cảnh thì chọn được giữ hay không nhắc các lượt mệnh đề, một lượt ghi, một Hoàn tác

- **Tạo lúc** 2027-01-02 19:34 (UTC+07:00)
- **Ảnh hưởng đến** Mệnh đề, Timeline, Lưu trữ.
- **Bản sửa của** Không có. [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1830.md), mục 1, 2, 8. Tách từ [P-F34](P-F34-menh-de-sua-sau-khi-tao.md) hàng 15. TL sửa 2/1 theo mô phỏng [#2033](https://github.com/nguyenvanhoang0/Lilikan/pull/2033) và [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1930.md), mục 7.

- **Làn** D · **Bước** Đợt 4 (lõi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N2), Hợp đồng · **Mô phỏng** #2033, cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K54](P-K54-hoan-tac-dung-nhu-cu-o-loi.md); **Mở khóa** [P-F34](P-F34-menh-de-sua-sau-khi-tao.md) hàng 15

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K56`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 470–541 | 470–541 | 275 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 212–451 | 212–451 | 704 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 70–115 | 70–115 | 179 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/commands/turns.rs` | dòng 531–573 | 531–573 | 176 |
| 5 | `src-tauri/src/module_hooks.rs` | dòng 70–115 | 70–115 | 194 |

## Mục tiêu

Chương 12 có cảnh 2 (Hạnh hiểu sai) và cảnh 5 (ông Sáu nói thật). Xóa dấu cảnh 5, chữ vẫn nằm trong Chương, và chọn giữ: lượt nói thật chuyển sang cảnh liền trước, đứng sau các lượt của cảnh đó, nên Hạnh vẫn «Biết». Bấm Hoàn tác: cảnh 5 về, lượt về đúng cảnh 5.

## Bất biến

1. Xóa cảnh và phần mệnh đề đi kèm là **một** giao dịch; Hoàn tác trả cả hai, không trả một phần.
2. Giữ lượt không đổi thứ tự giữa các lượt đang có, xét khi Timeline đang bật. Không đụng `sort` của lượt ở cảnh khác.
3. Không chọn gì thì kết quả y như nay.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | giữa lượt ghi | như Mục tiêu; ngắt thì như chưa xóa |
| 2 | Cảnh bị xóa là cảnh đầu Chương | — | lượt gắn cả Chương 12, sau các lượt cả Chương đã có, trước cảnh đầu còn lại; không nhảy lùi sang Chương 11 |
| 2b | Mệnh đề **bắt đầu** ở cảnh 5, hoặc **đóng** ở cảnh 5 | — | chỗ bắt đầu, chỗ đóng đi theo cùng nơi đến với lượt; Hoàn tác trả cả ba |
| 3 | Mệnh đề bắt đầu ở cảnh khác, và nơi đến đứng trước chỗ bắt đầu đó | — | lượt đó **không** giữ được: mất chỗ như nay, theo thiết lập của Truyện, biên nhận đếm riêng; lượt khác vẫn giữ |
| 4 | Chọn «không nhắc», không giữ | — | lượt mất chỗ và ẩn, không có việc mới, như `hide_turns` ở cất Chương |
| 5 | Hỏi trước khi xóa: `prop_chapter_turns_count` với `scene_id` | — | số lượt đang được tính (`review_count`), tên tối đa ba câu hỏi và tổng số câu, nơi sẽ chuyển tới, số lượt không giữ được, số câu bắt đầu ở cảnh này; không ghi gì |
| 5b | Cùng lệnh với `chapter_id`, `volume_id` | — | thêm tên câu hỏi và tổng số câu ([P-F34](P-F34-menh-de-sua-sau-khi-tao.md) hàng 15b); không có nơi chuyển tới |
| 6 | Hoàn tác ngay; lấy lại cảnh từ trang Lưu trữ | — | lượt về đúng cảnh, đúng thứ tự, đúng dấu ẩn |
| 6b | Sau khi giữ, tác giả đã **đổi chỗ hay thứ tự** một lượt, hoặc xóa lượt đó, rồi lấy lại cảnh | — | lượt đổi chỗ ở yên, lượt đã xóa không sống lại; lượt chỉ sửa chữ, đáp án, người nhận thì vẫn về cảnh 5 |
| 6c | Chương 12 vào Lưu trữ, lấy lại riêng cảnh 5 | — | lượt về cảnh 5 ngay, dù mạch kể không đổi |
| 7 | Lấy lại cảnh rồi Hoàn tác **lượt lấy lại** | — | cảnh vào Lưu trữ, lượt về đúng như trước lượt lấy lại |
| 8 | Mệnh đề hay Timeline đang tắt | — | như nay, không lỗi; lượt đang tắt ở cảnh 5 cũng chuyển theo và vẫn tắt |
| 9 | Gửi lại cùng `op_id`; kho chỉ đọc | — | đúng biên nhận của lượt đầu, không so lựa chọn, như `vault_archive`; `vault.read_only` |
| 10 | Kho cũ, sự kiện đã dọn | — | lấy lại cảnh như nay |

## Phạm vi sửa

`crates/lilikan-core/src/contracts/scene_change.rs` và các bộ thử dựng `SceneChange` (`m03_rel/tests/direct/shift.rs`, `m04_tl/tests/scene_change.rs`, `m06_prop/tests/turns/orphans.rs`, `tests/profile_merge/shift.rs`); `crates/lilikan-core/src/foundation/n1_vault/archive.rs` (chỉ mở `archive_with_undo` cho mô-đun); `crates/lilikan-core/src/modules/m04_tl/` (`commands.rs`, `scene.rs`, `scene_change.rs`), `crates/lilikan-core/src/modules/m06_prop/` và bộ thử; `src-tauri/src/` (`module_hooks.rs`, `timeline.rs`, `proposition.rs`, bộ thử); `docs/phat-trien/hop-dong/lenh_nen_v0.toml`, `docs/phat-trien/sqlite/danh_muc_ma.toml` (một mã sự kiện; phiếu cho phép cả hai); `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Không migration, không màn.

## Hợp đồng

- `tl_scene_archive` nhận thêm ba trường tùy chọn: `hide_turns` (trống là theo thiết lập của Truyện), `keep_turns`, và `undo_of_op_id` cho ca 7, cùng khuôn với `vault_archive`. Gửi `hide_turns` và `keep_turns` cùng `true` thì `input.invalid`. Trả `kept_turn_count`, `unkept_turn_count`.
- Lựa chọn đi qua một hàm ở `module_hooks.rs`, như `narrative(hide_turns)`; M4 không biết gì về lượt của mệnh đề. `SceneChange` thêm `op_id`, `undo_of_op_id` và loại lượt (xóa, lấy lại, khác).
- Điểm nối chụp thứ tự kể **trước khi** cảnh bị ẩn, để xét nơi đến và ca 3. Ở lượt lấy lại cảnh thì gọi cả khi mạch kể không đổi (ca 6c).
- M6 ghi sự kiện `prop.scene_turns_moved` giữ chỗ cũ, `sort`, dấu ẩn của từng lượt, chỗ bắt đầu, chỗ đóng đã dời, và hai số của biên nhận; gửi lại cùng `op_id` đọc số từ đó. Lấy lại cảnh đọc lại từ sự kiện này, và chỉ trả lượt còn đúng chỗ, đúng `sort` mà lượt xóa đã đặt.
- Lượt lấy lại ghi `prop.turns_restored` đúng dạng của [P-K54](P-K54-hoan-tac-dung-nhu-cu-o-loi.md); ca 7 đọc lại từ đó.
- `prop_chapter_turns_count` trả thêm `question_titles` (tối đa ba, theo giờ tạo), `question_count`; với `scene_id` thì thêm `destination`, `unkept_count`, `starts_here_count`.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-08.
- **Ngoài miền:** giữ lượt khi cất cả Chương, Quyển; dữ kiện theo mốc ([P-E44](P-E44-noi-wiki-x-timeline.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hộp và ô chọn ở màn ([P-F34](P-F34-menh-de-sua-sau-khi-tao.md) hàng 15).

## Bàn giao

Điền trước khi mở PR.
