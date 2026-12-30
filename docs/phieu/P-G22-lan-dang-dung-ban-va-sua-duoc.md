# P-G22 · Lần đăng: ghi đúng bản lúc đăng, sửa và bỏ được lần ghi nhầm, ghi nhiều Chương một lượt (lõi)

- **Tạo lúc** 2026-12-30 08:55 (UTC+07:00)
- **Ảnh hưởng đến** Tiến độ, sao lưu.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 8:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0815-tien-do-dang.md), MD-116 (đỏ), MD-117, MD-119, MD-120, MD-122, MD-123. TL đã đọc `snapshot.rs`: `pickable` chỉ là bản ghi nội dung mới nhất của mỗi phiên bản. TL sửa 30/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0930.md). TL sửa 30/12 theo mô phỏng [#1392](https://github.com/nguyenvanhoang0/Lilikan/pull/1392). TL chốt 30/12 theo mô phỏng vòng 2 [#1405](https://github.com/nguyenvanhoang0/Lilikan/pull/1405).

- **Làn** C · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N7), Hợp đồng · **Mô phỏng** #1405 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-F57](P-F57-ghi-lan-dang-dung-ban.md)

## Mục lục đọc

**10 mục · khoảng 4.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G22`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m09_pub/snapshot.rs` | dòng 20–305 | 20–305 | 1.001 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 120–318 | 120–318 | 694 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/summary.rs` | dòng 150–293 | 150–293 | 717 |
| 4 | `docs/phat-trien/sqlite/workspace/m09_pub/0001_khoi_tao.sql` | dòng 7–70 | 7–70 | 376 |
| 5 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1194–1210 | 1194–1210 | 543 |
| 6 | `docs/phieu/P-E09-noi-trang-tien-do.md` | dòng 52–80 | 52–80 | 766 |
| 7 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 39–126 | 39–126 | 244 |
| 8 | `crates/lilikan-core/src/foundation/n4_versions/retention/storage.rs` | dòng 42–60 | 42–60 | 113 |
| 9 | `crates/lilikan-core/src/foundation/n4_versions/retention/storage.rs` | dòng 118–175 | 118–175 | 244 |
| 10 | `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql` | dòng 30–63 | 30–63 | 189 |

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
| 1 | Ca ở Mục tiêu | lượt đọc trả thêm **bản lưu cuối của mỗi buổi**, nhiều buổi trong ngày thì mỗi buổi một bản, kèm giờ lưu; ghi được bản của 01/12. **Buổi** là cụm bản ghi nội dung của Chương, hai bản kề nhau cách không quá `phien.tach_phien_viet` (nay 4 giờ); lấy bản cuối của cụm. Cộng thêm mọi bản mang mốc cuối phiên sẵn có (Quyết định TL 30/12). Nhờ vậy buổi bị sập, hay buổi đã tự lưu xong trước khi rời Chương, vẫn có bản. **Không** chỉ dựa vào mốc `session_start`, `session_end`: app thật không ghi `session_start`, và không phải buổi nào cũng có `session_end` |
| 2 | Chương 400 mốc; mốc đã bị dọn | trả tối đa một số mốc mỗi Chương theo tham số, gần nhất trước; mốc đã dọn không có |
| 3 | Sửa ngày, liên kết, bản của một lần đăng | giá trị mới; sửa liên kết, bản thì thứ tự không đảo; **sửa ngày** thì xếp lại theo ngày mới, cùng ngày thì lần ghi sau đứng sau ([P-M80](P-M80-lan-dang-ghi-sau-la-moi-nhat.md)), và dấu «Đã đăng» tính lại theo thứ tự đó |
| 4 | Bỏ lần ghi nhầm | Chương về nhãn trước đó, xác nhận sẵn sàng lại được; Hoàn tác trả đủ |
| 4b | Bỏ lần đăng của v2, v1 còn (Quyết định TL 30/12) | dấu «Đã đăng» về v1 |
| 4c | Bỏ lần đăng duy nhất rồi tắt Đăng kỳ (Quyết định TL 30/12) | vẫn đổi được nhãn |
| 5 | Bỏ lần đăng mà một lần đăng lại hay lần gỡ đang trỏ tới | từ chối, nêu lần nào |
| 6 | Ghi 32 Chương một lượt, một nơi, ngày đầu và nhịp đăng | cả lượt hoặc không gì; một `op_id`; Hoàn tác cả lượt; có Chương đã có lần đăng ở nơi đó thì **từ chối cả lượt** và nêu tên các Chương; giao diện bỏ chúng ra rồi gửi lại bằng `op_id` mới |
| 7 | Quyển có Chương đã đăng vào Lưu trữ | lượt đọc trả tên, số và dấu «ở Lưu trữ» cho lần đăng đó |
| 8 | Chương đã đăng v1, xác nhận sẵn sàng v2 | lượt đọc nói rõ đó là bản cập nhật, không phải Chương mới |
| 9 | Đã biên tập rồi đặt lại «Đang viết» | nhãn trả về là «Đang viết» |
| 10 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện, có lần đăng đã sửa và đã bỏ | đủ; lần đã bỏ không sống lại |
| 11 | Gửi lại cùng `op_id`; kho chỉ đọc; Đăng kỳ tắt | một kết quả; theo luật sẵn có |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/` và bộ thử; `crates/lilikan-core/src/foundation/n4_versions/` chỉ phần đọc bản lưu cuối mỗi buổi; `src-tauri/src/` (adapter, `main.rs`); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mở rộng `pub_story_progress_get`; bốn lệnh `pub_record_update`, `pub_record_void`, `pub_record_restore`, `pub_record_add_many`, phiếu cho phép); `tham_so_mac_dinh.toml` (số mốc mỗi Chương); **tối đa một** migration ở `m09_pub/`; tệp sinh.

## Hợp đồng

- Ghi ở thân PR câu SQL của bản lưu cuối mỗi buổi ở 3.000 Chương.
- **Một luật nhãn cho mọi trang:** nhãn là lần đặt **gần nhất**, như trang Quyển ([P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md)); «Đã đăng» là dấu riêng khi có lần đăng còn hiệu lực. Nay lượt đọc của Tiến độ trả mốc **cao nhất**.
- Nhãn chỉ có bốn mức như nay (Dự kiến, Đang viết, Xong nháp, Đã biên tập); «Sẵn sàng», «Đã đăng» là dấu riêng, không phải mức thứ năm.
- Số câu SQL không theo số Chương.
- **Chưa rõ bản:** `pub_record_add` đã ghi được khi thiếu bản. Màn có cho chọn hay không chờ chủ dự án.
- **Bỏ là xóa mềm** (giờ bỏ, mã lượt ở `pub_records`, migration của phiếu): khóa ngoại sẵn có tự giữ bản khỏi bị dọn (Bất biến 2). `pub_record_restore` trả lại một lần bỏ, hoặc cả lượt theo mã lượt; Hoàn tác của lượt ghi nhiều là bỏ theo mã lượt. Không cần bảng lịch sử sửa.
- **Mọi phép đọc bỏ qua hàng đã bỏ**, trừ phép cấp giờ ghi kế tiếp và phép giữ bản khỏi bị dọn (Quyết định TL 30/12).
- `pub_record_add_many` có Chương trùng: kết quả trả dạng «vướng» kèm danh sách Chương, không ghi gì, không phải `AppError`. Lõi nhận hàng thiếu bản như `pub_record_add`; màn có cho hay không thì chờ câu «Chưa rõ bản».
- Lần đăng cũ không có giờ ghi vẫn sửa và bỏ được.
- Trường mới của lượt đọc là **không bắt buộc** ở kiểu sinh, để màn Tiến độ hiện tại không gãy. Danh sách Chương giữ như `lib_chapter_list`; thông tin Lưu trữ nằm ở lần đăng.
- Số bản mỗi Chương: tham số mới `lich_su.ban_luu_moi_chuong`, mặc định 100 bản.
- `pub_record_add_many` trả mã lượt; `pub_record_void`, `pub_record_restore` nhận một lần đăng **hoặc** một mã lượt.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06; 3.000 Chương, 5.000 lần đăng.
- **Ngoài miền:** lịch đăng; gỡ và đăng lại.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 4, 9 đỏ trước khi sửa.
- [x] Số đo lượt đọc ở 3.000 Chương trước và sau.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1423 đã duyệt Đạt.

## Không làm

Giao diện ([P-F57](P-F57-ghi-lan-dang-dung-ban.md)).

## Bàn giao

- **Đã đọc** 10/10 mục phiếu, Rust 1/1. Đọc thêm: `n2_library/progress.rs` (cách `undo_progress` tìm mốc bị thay), `archive_list.rs` (số của Chương ở Lưu trữ), `n4_versions/latest.rs`, `relocation.rs` (bản nào thấy được), `stages.ts` (luật nhãn của trang Quyển).
- **Đã xong** Cả 13 ca, theo Quyết định TL 30/12 07:39. Còn hai chỗ nữa đọc hàng đã bỏ: so lượt gửi lại cùng `op_id`, và nhận ra mốc M9 đặt trước phiếu này. Lượt đọc: `saves` (bản cuối mỗi buổi và mọi bản mang mốc cuối phiên), `published`, `is_update`, `archived_chapter`; đều không bắt buộc ở kiểu TS. Lệnh: `pub_record_update`, `pub_record_void`, `pub_record_restore`, `pub_record_add_many`.
- **Điểm nối**
  - `pick` là `{kind: "publication" | "batch", id}`, kèm `context_id` vì Truyện sao chép mang cùng mã lượt.
  - `pub_record_update`: thiếu `date`, `revisions` là giữ nguyên; `published_link` luôn là giá trị mới.
  - `pub_record_add_many`: mỗi Chương mang ngày và bản riêng, màn tính ngày theo nhịp. Vướng thì `kind: "blocked"`, sau đó gửi lại bằng `op_id` mới.
- **Mốc «Đã đăng»** (`marks.rs`): bỏ hết lần đăng thì mốc không đích tác giả đặt trước đó trở lại đúng ID.
- **Ngoài phạm vi** `n2_library/archive_list.rs`: `NUMBERS` từ `pub(super)` thành `pub(crate)`, để số Chương khớp màn Lưu trữ.
- **Kiểm** Ca 1, 9 đỏ trên `main`; ca 4 chưa có lệnh trên `main`. Đọc 3.000 Chương, 45.000 bản lưu, bản dựng gỡ lỗi: trước 3,7–4,1 giây, sau 3,7–4,2 giây. Ba ca `n5_search::rebuild_faults` đỏ khi chạy bằng root, trên `main` cũng vậy; chạy bằng người dùng thường thì đạt. Chưa chạy Playwright tại máy.
- **Còn mở**
  - Gói sao lưu xếp `work_progress` theo ID, không theo thứ tự ghi. Sau phục hồi, bỏ lần đăng có thể không trả lại được mốc không đích cũ (`lib_progress_undo` cũng vậy). Sửa ở N1, N2.
  - Mốc do lệnh gắn bản đặt trước phiếu này không phân biệt được với mốc của tác giả.
- **Câu hỏi cho TL**
  1. Quyển ở Lưu trữ: sửa, bỏ lần đăng trả `notfound.archived`, theo luật của `pub_record_bind`. Có cần cho phép không?
  2. Hai phiên bản viết trong cùng một buổi chỉ cho một bản, đúng chữ ca 1 (trừ bản mang mốc cuối phiên). Có cần tách theo phiên bản không?
- **Tiêu hao** 1 phiên. Không có số đo hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1423 đã gộp vào `main` qua PR ghép #1478. Hai câu đã trả lời ở PR 30/12 08:38. Hai mục Nên sửa và thứ tự `work_progress` trong gói sang P-F71.
