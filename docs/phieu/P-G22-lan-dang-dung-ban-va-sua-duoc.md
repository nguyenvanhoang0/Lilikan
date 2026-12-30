# P-G22 · Lần đăng: ghi đúng bản lúc đăng, sửa và bỏ được lần ghi nhầm, ghi nhiều Chương một lượt (lõi)

- **Tạo lúc** 2026-12-30 08:55 (UTC+07:00)
- **Ảnh hưởng đến** Tiến độ, sao lưu.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 8:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0815-tien-do-dang.md), MD-116 (đỏ), MD-117, MD-119, MD-120, MD-122, MD-123. TL đã đọc `snapshot.rs`: `pickable` chỉ là bản ghi nội dung mới nhất của mỗi phiên bản. TL sửa 30/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0930.md).

- **Làn** C · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N7), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-F56](P-F56-tien-do-dem-dung.md), [P-F57](P-F57-ghi-lan-dang-dung-ban.md)

## Mục lục đọc

**6 mục · khoảng 4.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G22`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m09_pub/snapshot.rs` | dòng 20–305 | 20–305 | 1.001 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 120–318 | 120–318 | 694 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 150–293 | 150–293 | 717 |
| 4 | `docs/phat-trien/sqlite/workspace/m09_pub/0001_khoi_tao.sql` | dòng 7–70 | 7–70 | 376 |
| 5 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1194–1210 | 1194–1210 | 543 |
| 6 | `docs/phieu/P-E09-noi-trang-tien-do.md` | dòng 52–80 | 52–80 | 766 |

## Mục tiêu

Tối 01/12 đăng Chương 12. Ngày 03 sửa đoạn cuối, vẫn ở v1. Ngày 05 mới ghi lần đăng: chọn được «v1, 01/12 21:40», đúng chữ đã lên mạng. Nay chỉ chọn được bản mới nhất, nên app giữ chữ sửa ngày 03 và gọi đó là bản đã đăng. Ghi nhầm Chương 13 thì sửa hay bỏ được, không phải chịu mãi.

## Bất biến

1. Lần đăng chỉ trỏ bản tác giả đã chọn hoặc đã thấy; app không âm thầm gắn bản mới hơn ngày đăng.
2. Bản mà một lần đăng trỏ tới không bị dọn, kể cả lần đăng đã bỏ mà còn Hoàn tác được.
3. Sửa hay bỏ một lần ghi nhầm khác với «gỡ bài khỏi web»: có dấu ghi lại, không thành lần gỡ.
4. Lưu trữ hay xóa Chương không làm mất lần đăng và số đã đăng (09, mục Chạy độc lập).

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | lượt đọc trả thêm **bản lưu cuối của mỗi buổi**, nhiều buổi trong ngày thì mỗi buổi một bản, kèm giờ lưu; ghi được bản của 01/12. Buổi khép vì app sập, không có mốc cuối phiên, vẫn có bản |
| 2 | Chương 400 mốc; mốc đã bị dọn | trả tối đa một số mốc mỗi Chương theo tham số, gần nhất trước; mốc đã dọn không có |
| 3 | Sửa ngày, liên kết, bản của một lần đăng | giá trị mới; sửa liên kết, bản thì thứ tự không đảo; **sửa ngày** thì xếp lại theo ngày mới, cùng ngày thì lần ghi sau đứng sau ([P-M80](P-M80-lan-dang-ghi-sau-la-moi-nhat.md)), và dấu «Đã đăng» tính lại theo thứ tự đó |
| 4 | Bỏ lần ghi nhầm | Chương về nhãn trước đó, xác nhận sẵn sàng lại được; Hoàn tác trả đủ |
| 5 | Bỏ lần đăng mà một lần đăng lại hay lần gỡ đang trỏ tới | từ chối, nêu lần nào |
| 6 | Ghi 32 Chương một lượt, một nơi, ngày đầu và nhịp đăng | cả lượt hoặc không gì; một `op_id`; Hoàn tác cả lượt; có Chương đã có lần đăng ở nơi đó thì **từ chối cả lượt** và nêu tên các Chương; giao diện bỏ chúng ra rồi gửi lại bằng `op_id` mới |
| 7 | Quyển có Chương đã đăng vào Lưu trữ | lượt đọc trả tên, số và dấu «ở Lưu trữ» cho lần đăng đó |
| 8 | Chương đã đăng v1, xác nhận sẵn sàng v2 | lượt đọc nói rõ đó là bản cập nhật, không phải Chương mới |
| 9 | Đã biên tập rồi đặt lại «Đang viết» | nhãn trả về là «Đang viết» |
| 10 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện, có lần đăng đã sửa và đã bỏ | đủ; lần đã bỏ không sống lại |
| 11 | Gửi lại cùng `op_id`; kho chỉ đọc; Đăng kỳ tắt | một kết quả; theo luật sẵn có |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/` và bộ thử; `crates/lilikan-core/src/foundation/n4_versions/` chỉ phần đọc bản lưu cuối mỗi buổi; `src-tauri/src/` (adapter, `main.rs`); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mở rộng `pub_story_progress_get`; ba lệnh `pub_record_update`, `pub_record_void`, `pub_record_add_many`, phiếu cho phép); `tham_so_mac_dinh.toml` (số mốc mỗi Chương); **tối đa một** migration ở `m09_pub/`; tệp sinh.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch:** bỏ là đánh dấu hay xóa dòng, dạng Hoàn tác, câu SQL của bản lưu cuối mỗi buổi ở 3.000 Chương.
- **Một luật nhãn cho mọi trang:** nhãn là lần đặt **gần nhất**, như trang Quyển ([P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md)); «Đã đăng» là dấu riêng khi có lần đăng còn hiệu lực. Nay lượt đọc của Tiến độ trả mốc **cao nhất**.
- Nhãn chỉ có bốn mức như nay (Dự kiến, Đang viết, Xong nháp, Đã biên tập); «Sẵn sàng», «Đã đăng» là dấu riêng, không phải mức thứ năm.
- Số câu SQL không theo số Chương.
- **Chưa rõ bản:** `pub_record_add` đã ghi được khi thiếu bản. Màn có cho chọn hay không chờ chủ dự án.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06; 3.000 Chương, 5.000 lần đăng.
- **Ngoài miền:** lịch đăng; gỡ và đăng lại.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 9 đỏ trước khi sửa.
- [ ] Số đo lượt đọc ở 3.000 Chương trước và sau.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện ([P-F56](P-F56-tien-do-dem-dung.md), [P-F57](P-F57-ghi-lan-dang-dung-ban.md)).

## Bàn giao

Điền trước khi mở PR.
