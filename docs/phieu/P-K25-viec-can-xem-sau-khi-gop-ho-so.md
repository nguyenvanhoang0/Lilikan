# P-K25 · Gộp hồ sơ xong, mỗi chỗ cần xem lại là một việc ở Cần xử lý

- **Tạo lúc** 2027-01-01 00:50 (UTC+07:00)
- **Ảnh hưởng đến** Gộp hồ sơ, Cần xử lý.
- **Bản sửa của** Không có. Tách 1/1 từ hàng 11 của Phần 2 [P-K22](P-K22-gop-ho-so-giu-du-truong.md) (HD-393) theo mô phỏng [#1708](https://github.com/nguyenvanhoang0/Lilikan/pull/1708): chạm bốn mô-đun, làm riêng gọn hơn. TL sửa 1/1 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0130.md). TL sửa 1/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1230.md). TL sửa 1/1 theo mô phỏng [#1856](https://github.com/nguyenvanhoang0/Lilikan/pull/1856). TL sửa 1/1 theo mô phỏng [#1864](https://github.com/nguyenvanhoang0/Lilikan/pull/1864). TL sửa 1/1 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1830.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N2), Hợp đồng, UI/UX · **Mô phỏng** #1864 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K22](P-K22-gop-ho-so-giu-du-truong.md), [P-F67](P-F67-can-xu-ly-mo-dung-cho.md); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K25`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–120 | 1–120 | 672 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 1–120 | 1–120 | 515 |
| 3 | `app/src/lib/features/review-queue/live-row.ts` | dòng 1–93 | 1–93 | 328 |
| 4 | `docs/phieu/P-K12-loai-cua-muc-can-xem-khi-gop.md` | dòng 24–70 | 24–70 | 530 |
| 5 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 121–183 | 121–183 | 334 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 301–345 | 301–345 | 185 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 32–87 | 32–87 | 227 |
| 8 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 117–133 | 117–133 | 85 |
| 9 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 375–396 | 375–396 | 37 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 250–268 | 250–268 | 62 |
| 11 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 214–233 | 214–233 | 319 |

## Mục tiêu

Gộp «Ông lái đò» vào «Ông Sáu», lõi thấy một quan hệ vượt số cho phép và một mệnh đề cần xem. Mở Cần xử lý: hai việc, mỗi việc nói rõ chuyện gì, bấm thì tới đúng chỗ. Nay câu «Cần xem lại: 1 quan hệ, 1 mệnh đề.» tắt sau 8 giây rồi mất hẳn.

## Bất biến

1. Mở việc nằm trong cùng giao dịch với lượt gộp; Hoàn tác gộp thì việc đang mở của lượt đó tự đóng.
2. Mô-đun nào giữ chỗ lệch thì chính mô-đun đó trả mã lý do và các tên; Wiki không đọc bảng của mô-đun khác, màn ghép câu.
3. Mỗi chỗ lệch chỉ có **một** việc đang mở, kể cả qua nhiều lượt gộp: lượt sau cập nhật việc đó, Hoàn tác lượt sau thì việc về như sau lượt trước.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | «Quan hệ «sư phụ của» vượt số cho phép» mở trang Quan hệ của «Ông Sáu»; việc của mệnh đề mở mệnh đề. Màn đích chưa có thì mở hồ sơ được giữ |
| 2 | Bậc, kỹ năng còn kẹt ở hồ sơ cũ | — | mỗi thứ một việc, nêu tên bậc, tên kỹ năng |
| 3 | Hoàn tác gộp; hoàn tác khi một việc đã «Đánh dấu xong» | — | việc đang mở tự đóng; việc đã xong giữ nguyên |
| 4 | Gộp A vào B, B vào C | — | việc theo hồ sơ đang giữ |
| 3b | Chỗ lệch đã hết: gỡ bớt một «sư phụ», sửa mệnh đề, chuyển bậc; rồi Hoàn tác việc sửa | — | việc tự đóng; Hoàn tác thì mở lại. Việc tác giả tự đóng thì để yên |
| 5 | Tắt Mệnh đề, Quan hệ còn bật | — | việc của mệnh đề ẩn, việc của quan hệ vẫn hiện; bật lại thì hiện đủ |
| 5b | Tắt Quan hệ mà Hệ cấp bậc, cây kỹ năng còn bật; ngược lại | — | việc của quan hệ ẩn theo `wiki.rel`; việc của bậc, kỹ năng ẩn theo `wiki.stat`, hai công cụ riêng |
| 6 | Gửi lại cùng `op_id`; ngắt giữa lượt | trước khi chốt | một bộ việc |
| 7 | Thông báo sau khi gộp | — | «Đã gộp. 2 chỗ cần xem lại.» kèm nút «Xem», mở Cần xử lý chỉ gồm việc của lượt gộp này; chỉ đếm việc đang hiện, không đếm việc của công cụ đang tắt. Thông báo ở yên tới khi bấm, đóng hay rời trang, không tự tắt sau 8 giây |
| 8 | Nhật ký gộp cũ, loại `Unknown` | — | không mở việc, không lỗi |
| 9 | Sao lưu, phục hồi, nhập gói | — | việc đi theo như mọi việc khác |

## Phạm vi sửa

`crates/lilikan-core/src/contracts/profile_merge.rs` (thêm mã lý do và các tên vào mục cần xem; `ReviewItem` thôi là `Copy`), phần gộp ở `m02_wiki/lifecycle.rs`, `m02_wiki/lifecycle/`, `m02_wiki/commands/merge.rs`, `m03_rel/`, `m06_prop/`, `m07_facts/` (chỗ trả mục cần xem; ở ca 3b cả luồng sửa, gỡ, chuyển và Hoàn tác của quan hệ, bậc, kỹ năng, mệnh đề), `crates/lilikan-core/src/foundation/n2_library/review.rs`, `review_commands.rs` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (`item_ids` của `lib_review_list`, `opened_review_ids` ở kết quả `wiki_profile_merge`; phiếu cho phép); `docs/phat-trien/sqlite/danh_muc_ma.toml` (ba loại việc: quan hệ, mệnh đề, bậc và kỹ năng, vì luật ẩn gắn mỗi loại với một công cụ; phiếu cho phép); `crates/lilikan-core/tests/profile_merge*`; `src-tauri/src/wiki.rs`, `library.rs` (`REVIEW_NAMES`, `REVIEW_PLACES` chưa có Quan hệ); `app/src/app/App.svelte`; `app/src/lib/features/review-queue/`, `app/src/lib/features/wiki-browse/` (thông báo), `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Đích của việc:** `review_queue` buộc đích có trong `objects`, mà lượt giữ bậc và lượt học kỹ năng thì không. Việc của bậc, kỹ năng trỏ hồ sơ được giữ (`wiki_profile`); mã của lượt nằm ở `dedupe_key` và `payload`.
- **Nút «Xem»:** lượt gộp trả `opened_review_ids`, «Xem» dùng `item_ids` như [P-F90](P-F90-bao-viec-moi-khi-doi-va-dong-nhieu-viec.md); bên gộp trước thêm `item_ids`, bên sau dùng lại. Không lọc theo hồ sơ: hồ sơ đang có năm việc cũ thì bấm «Xem» ra bảy.
- **Một quan hệ một việc:** `m03_rel` và `m07_facts` có thể cùng báo một quan hệ, mà khóa chống trùng gồm cả `source_part`. Việc loại quan hệ luôn ghi `source_part` là `m03_rel`, mở sau bước bỏ trùng ở `m02_wiki/lifecycle.rs`. Trường mới của `ReviewItem` để `#[serde(default)]` cho nhật ký cũ.
- **Bất biến 3, không migration:** trước khi cập nhật một việc đang mở, lưu ảnh hàng đó vào nhật ký gộp của chính mô-đun; Hoàn tác thì trả lại từ ảnh. Nhật ký cũ không có phần này thì đọc như không có (ca 8).
- Mục cần xem trả mã lý do và các tên để màn ghép câu, không trả câu tiếng Việt từ lõi.
- Nơi đến dùng chung bảng của [P-F67](P-F67-can-xu-ly-mo-dung-cho.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** tự sửa quan hệ hay mệnh đề thay tác giả.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3 đỏ trước khi sửa.
- [ ] Bộ thử gộp của Wiki, Quan hệ, Mệnh đề đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật gộp.

## Bàn giao

Điền trước khi mở PR.
