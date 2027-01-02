# P-G60 · Xóa được toàn bộ nhật ký viết trên máy này

- **Tạo lúc** 2026-12-31 09:00 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt, Hành trình viết.
- **Bản sửa của** Không có. Chủ dự án chốt 31/12 08:53, câu 11 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md): bản đầu có, hỏi lại trước khi xóa. TL sửa 31/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0930.md). TL sửa 31/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1130.md). TL sửa 1/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1230.md). TL sửa 1/1 theo mô phỏng [#1853](https://github.com/nguyenvanhoang0/Lilikan/pull/1853). TL sửa 1/1 theo mô phỏng [#1862](https://github.com/nguyenvanhoang0/Lilikan/pull/1862). TL sửa 1/1 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1830.md). TL sửa 2/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0930.md). TL sửa 2/1 theo [đối chiếu mục đích 2/1 21:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/2117-rieng-tu.md), MD-458.

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N6), Hợp đồng, UI/UX · **Mô phỏng** #1862 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md) đã gộp #1679) ([P-F51](P-F51-muc-tieu-theo-ky.md) đã gộp #1714); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G60`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql` | dòng 1–100 | 1–100 | 578 |
| 2 | `docs/phat-trien/sqlite/journal/m08_journey/0001_khoi_tao.sql` | dòng 1–68 | 1–68 | 375 |
| 3 | `src-tauri/src/journal.rs` | dòng 1–140 | 1–140 | 695 |
| 4 | `docs/phat-trien/sqlite/so_chu_so_huu.toml` | dòng 907–1002 | 907–1002 | 191 |
| 5 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 290–333 | 290–333 | 1.108 |
| 6 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 420–468 | 420–468 | 227 |
| 7 | `src-tauri/src/journal.rs` | dòng 222–250 | 222–250 | 99 |
| 8 | `src-tauri/src/journal/worker.rs` | dòng 65–166 | 65–166 | 696 |

## Mục tiêu

Cài đặt › Dữ liệu › «Hoạt động trên máy này» › «Xóa toàn bộ nhật ký viết…». Hộp nêu: 214 phiên từ 03/02 đến hôm nay, 58 ghi chú phiên, 12 việc ghi tay sẽ mất hẳn; mục tiêu, cột mốc và mọi chữ trong truyện còn nguyên. Bấm «Xóa nhật ký»: Hành trình viết trở về lúc chưa có gì.

## Bất biến

1. Không chạm chữ, lịch sử phiên bản, mục tiêu, cột mốc, tiến độ hay thiết lập nào, trừ hai khóa của chính lượt xóa: giờ xóa (ca 9b) và dấu «chưa dọn xong».
2. Xóa hết hoặc không xóa gì: một giao dịch.
3. Dữ liệu đã xóa không còn đọc được trong tệp nhật ký, kể cả phần trang trống và tệp WAL.
4. Chỉ xóa khi tác giả bấm ở hộp xác nhận; nút xóa không phải nút chọn sẵn, Enter ngay khi hộp mở không xóa.
5. Không lượt nào sau đó tự đưa nhật ký cũ về.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu, chuột và chỉ bàn phím | — | như Mục tiêu |
| 2 | Đang mở một Chương để viết | — | phiên đang mở bỏ cùng, phiên mới tính từ lúc xóa; chữ chưa lưu và con trỏ còn nguyên |
| 3 | Mục tiêu hôm nay đang «600 / 800» | — | về «0 / 800»; các kỳ đã qua ghi «Không có nhật ký», không ghi hụt |
| 3b | Mục tiêu 3.000 tiếng mỗi tuần, xóa nhật ký vào thứ Năm, chưa tắt ghi lần nào | — | tuần này ghi «đã trừ 3 ngày không có nhật ký»; ngày cũ ghi «Không có nhật ký»; không nơi nào nói «tắt ghi» |
| 4 | Đang tắt ghi | — | xóa được, vẫn tắt |
| 4b | Xóa giữa lúc gõ, gõ tiếp 200 tiếng | — | Sản lượng ghi 200, bộ ghi không kẹt |
| 5 | Nhật ký trống: không còn hàng nào ở mọi bảng sẽ bị xóa | — | nút mờ, «Chưa có nhật ký nào» |
| 5b | Mới chỉ viết ở hồ sơ Wiki, chưa có phiên nào | — | xóa được; hộp có dòng «chữ viết ở hồ sơ Wiki» |
| 6 | Bị ngắt giữa lúc xóa; hết ổ đĩa | trước và sau commit | như chưa xóa, hoặc đã xóa hết |
| 7 | Bấm xóa, mất phản hồi, gửi lại cùng `op_id` | — | không xóa phần viết sau lần đầu |
| 8 | Bản sao lưu cũ có nhật ký | — | hộp nói «Các bản sao lưu đã có vẫn giữ nhật ký cũ»; bản tạo sau đó không có phần đã xóa |
| 8b | Tắt «Đưa nhật ký vào bản sao lưu kho» khi nơi lưu còn bản có nhật ký | — | cạnh công tắc thêm câu của ca 8, cùng một khóa dịch: «Các bản sao lưu đã có vẫn giữ nhật ký cũ.»; hết bản như vậy thì câu tự mất. Xét bằng tình trạng nhật ký `vault_backup_list` đã trả. Không sửa, không xóa bản cũ |
| 9 | Phục hồi một bản cũ có nhật ký | — | kho phục hồi có nhật ký của bản đó ([P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md)); kho đang viết không đổi |
| 9b | Xóa xong, tuần sau tệp nhật ký hỏng hay mất | — | bản làm việc nhớ **giờ xóa** (không chỉ dấu trong tệp nhật ký), để [P-G92](P-G92-kho-hong-mot-phan.md) không tự đưa nhật ký cũ về |
| 9c | Máy còn bản giữ trước khi nâng cấp ([P-G73](P-G73-giu-ban-truoc-khi-nang-cap-kho.md)), trong đó có nhật ký cũ | — | bỏ luôn phần nhật ký của bản giữ, biên nhận ghi «nhật ký đã xóa»; «Quay về…» thì dựng nhật ký trống |
| 9d | Máy có bản kho cũ đã cất khi thay kho hỏng (P-G11) | — | để yên; hộp thêm câu «Bản kho cũ đã cất trên máy vẫn giữ nhật ký cũ» kèm nút mở thư mục |
| 10 | Kho chỉ đọc; tệp nhật ký hỏng hoặc không mở được | — | mờ kèm lý do; nói đúng lỗi, có Thử lại |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/` (bộ ghi phiên), `n1_vault/storage/` (hai hàm hẹp cho tệp nhật ký: ghi với `secure_delete`, và `wal_checkpoint(TRUNCATE)` ngoài giao dịch), `crates/lilikan-core/src/modules/m08_journey/` và bộ thử; `src-tauri/src/journal.rs`, `src-tauri/src/journal/`, `src-tauri/src/vault/` (ca 9c, 9d; bên gộp sau với P-G73 nối), `main.rs` và bộ thử; `docs/phat-trien/sqlite/danh_muc_ma.toml` (một mã ở `[journal_gap_reason]`, hai khóa ở `[setting.local]`; phiếu cho phép); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh ở Hợp đồng, phiếu cho phép); `app/src/lib/features/settings/`, `app/src/lib/features/journey/` (đọc lại), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4), kèm bảng: từng bảng của tệp nhật ký, ai là chủ ghi, xóa hay giữ.
- `jour_erase_preview` trả số phiên, ngày đầu, ngày cuối, số ghi chú phiên, số việc ghi tay, `has_wiki_words` và `can_erase` (còn hàng nào sẽ bị xóa không); nút chỉ mờ theo `can_erase`; `jour_erase_all` { `op_id` }. Mỗi chủ xóa bảng của mình trong cùng giao dịch: N6 xóa phiên, quãng, số đếm và các bảng tổng; M8 xóa ghi chú phiên và việc ghi tay.
- **Giờ xóa (ca 9b):** khóa `journal.last_erased_utc_ms` (`int`, 0 là chưa xóa) ở `local_settings`. Chỉ nhớ trên máy đã bấm xóa. Hai tệp SQLite không chung giao dịch: mở và bắt đầu ghi được tệp nhật ký rồi mới ghi khóa, và ghi khóa **trước** khi xóa, bị ngắt ở giữa thì gửi lại cùng `op_id` là xong, và P-G92 cùng lắm không tự đưa nhật ký về.
- **Chỗ đọc khoảng trống:** `goal_progress.rs` lọc cứng `reason_code = 'recording_off'`, Sản lượng cũng dùng chung phép đó. Nhận thêm `erased`; kỳ nào dính khoảng đã xóa thì **tính** như lúc tắt ghi, nhưng trả trạng thái riêng `erased` (`GoalDayStatus`, `TrackingGap` kèm lý do); một ngày vừa tắt ghi vừa bị xóa thì lấy `erased`.
- Bất biến 3: đặt `secure_delete` trên kết nối ghi trước khi xóa, `wal_checkpoint(TRUNCATE)` sau commit. Lệnh đó trả `busy` khi còn nơi đang đọc: thử lại có hạn; vẫn bận thì lệnh vẫn thành công, trả `cleanup_pending: true`, đặt khóa `journal.erase_cleanup_pending` (`bool`) và dọn ở lần mở kho kế. Màn ghi «Đã xóa. Phần tệp tạm sẽ dọn nốt ở lần mở app sau.»; ca thử tìm chuỗi của ghi chú trong byte của mọi tệp nhật ký.
- Không có Hoàn tác: hộp nói rõ «Không lấy lại được».
- Tệp báo lỗi của app là thứ khác, tự xóa sau 14 ngày: hộp không nhắc tới.
- P-F70 có câu về «Dữ liệu của bạn»: thêm «xóa được», bên gộp sau nối.
- **Dấu đã xóa:** xóa xong ghi một hàng ở `act_unmeasured`, lý do mới `erased`, `gap_id` là chính `op_id`, phạm vi `library`, từ ngày đầu của nhật ký (sớm nhất trong mọi bảng bị xóa, kể cả việc ghi tay và chữ ở Wiki) tới đầu ngày hôm nay. Hàng này vừa là biên nhận cho lần gửi lại, vừa cho mục tiêu và Sản lượng biết các kỳ cũ là «Không có nhật ký» chứ không phải 0 tiếng. Ca 5 không tính hàng này, cũng không tính hàng `recording_off`.
- **Chủ ghi:** M8 điều phối, gọi hàm xóa của N6 trong cùng giao dịch của tệp nhật ký; bảng con xóa trước `act_sessions`. Hộp xác nhận là tệp riêng, không viết thêm vào `SettingsPage.svelte`.
- **Lệnh xóa đi qua luồng của bộ ghi** (`Signal` nay một chiều: thêm một loại có kênh trả lời, trả lỗi thật): bỏ phiên, dấu gõ và khoảng đang giữ trong bộ nhớ, xóa, rồi mở phiên mới; đang tắt ghi thì mở lại khoảng tắt từ lúc xóa. Chỉ xóa bảng thì lô kế ghi vào một phiên không còn và bộ ghi kẹt.
- Bảng số thứ tự ghi chú (`journey_session_note_counters`) cũng xóa.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** xóa một khoảng ngày; xóa nhật ký trong bản sao lưu cũ; xuất nhật ký.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đúng các chỗ ngắt; ca 1, 2 qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi cách ghi nhật ký.

## Bàn giao

Điền trước khi mở PR.
