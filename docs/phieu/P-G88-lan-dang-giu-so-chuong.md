# P-G88 · Lần đăng nhớ số Chương lúc đăng (lõi và lệnh)

- **Tạo lúc** 2027-01-01 10:40 (UTC+07:00)
- **Ảnh hưởng đến** lần đăng, Tiến độ, hộp Dời Chương.
- **Bản sửa của** Không có. Nhắc lại ở [đối chiếu mục đích 1/1 10:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1010-tien-do-dang.md); [báo cáo định kỳ 29/12 23:30](https://github.com/nguyenvanhoang0/Lilikan/tree/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29), mục 7. Đặc tả 02/12 §3.3: «Chương đã đăng giữ số đã đăng trong bản ghi lần đăng». TL sửa 1/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1130.md). TL sửa 1/1 theo mô phỏng [#1829](https://github.com/nguyenvanhoang0/Lilikan/pull/1829). TL sửa 31/12 theo mô phỏng [#1829](https://github.com/nguyenvanhoang0/Lilikan/pull/1829). TL sửa 1/1 theo mô phỏng [#1842](https://github.com/nguyenvanhoang0/Lilikan/pull/1842). TL sửa 31/12 theo mô phỏng [#1842](https://github.com/nguyenvanhoang0/Lilikan/pull/1842).

- **Làn** D · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Schema, Hợp đồng · **Mô phỏng** #1842 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-G22](P-G22-lan-dang-dung-ban-va-sua-duoc.md) đã gộp #1478); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**9 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G88`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m09_pub/0001_khoi_tao.sql` | dòng 25–75 | 25–75 | 310 |
| 2 | `docs/phat-trien/sqlite/workspace/m09_pub/0003_bo_lan_dang.sql` | dòng 1–6 | 1–6 | 86 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/batch.rs` | dòng 1–140 | 1–140 | 440 |
| 4 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 74–79 | 74–79 | 154 |
| 5 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 175–260 | 175–260 | 257 |
| 6 | `crates/lilikan-core/src/modules/m09_pub/snapshot.rs` | dòng 117–175 | 117–175 | 222 |
| 7 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 200–255 | 200–255 | 191 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 620–662 | 620–662 | 231 |
| 9 | `app/src/lib/features/progress/StoryProgress.svelte` | dòng 60–110 | 60–110 | 154 |

## Mục tiêu

Chương «Cầu Bến Gió» đăng ngày 01/12 khi là Chương 12. Tháng sau chèn thêm hai Chương, nay nó là Chương 14. Mở lần đăng: «Chương 12 lúc đăng». Hộp Dời đã hứa Chương đã đăng «vẫn theo số của bản đã đăng», nhưng kho chưa có chỗ nào ghi số đó. Lần đăng nào ghi trước phiếu này thì không lấy lại được số.

## Bất biến

1. Số ghi lúc đăng không đổi khi dời, gom, chia, cất Chương, hay khi đổi cách đánh số.
2. Không biết thì để trống, không đoán bằng số hiện nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Ngoại truyện; Chương không số | giữ cả dãy («Ngoại truyện 2»); trống, không phải 0 |
| 3 | Ghi nhiều Chương một lượt; đăng lại | mỗi lần ghi có số của lúc ghi |
| 3b | Đăng Chương 12 ngày 01/12, chèn hai Chương, tới 05/12 mới ghi; nhập 32 Chương đã đăng từ trước | lưu số lúc ghi; ngày đăng **trước** ngày ghi thì màn viết «Chương 14 lúc ghi 05/12», không viết «lúc đăng» |
| 4 | Lần đăng cũ chưa có số | trống; màn không ghi gì |
| 5 | Sửa ngày, liên kết, bản; bỏ rồi lấy lại lần đăng | số giữ nguyên |
| 6 | Đặt số Chương đầu tiên là 41 ([P-G69](P-G69-hop-cai-dat-cua-truyen.md)) | số đúng như đang hiện; bên gộp sau nối |
| 7 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; gói cũ | theo lần đăng; gói cũ đọc như ca 4 |
| 8 | Gửi lại cùng `op_id` sau khi Chương đã đổi số | kết quả cũ, số cũ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/` gồm codec, và bộ thử; **một** migration ở `docs/phat-trien/sqlite/workspace/m09_pub/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `pub_record_list` và `pub_story_progress_get`, phiếu cho phép), `crates/lilikan-core/src/foundation/n2_library/chapter.rs` (một trường); `src-tauri/src/` (tệp lệnh Đăng) nếu cần; `app/src/lib/features/progress/` (một dòng ở hàng lần đăng, chỉ khi số khác nay), `app/src/lib/bridge/`, `app/tests/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Hai cột trống được:** `recorded_series` (chữ: `main` cho dãy chính, mã loại Chương cho dãy riêng) và `recorded_chapter_no` (số nguyên). Tên cột **không** được kết thúc bằng `_id`: `codec.rs` và `codec/load.rs` ép mọi khóa như vậy thành UUID; cột số cần một nhánh riêng (nay mọi khóa lạ phải là chữ, số nguyên bị từ chối `io.unreadable`), và cả hai vào `OPTIONAL_FIELDS`.
- Số lấy từ `read_chapters` của N2, trong cùng giao dịch ghi; không viết phép đếm thứ hai. N2 chưa trả loại dãy thì thêm một trường vào `Chapter` (`#[ts(optional)]`, để ba chỗ dựng `SampleChapter` ở cầu mẫu không phải đổi). Chương đang ở Lưu trữ không có số: để trống cả hai (Bất biến 2).
- **Lệnh đọc:** màn Tiến độ chỉ gọi `pub_story_progress_get`, nên `StoryRecord` thêm hai trường trên cùng `recorded_utc_ms`, `tz_offset_min`; `pub_record_list` thêm hai trường số. Ca 3b so ngày địa phương theo `tz_offset_min` của chính lần đăng.
- **Ca 3:** nay chưa hàm nào ghi loại `republish`; mọi lượt ghi đi qua `insert_publication`, nên đặt ở đó.
- **Tên loại:** `StoryRecord` và `PubRecord` trả thêm `recorded_series_name`, nối `chapter_kinds` theo Truyện và `recorded_series` lúc đọc, nên theo tên đang dùng; loại đã xóa, hay dãy chính, thì trống. Màn: dãy chính ghi «Chương 12», trống thì chỉ ghi số. Màn Tiến độ vẫn một lượt đọc.
- Trống thì không ghi khóa vào gói, để bản app cũ còn đọc được.
- [P-F57](P-F57-ghi-lan-dang-dung-ban.md) (#1725), [P-G61](P-G61-chuong-da-sua-sau-khi-dang.md) sửa cùng phần: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương.
- **Ngoài miền:** sửa số này bằng tay.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lịch đăng.

## Bàn giao

Điền trước khi mở PR.
