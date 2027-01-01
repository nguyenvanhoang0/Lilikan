# P-K25 · Gộp hồ sơ xong, mỗi chỗ cần xem lại là một việc ở Cần xử lý

- **Tạo lúc** 2027-01-01 00:50 (UTC+07:00)
- **Ảnh hưởng đến** Gộp hồ sơ, Cần xử lý.
- **Bản sửa của** Không có. Tách 1/1 từ hàng 11 của Phần 2 [P-K22](P-K22-gop-ho-so-giu-du-truong.md) (HD-393) theo mô phỏng [#1708](https://github.com/nguyenvanhoang0/Lilikan/pull/1708): chạm bốn mô-đun, làm riêng gọn hơn. TL sửa 1/1 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0130.md). TL sửa 1/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1230.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N2), Hợp đồng, UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K22](P-K22-gop-ho-so-giu-du-truong.md), [P-F67](P-F67-can-xu-ly-mo-dung-cho.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K25`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–120 | 1–120 | 672 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 1–120 | 1–120 | 515 |
| 3 | `app/src/lib/features/review-queue/live-row.ts` | dòng 1–93 | 1–93 | 328 |
| 4 | `docs/phieu/P-K12-loai-cua-muc-can-xem-khi-gop.md` | dòng 24–70 | 24–70 | 530 |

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
| 5b | Tắt Quan hệ | — | việc của quan hệ, bậc, kỹ năng ẩn theo công cụ của nó |
| 6 | Gửi lại cùng `op_id`; ngắt giữa lượt | trước khi chốt | một bộ việc |
| 7 | Thông báo sau khi gộp | — | «Đã gộp. 2 chỗ cần xem lại.» kèm nút «Xem», mở Cần xử lý đã lọc theo hồ sơ này |
| 8 | Nhật ký gộp cũ, loại `Unknown` | — | không mở việc, không lỗi |
| 9 | Sao lưu, phục hồi, nhập gói | — | việc đi theo như mọi việc khác |

## Phạm vi sửa

`crates/lilikan-core/src/contracts/profile_merge.rs` (thêm câu mô tả vào mục cần xem), phần gộp ở `m02_wiki/lifecycle/`, `m03_rel/`, `m06_prop/`, `m07_facts/` (chỉ chỗ trả mục cần xem), `crates/lilikan-core/src/foundation/n2_library/review.rs` và bộ thử; `docs/phat-trien/sqlite/danh_muc_ma.toml` (ba loại việc: quan hệ, mệnh đề, bậc và kỹ năng, vì luật ẩn gắn mỗi loại với một công cụ; phiếu cho phép); `src-tauri/src/wiki.rs`; `app/src/lib/features/review-queue/`, `app/src/lib/features/wiki-browse/` (thông báo), `app/src/lib/bridge/`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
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
