# P-G98 · Ngừng tay 3 phút mới thôi tính là đang viết, tác giả chỉnh được

- **Tạo lúc** 2027-01-01 20:10 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết: số phút viết, mục tiêu theo phút.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 20:08, câu 55 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). [đối chiếu mục đích 1/1 9:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0914-muc-tieu-hanh-trinh.md), MD-346. TL sửa 1/1 theo mô phỏng [#1893](https://github.com/nguyenvanhoang0/Lilikan/pull/1893). TL sửa 1/1 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2030.md). TL sửa 2/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0930.md). [kiểm định mã nguồn 2/1 9:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0948.md), mục 1. [đối chiếu mục đích 2/1 11:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1117-muc-tieu-hanh-trinh.md), MD-424; câu cho TL ở báo cáo duyệt [#1923](https://github.com/nguyenvanhoang0/Lilikan/pull/1923).

- **Làn** D · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N6), Hợp đồng, UI/UX · **Mô phỏng** #1893 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-F51](P-F51-muc-tieu-theo-ky.md) đã gộp #1714); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**7 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G98`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 20–60 | 20–60 | 181 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 330–345 | 330–345 | 59 |
| 3 | `src-tauri/src/tests/activity.rs` | dòng 88–135 | 88–135 | 141 |
| 4 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 74–92 | 74–92 | 498 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 441–469 | 441–469 | 103 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/configuration/local.rs` | dòng 205–221 | 205–221 | 87 |
| 7 | `src-tauri/src/journal.rs` | dòng 265–280 | 265–280 | 82 |

## Mục tiêu

Sửa bài kiểu đọc hai phút, sửa mười giây, ngồi hai giờ: Hành trình viết ghi gần đủ hai giờ. Nay chỉ ghi 9 phút, vì ngừng tay quá một phút là thôi tính. Ai muốn chặt hơn hay rộng hơn thì đổi số phút ở Cài đặt.

## Bất biến

1. Đổi số phút chỉ áp dụng từ lúc đổi: số phút đã ghi, mục tiêu của kỳ đã qua giữ nguyên.
2. Chỉ tính giữa hai lần gõ trong cùng một bài; rời bài, đóng app, máy ngủ thì không tính, như nay.
3. Đổi số phút không làm mất phần đang đo dở của buổi đang viết.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu, mặc định 3 phút | — | các khoảng đọc 2 phút được tính; nghỉ 4 phút thì không tính phút nào của khoảng đó, như luật nay |
| 2 | Cài đặt › Dữ liệu › «Hoạt động trên máy này», ô số ở câu «Ngừng tay quá [3] phút thì thôi tính là đang viết» | — | nhận số nguyên từ 1 đến 10; ngoài khoảng, trống hay chữ thì báo ngay ở ô, không ghi; lệnh gửi 0 hay 500 thì lõi trả `input.invalid`. Có dòng phụ «Áp dụng từ bây giờ. Số phút đã ghi giữ nguyên.» |
| 2b | Đặt 5 phút, rồi mở hộp «Mục tiêu viết…» và phần cách đọc của Sản lượng | — | hai chỗ ghi «Ngừng tay quá 5 phút thì khoảng đó không tính», đổi ngay khi số đổi; cạnh Sản lượng có «Số phút đã ghi trước khi đổi giữ cách tính cũ». Nay số ở câu này ghi cứng lúc dựng app (`activeTimeText`) |
| 3 | Đổi từ 3 sang 5 khi một Chương đang mở, gõ tiếp sau 4 phút | giữa lượt ghi | khoảng 4 phút đó được tính; phần đo trước lúc đổi còn nguyên |
| 4 | Đúng 3 phút; 3 phút 1 giây | — | tính; không tính |
| 5 | Máy ngủ, đổi đồng hồ, sang ngày khác trong khoảng ngừng | — | như nay |
| 6 | Đang tắt ghi; kho chỉ đọc | — | ô mờ kèm lý do |
| 6b | Lõi im lặng lúc mở tab «Hoạt động trên máy này»; lúc tắt ghi; cả lượt đọc lại sau đó cũng im lặng | — | hết hạn chờ thì báo «chưa rõ đã lưu chưa» (`op.timeout`) kèm «Thử lại» cùng `op_id`; công tắc về đúng giá trị đọc được; không ô nào khóa mãi. Nay công tắc nằm ở «tắt», mọi ô khóa, không câu nào báo, trong khi app có thể vẫn đang ghi |
| 7 | Kho đã dùng từ trước, chưa từng đặt số này | — | dùng 3 phút từ lần mở app sau khi cập nhật, không tính lại dữ liệu cũ |
| 8 | Sao lưu, phục hồi sang máy khác | — | thay kho hỏng trên cùng máy thì giữ số đã đặt; máy khác hay kho mới thì dùng 3 phút. Số phút đã ghi vẫn về đủ |
| 9 | Mục tiêu theo phút, số phút hôm nay ở thanh trạng thái | — | tăng đúng theo cách tính mới, không lùi |
| 9b | Viết liền 55 phút, phiên chưa khép: mục tiêu theo phút ở thanh trạng thái vẫn «0 / 60», trong khi Sản lượng ghi 55 (MD-424) | — | mục tiêu theo phút cộng cả phiên đang mở, cùng hàm với Sản lượng; hai nơi cùng số, khép phiên không nhảy, không lùi. Bỏ câu «Buổi đang viết được cộng sau khi kết thúc.» ở hộp. Mục tiêu theo **phiên** vẫn đợi khép. Ca `an_open_session_reads_the_same_once_it_is_closed` đổi kỳ vọng |
| 9c | Phút của bản thảo độc lập sau khi hết hạn giữ chi tiết ([P-C44](P-C44-bon-cho-quy-tac-chep-doi-o-loi.md) ca 8b, 8d) | — | vẫn tách được theo bài, vì `act_session_day_scope_totals` còn: hiện số, không để trống; trừ phiên cũ chưa tách phạm vi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/` (bộ ghi phiên, cấu hình) và bộ thử; bộ thử của `m08_journey/` (chỗ dựng `Observation`); `src-tauri/src/journal.rs`, `src-tauri/src/journal/`, `configuration.rs` và bộ thử; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (`cap_thao_tac_tich_cuc` thành 180 giây; hai số nhỏ nhất, lớn nhất), `docs/phat-trien/sqlite/danh_muc_ma.toml` (một khóa); hai tệp này phiếu cho phép; `app/src/lib/features/journey/` (ca 2b), `app/src/lib/workspace/`, `app/src/lib/features/settings-general/` (ca 6b), `app/src/lib/features/settings/` (thành phần của mục «Hoạt động trên máy này» do P-F51 dựng), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Khóa `journal.active_gap_min` ở `[setting.local]`: `int`, mặc định 3, từ 1 đến 10. Trên 10 thì chạm ngưỡng rảnh 15 phút của phiên sử dụng. Mặc định phải khớp `cap_thao_tac_tich_cuc`: bộ thử sẵn có so hằng với tham số, thêm phép so với khóa.
- Bộ ghi nay dùng hằng `ACTIVE_GAP_MS`. Đổi thành giá trị đi kèm mỗi lần quan sát, như `recording_enabled` ở `Observation`, để lượt đổi có hiệu lực đúng lúc.
- **Khoảng 1 đến 10** kiểm ở `configuration/local.rs` (`matches_setting`), nên lệnh đặt và lượt chép thiết lập máy cùng theo; không đổi khuôn danh mục.
- **Lúc đổi có hiệu lực:** đẩy mốc đổi vào kênh ghi như `journal.enabled` của P-F51, để thao tác trước lúc đổi vẫn tính theo số cũ dù tới muộn.
- Hồ sơ Wiki dùng chung ngưỡng này (`is_active_pair`), như nay.
- Tăng `rule_version` của nhật ký lên 2 cho phần ghi từ phiếu này, để sau còn phân biệt (17 §6.6).
- **Ca 6b:** `RecordingSettings.svelte` đang chép tay phần gửi thiết lập của `settings-general/live.ts` mà thiếu hạn chờ ở lượt đọc. Tách phần đọc, ghi có hạn chờ và gửi lại xuống `app/src/lib/workspace/`, hai màn cùng gọi; ca thử giữ câu trả lời rồi tua đồng hồ.
- Lời giải thích ngắn cạnh ô: số lớn hơn thì lúc đọc lại, nghĩ câu cũng được tính; rời bàn ít phút cũng vậy.
- Đặc tả 09 và 17 TL đã sửa cùng lượt viết phiếu này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** tính lại phút của dữ liệu cũ; số riêng cho từng Truyện; tự đoán đang đọc hay rời bàn.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi ngưỡng cụm gõ, ngưỡng tách phiên.

## Bàn giao

Đã đọc 7/7, và báo cáo mô phỏng #1893. PR #1991.

**Cách làm**

- `Observation` có thêm `active_gap_ms`. Bộ ghi so cặp theo ngưỡng của lượt gõ sau.
- Đổi số gửi `Signal::ActiveGapChanged`. Luồng nhật ký nhớ từng mốc đổi và tra ngưỡng theo lúc gõ thật, nên dấu tới muộn vẫn theo số cũ, kể cả khi lượt sao lưu đã xả cửa sổ.
- Khoảng 1 đến 10 kiểm ở `matches_local_setting`; lệnh đặt và lượt chép thiết lập máy cùng dùng.
- `workspace/local-setting.ts`: đọc, ghi có hạn chờ cho hai màn Cài đặt. `workspace/active-gap.svelte.ts`: số phút dùng chung, hai câu ở ca 2b đổi ngay.
- Ca 9b: mục tiêu theo phút gọi thẳng `output_minutes` của Sản lượng, bỏ câu truy vấn riêng.
- Không rõ kết quả mà đọc lại thấy kho đã mang đúng giá trị vừa chọn thì coi là đã lưu, không báo.

**Đổi kỳ vọng ở bộ thử cũ** (ngưỡng 1 phút thành 3 phút): `monotonic_time_controls_active_and_typing_thresholds`, `c17_day_without_an_active_pair_has_a_measured_zero`, `only_close_edits_of_the_same_profile_are_measured`, `c17_clean_session_measures_zero_for_edits_181_seconds_apart` (tên cũ có 61), `an_open_session_reads_the_same_once_it_is_closed` (ca 9b), câu ở `period-goal.spec.js`, `sample-goals.test.js`.

**Ngoài Phạm vi sửa**

- `m08_journey/goal_progress.rs`, `output.rs`: ca 9b.
- `app/src/lib/editor/word-count.test.js`: ca này buộc bảng đếm tiếng bằng `rule_version` của nhật ký. Luật đếm không đổi, nên ca tra bảng «bản nhật ký → bản luật đếm»; bản mới chưa khai thì đỏ.
- `app/src/lib/samples/workspace.json`: phiên mẫu theo bản 2.

**Ca 9c chưa xong phần của P-C44.** Trên `main`, phút của bản thảo độc lập vẫn còn sau khi dọn chi tiết (ca hồi quy `draft_minutes_stay_after_the_detail_is_pruned`). Chỗ để trống phút nằm ở `DraftTime::follows_doc` của #1923, chưa gộp. Sau khi gộp: bài có hàng ở `act_session_day_scope_totals` thì theo bài, chỉ phiên cũ chưa tách mới `drafts_untimed`.

**Câu hỏi cho TL**

1. Ca 6b lúc mở tab: chưa ghi gì nên báo câu `op.timeout` sẵn có, không nói «chưa rõ đã lưu chưa». Câu đó chỉ dùng khi ghi. Được không?
2. Ô số mờ theo công tắc Thư viện. Chỉ tắt riêng một Truyện thì ô vẫn đổi được, vì số dùng chung cả máy.
3. Ca 9c: làm trong PR này sau khi #1923 gộp, hay để phiếu sau?

**Chỗ lệch bản sao:** bản sao chưa vẽ ô này; dựng theo chữ của phiếu. Phần hình ở `docs/phat-trien/no-hinh/P-G98.md`.

**Người kiểm còn lại:** thử trên Windows với kho thật.
