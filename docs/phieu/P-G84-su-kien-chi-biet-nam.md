# P-G84 · Sự kiện chỉ biết năm thì app nhớ là chỉ biết năm (lõi và lệnh)

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** sự kiện, hai mốc gốc, trục thế giới.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 51 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). [Đối chiếu mục đích 1/1 4:17](https://github.com/nguyenvanhoang0/Lilikan/tree/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01). Thay điều chốt 28/12 ở [P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) là không nhớ cách nhập. Khuôn: [P-G07](P-G07-lich-chi-ghi-toi-bac-da-biet.md). TL sửa 1/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0730.md). TL sửa 31/12 theo mô phỏng [#1796](https://github.com/nguyenvanhoang0/Lilikan/pull/1796). TL sửa 1/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1130.md).

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N5), Hợp đồng · **Mô phỏng** #1796 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-G07](P-G07-lich-chi-ghi-toi-bac-da-biet.md) đã gộp) ([P-E63](P-E63-lenh-tauri-su-kien-va-moc-goc.md) đã gộp) ([P-G10](P-G10-nhan-lich-dung-nam-dung-ten-bac.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**15 mục · khoảng 5.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G84`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m05_cal/event_time.rs` | dòng 1–174 | 1–174 | 644 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/extent.rs` | dòng 1–40 | 1–40 | 240 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/event_list.rs` | dòng 1–230 | 1–230 | 1.042 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/origins.rs` | dòng 1–121 | 1–121 | 499 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/reader.rs` | dòng 78–175 | 78–175 | 363 |
| 6 | `docs/phieu/P-G07-lich-chi-ghi-toi-bac-da-biet.md` | dòng 34–75 | 34–75 | 877 |
| 7 | `crates/lilikan-core/src/modules/m05_cal/package/load.rs` | dòng 370–384 | 370–384 | 30 |
| 8 | `crates/lilikan-core/src/modules/m05_cal/package/load.rs` | dòng 428–475 | 428–475 | 74 |
| 9 | `crates/lilikan-core/src/modules/m05_cal/package/records.rs` | dòng 90–135 | 90–135 | 158 |
| 10 | `crates/lilikan-core/src/modules/m05_cal/package/storage.rs` | dòng 133–202 | 133–202 | 205 |
| 11 | `crates/lilikan-core/src/modules/m05_cal/marks.rs` | dòng 111–135 | 111–135 | 111 |
| 12 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 560–600 | 560–600 | 204 |
| 13 | `crates/lilikan-core/src/modules/m05_cal/commands/events.rs` | dòng 53–95 | 53–95 | 180 |
| 14 | `crates/lilikan-core/src/modules/m05_cal/commands/origins.rs` | dòng 13–84 | 13–84 | 345 |
| 15 | `crates/lilikan-core/src/contracts/calendar.rs` | dòng 162–202 | 162–202 | 213 |

## Mục tiêu

Ghi sự kiện «Vỡ đê» năm 812, và mốc «Truyện bắt đầu» là ngày 40 năm 812. App hiện «năm 812», và trả lời «chưa rõ» cho câu «trước truyện hay không». Nay app coi là 0 giờ ngày 1 tháng 1, ghi luôn «trước truyện», và báo trái thứ tự với một sự kiện ngày 10 mà tác giả nói là xảy ra trước Vỡ đê.

## Bất biến

1. Như Bất biến 1, 2 của P-G07, cho mốc đầu, mốc cuối của sự kiện, và cho hai mốc gốc: bậc chưa nhập là chưa biết; mỗi mốc là một khoảng.
2. Chưa đủ căn cứ thì không kết luận: không báo trái giờ, không ghi «trước truyện».
3. Mốc đủ tới phút, và mọi hàng cũ, cho kết quả như nay.
4. So không đọc lịch.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Vỡ đê năm 812, mốc truyện năm 813; mốc truyện chỉ ghi «năm 812» | trước truyện; chưa rõ |
| 3 | «Trận lụt» (ngày 10 năm 812) **trước** «Vỡ đê» (năm 812); «Trận lụt» năm 813 trước «Vỡ đê» năm 812 | không trái; trái, kèm đường đi như nay |
| 4 | Hai sự kiện **đồng thời**: năm 812 và ngày 40 năm 812; năm 812 và năm 813 | không trái; trái |
| 5 | «Trước truyện» suy qua thứ tự bắc cầu với sự kiện có giờ chưa đủ bậc | chỉ suy từ sự kiện đã chắc chắn trước, hay sau; **mọi** sự kiện còn chưa rõ đều được suy, kể cả sự kiện có giờ (nay chỉ suy cho sự kiện chưa có giờ); suy ra hai chiều trái nhau thì để trống |
| 6 | Xếp danh sách: Vỡ đê (năm 812), một sự kiện ngày 1 tháng 1 năm 812 đủ phút | theo đầu khoảng; bằng nhau thì mốc đủ phút trước, thứ tự cố định |
| 7 | Đầu «năm 812», cuối «năm 812»; cuối sớm hơn hẳn đầu | nhận; `input.invalid` |
| 8 | Ghi «năm 812» rồi ghi đúng 0 giờ ngày 1 tháng 1 năm 812; ghi lại y như cũ | là hai giá trị khác nhau, có ghi; không ghi, không phát |
| 9 | Hỏi sự kiện trong một khoảng phút (`events_in_range`) | trả khi khoảng của sự kiện **chạm** khoảng hỏi, kèm độ dài |
| 9b | `events_get` một sự kiện chỉ biết năm | trả cả độ dài; thiếu thì P-K01 ca 2c đọc sai |
| 10 | Thiếu bậc ở giữa (năm và ngày, không tháng) | `input.invalid`, như ca 8 của P-G07 |
| 11 | Hoàn tác đổi giờ; đổi mốc gốc | trả đúng cả độ dài |
| 12 | Nhãn | «năm 812», không «1 tháng 1 năm 812»: dùng hàm nhãn theo độ dài của [P-G10](P-G10-nhan-lich-dung-nam-dung-ten-bac.md) |
| 13 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; gói cũ | đủ; coi là chính xác tới phút |
| 14 | 1.000 sự kiện | không chậm hơn nay quá 20%; ghi số đo |
| 15 | Ghi giờ sự kiện, hai mốc gốc bằng ngày của lịch; bằng Thời gian thế giới | kho nhớ cách nhập của từng mốc, để [P-G87](P-G87-sua-lich-doi-ten-thang-giu-ngay.md) biết mốc nào đi theo lịch; mốc cũ coi là theo phút. Sự kiện dùng giá trị `calendar` sẵn có của `coordinate_kind` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` gồm phần gói, và bộ thử; `contracts/calendar.rs`, bản giả, mô tả và JSON Schema của `lich.v1`; **một** migration ở `docs/phat-trien/sqlite/workspace/m05_cal/`; `src-tauri/src/calendar.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `cal_event_time_set`, `cal_event_list`, `cal_origin_get`, `cal_origin_set`; phiếu cho phép); `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Không lệnh mới, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Cột `length_min` ở `cal_world_points`; `world_start_length_min`, `narrator_length_min` ở `cal_story_origins`. Trống là chính xác tới phút. Cách nhập, cách tính và phép so dùng lại `marks.rs`, `extent.rs`; phép kiểm bậc liền nhau là `marks::mark_extent`, đã dùng chung được; `sent_length` ở `scene_times.rs` dời ra cạnh đó. Gửi độ dài kèm mốc theo lịch thì `input.invalid`, như P-G07.
- **Khoảng có độ dài không tính điểm cuối** (`[đầu, đầu + dài)`), ở mọi phép so: «đồng thời» và `events_in_range`. «Năm 812» và 0 giờ ngày 1/1/813 là không chạm. Hai mốc đủ phút giữ phép so cũ: bằng giờ nhau mà ghi «trước» thì vẫn trái.
- Tên trường: `start_length_min`, `end_length_min`, `world_start_length_min`, `narrator_length_min`.
- `EventTime` và `StoryOrigins` mang độ dài của từng mốc; mốc gửi bằng phút thì màn gửi độ dài, mốc theo lịch thì lõi tự tính, như `SceneTimeInput`.
- `before_story`: `true` khi sự kiện `is_before` mốc truyện; `false` khi mốc truyện `is_before` sự kiện **hoặc** hai mốc đủ phút bằng nhau; còn lại trống.
- Giờ cuối của sự kiện có độ dài thì khoảng kéo tới hết bậc đó.
- `lich.v1`: **cả** `WorldEvent` lẫn `EventTime` của hợp đồng (`contracts/calendar.rs`, khác kiểu cùng tên ở `m05_cal`) thêm hai trường độ dài, tùy chọn, giữ `v1`.
- [P-K01](P-K01-du-kien-theo-moc-the-gioi.md) neo dữ kiện theo sự kiện: sự kiện chưa đủ bậc thì so như một khoảng (ca 2b của phiếu đó). Bên gộp sau nối.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06; bốn mẫu lịch.
- **Ngoài miền:** «khoảng», «ước lượng», chữ tự do; ngưỡng nhảy thời gian ([P-G53](P-G53-khoang-nhay-thoi-gian.md)).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3, 4, 5, 8, 9 đỏ trước khi sửa. Bộ thử của P-M90, P-M98, P-M99, P-E63 đạt; đổi kỳ vọng chỉ ở ca coi bậc trống là 0, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1835 đã duyệt Đạt.

## Không làm

Màn Sự kiện.

## Bàn giao

- **Đã đọc** 15/15. Đọc thêm: phần lệnh, gói, bộ thử của M5 (phải sửa); mô phỏng #1796.
- **Đã xong:** Vỡ đê «năm 812» hiện «năm 812», «trước truyện» để trống khi chưa đủ căn cứ, không báo trái oan. Migration `0004_do_dai_gio_su_kien.sql`. Độ dài và cách nhập đi đủ kho, gói, Hoàn tác, `lich.v1`.
- **Điểm nối:**
  - Phép so ở `extent.rs` (`is_before`, `is_not_before`, `Span::touches`); quy đổi mốc ở `marks::PlacedMark`.
  - P-G87 đọc cách nhập ở `cal_world_points.coordinate_kind` và `cal_story_origins.world_start_coordinate_kind`, `narrator_coordinate_kind`: `calendar` là theo lịch, còn lại là theo phút.
  - P-K01 đọc `start_length_min`, `end_length_min` ở `events_get`.
- **Đã chọn:**
  - Hai cột cách nhập của mốc gốc là tên mới, ghép từ `coordinate_kind` sẵn có, vì phiếu không đặt tên.
  - Lệnh đọc chỉ trả phút, nên mốc `w` gửi lại đúng phút và độ dài đang lưu thì giữ cách nhập.
  - `sent_length` dùng chung nhưng để nguyên ở `scene_times.rs`: dời đi thì Mục lục đọc của P-G39 trỏ ra ngoài tệp và CI đỏ, mà phiếu đó đang được sửa ở #1819.
  - Ở các lệnh, độ dài vắng khi mốc chính xác, để gói tin 1.000 sự kiện còn dưới 500.000 byte (P-E63). `lich.v1` thì luôn trả.
  - Sự kiện «năm 812» ghi **trước** 0 giờ ngày 1/1/812: theo đúng `is_before` của phiếu thì chưa kết luận, không báo trái.
- **Kiểm:** đủ bộ lệnh ở `AGENTS.md` đạt. `cargo test`: 5.939 ca đạt; ba ca `p_c13_round_*` đỏ khi chạy bằng root, đạt khi chạy lại bằng tài khoản thường. `node --test`: 723 ca đạt. Chưa chạy Playwright: không màn nào đổi.
- **Số đo (ca 14):** đọc 1.000 sự kiện, bản debug: 153 ms trước, 163 ms sau (chậm hơn 7%).
- **Bộ thử cũ đổi kỳ vọng**, đều vì mốc chỉ nhập tới giờ nay là khoảng một giờ: `an_archived_event_comes_back_whole_after_a_restart`, `origins_are_undone_from_what_was_read` (P-E63). `matches_brute_force` (P-M90) mở rộng cho mốc chưa đủ bậc.
- **Phiếu kế:** P-G87, P-K01. **Tiêu hao:** 1 phiên; không đo được hạn mức.

**Câu hỏi cho TL:** Hoàn tác về một mốc nhập theo lịch thì có cần nhớ lại là «theo lịch» không? Nay màn gửi lại phút và độ dài, nên mốc về đúng chỗ nhưng kho ghi là theo phút, và P-G87 sẽ không dời nó khi sửa lịch. Phiếu không có trường để màn gửi cách nhập. Đề xuất: P-G87 thêm trường đó vào `cal_event_list`, `cal_event_time_set` và hai lệnh mốc gốc.

**Đóng phiếu (TL, 2/1):** PR #1835 đã gộp vào `main` qua PR ghép #1902. Sự kiện chỉ biết năm đặt được, và xếp đúng trong năm đó.
