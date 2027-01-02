# P-K56 · Lõi: xóa cảnh thì chọn được giữ hay không nhắc các lượt mệnh đề, một lượt ghi, một Hoàn tác

- **Tạo lúc** 2027-01-02 19:34 (UTC+07:00)
- **Ảnh hưởng đến** Mệnh đề, Timeline, Lưu trữ.
- **Bản sửa của** Không có. [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1830.md), mục 1, 2, 8. Tách từ [P-F34](P-F34-menh-de-sua-sau-khi-tao.md) hàng 15.

- **Làn** D · **Bước** Đợt 4 (lõi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (M4, M6), Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K54](P-K54-hoan-tac-dung-nhu-cu-o-loi.md); **Mở khóa** [P-F34](P-F34-menh-de-sua-sau-khi-tao.md) hàng 15

## Mục lục đọc

**5 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K56`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 470–500 | 470–500 | 101 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 212–342 | 212–342 | 342 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 70–115 | 70–115 | 179 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/commands/turns.rs` | dòng 540–573 | 540–573 | 127 |
| 5 | `src-tauri/src/module_hooks.rs` | dòng 70–115 | 70–115 | 194 |

## Mục tiêu

Chương 12 có cảnh 2 (Hạnh hiểu sai) và cảnh 5 (ông Sáu nói thật). Xóa dấu cảnh 5, chữ vẫn nằm trong Chương, và chọn giữ: lượt nói thật chuyển sang cảnh liền trước, đứng sau các lượt của cảnh đó, nên Hạnh vẫn «Biết». Bấm Hoàn tác: cảnh 5 về, lượt về đúng cảnh 5.

## Bất biến

1. Xóa cảnh và phần mệnh đề đi kèm là **một** giao dịch; Hoàn tác trả cả hai, không trả một phần.
2. Giữ lượt không đổi thứ tự giữa các lượt đang có.
3. Không chọn gì thì kết quả y như nay.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | giữa lượt ghi | như Mục tiêu; ngắt thì như chưa xóa |
| 2 | Cảnh bị xóa là cảnh đầu Chương | — | lượt gắn cả Chương, vốn đứng trước cảnh đầu còn lại |
| 3 | Chỗ mới đứng trước chỗ mệnh đề bắt đầu | — | lượt đó **không** giữ được: mất chỗ như nay, biên nhận đếm riêng; lượt khác vẫn giữ |
| 4 | Chọn «không nhắc», không giữ | — | lượt mất chỗ và ẩn, không có việc mới, như `hide_turns` ở cất Chương |
| 5 | Hỏi trước khi xóa: `prop_chapter_turns_count` với `scene_id` | — | số lượt đang được tính (`review_count`), tên tối đa ba câu hỏi, nơi sẽ chuyển tới, số lượt không giữ được; không ghi gì |
| 6 | Hoàn tác ngay; lấy lại cảnh từ trang Lưu trữ | — | lượt về đúng cảnh, đúng thứ tự, đúng dấu ẩn |
| 6b | Sau khi giữ, tác giả đã dời hay sửa một lượt, rồi lấy lại cảnh | — | lượt đó ở yên chỗ mới; các lượt khác về |
| 7 | Lấy lại cảnh rồi Hoàn tác **lượt lấy lại** | — | cảnh vào Lưu trữ, lượt về đúng như trước lượt lấy lại, theo sự kiện `prop.turns_restored` của P-K54 |
| 8 | Mệnh đề hay Timeline đang tắt | — | như nay, không lỗi |
| 9 | Gửi lại cùng `op_id`; lựa chọn khác; kho chỉ đọc | — | một kết quả; `conflict.state`; `vault.read_only` |
| 10 | Kho cũ, sự kiện đã dọn | — | lấy lại cảnh như nay |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` (`commands.rs`, lưu trữ và khôi phục cảnh, điểm nối), `crates/lilikan-core/src/modules/m06_prop/` và bộ thử; `src-tauri/src/` (`module_hooks.rs`, `timeline.rs`, bộ thử); `docs/phat-trien/hop-dong/lenh_nen_v0.toml`, `docs/phat-trien/sqlite/danh_muc_ma.toml` (một mã sự kiện; phiếu cho phép cả hai); `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Không migration, không màn.

## Hợp đồng

- `tl_scene_archive` nhận thêm hai trường tùy chọn: `hide_turns` (trống là theo thiết lập của Truyện) và `keep_turns`. Gửi cả hai cùng `true` thì `input.invalid`. Lựa chọn đi qua điểm nối cảnh sẵn có, như `narrative(hide_turns)`; M4 không biết gì về lượt của mệnh đề.
- M6 ghi sự kiện `prop.scene_turns_moved` giữ chỗ cũ, thứ tự, dấu ẩn của từng lượt; khôi phục cảnh đọc lại từ đó, và chỉ trả lượt còn đứng đúng chỗ mà lượt xóa đã đặt.
- `tl_scene_restore` nhận thêm mã lượt đang được hoàn tác để phân biệt ca 6 và 7.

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
