# P-C31 · Mục tiêu viết chỉ tính chữ gõ, không tính chữ dán

- **Tạo lúc** 2026-12-29 07:20 (UTC+07:00)
- **Ảnh hưởng đến** Mục tiêu viết ở Hành trình viết ([P-B49](P-B49-noi-hanh-trinh-viet.md)).
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 07:07: từ nay chỉ tính chữ gõ, ngày cũ giữ nguyên. Lỗi sẵn có tìm ra ở mô phỏng [#1048](https://github.com/nguyenvanhoang0/Lilikan/pull/1048): gõ 4, dán 10 thì mục tiêu ghi 14. TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 6. TL sửa theo mô phỏng [#1101](https://github.com/nguyenvanhoang0/Lilikan/pull/1101); bản thử của mô phỏng đã chạy đúng cách TL chốt nên không cần vòng 2. Chủ dự án chốt 29/12 09:48: «Thay hết» không tính là chữ gõ, [P-E58](P-E58-thay-hang-loat-khong-tinh-chu-go.md) làm. [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0930.md), mục 9.

- **Làn** C · **Bước** Đợt 3 (7D) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N6), Schema · **Mô phỏng** #1101 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-C17](P-C17-tong-phien-da-chot-va-do-phu.md), [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C31`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql` | dòng 83–99 | 83–99 | 96 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 210–255 | 210–255 | 115 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 420–528 | 420–528 | 401 |
| 4 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 314–325 | 314–325 | 69 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 284–300 | 284–300 | 54 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/storage/tests.rs` | dòng 28–34 | 28–34 | 21 |
| 7 | `crates/lilikan-core/src/modules/m08_journey/goals.rs` | dòng 30–45 | 30–45 | 59 |
| 8 | `app/src/lib/editor/activity-marks.ts` | dòng 95–114 | 95–114 | 169 |
| 9 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/tests/scope_totals.rs` | dòng 340–364 | 340–364 | 76 |

## Mục tiêu

Mục tiêu 1.000 tiếng mỗi ngày. Hôm nay tác giả gõ 400 tiếng rồi dán 800 tiếng từ tệp khác: mục tiêu ghi 400, chưa đạt. Những ngày trước khi cập nhật app vẫn hiện đúng số cũ.

## Bất biến

1. **Tiếng của mục tiêu là tiếng gõ thêm** (`txn_kind = 'typing'`), cùng nghĩa với mục Sản lượng ([P-M95](P-M95-so-tieng-theo-ngay.md)). Dán, nhập, hoàn tác không tính.
2. **Ngày cũ không đổi số.** Ngày đã có số trước khi nâng cấp, kể cả ngày đang dở lúc nâng cấp, đọc theo cách cũ trọn ngày. Ngày nâng cấp thì **mọi phạm vi** theo cách cũ, kể cả Truyện mở lần đầu sau khi nâng cấp, để số của Truyện và của cả Thư viện cùng một nghĩa.
3. **`words_added` giữ nguyên nghĩa** và vẫn được ghi: cột mới thêm bên cạnh, không thay.
4. **Phút và số phiên của mục tiêu không đổi.**
5. **Gửi lại lô cũ không cộng hai lần,** như nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | 400 |
| 2 | Nhật ký cũ có ngày 20 với 1.400 tiếng gồm dán; mở kho bằng bản app mới; đọc ngày 20 | 1.400 như trước |
| 3 | Nâng cấp giữa ngày 21 đã có 500 tiếng; gõ thêm 100, dán 50 | 650, cách cũ trọn ngày 21; ngày 22 theo cách mới |
| 4 | Gõ 10, hoàn tác, làm lại | 10, không phải 20 |
| 5 | Gửi lại cùng lô | không đổi |
| 6 | Dọn quãng cũ tạo hàng cho ngày chưa có tổng, rồi viết trong chính ngày đó | tiếng gõ đúng |
| 7 | Mục tiêu theo tuần gồm ngày cũ và ngày mới | cộng từng ngày theo cách của ngày đó |
| 8 | Mục tiêu theo Truyện và theo cả Thư viện; chữ gõ ở bản thảo độc lập | cả hai theo cách mới; chữ đó vào cả Thư viện |
| 9 | (gộp vào ca 2: app chưa có đường phục hồi nào đưa nhật ký trở lại (từ [P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md) thì có)) | — |
| 10 | Ngày nâng cấp, Truyện A đã có 500; gõ 100, dán 50 ở A, rồi mở Truyện B lần đầu, gõ 100, dán 50 | A 650, B 150, cả Thư viện 800 |

## Phạm vi sửa

`docs/phat-trien/sqlite/journal/nen/` (một migration mới) và tệp mẫu, tệp sinh đi kèm; `crates/lilikan-core/src/foundation/n6_framework/session_recorder/` và bộ thử; hằng `JOURNAL_MIGRATION_COUNT` và chú thích của nó ở `n1_vault/storage/tests.rs` (phiếu cho phép); `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` và bộ thử (làn D, phiếu cho phép).

## Hợp đồng

- Không làm song song với [P-C32](P-C32-nhat-ky-viet-o-ho-so-wiki.md): cùng thêm migration ở `journal/nen/`, cùng sửa `storage.rs`. Phiếu này đi trước.
- Migration thêm `words_typed INTEGER` (trống được, `>= 0`) vào `act_daily_totals`. Trống nghĩa là hàng của cách cũ.
- `add_counts` nhận thêm tiếng gõ; hàng mới ghi số, hàng đang trống thì **giữ trống**; hàng mới của ngày mà hàng `all` đang trống thì cũng **để trống** (Bất biến 2). Chỗ khác tạo hàng mới (`DailyTime::write`; `write_session` khi phiên viết được ghi lần đầu) ghi 0, **trừ khi hàng `all` của ngày đó đã có và đang trống thì để trống** (ca 10); áp cho mọi chỗ tạo hàng, vì `write_session` chạy trước phần đếm chữ.
- Đọc mục tiêu: `coalesce(words_typed, words_added)` theo từng ngày.
- Bộ thử cũ nào đang đòi mục tiêu tính cả chữ dán thì được sửa kỳ vọng; nêu từng ca ở PR.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-06; nhật ký 5 năm.
- **Ngoài miền:** «Thay hết» đang tính phần tiếng tăng thêm là chữ gõ («Hạnh» thành «Liên» ở 300 chỗ là 0, thành «Bé Hạnh» là 300): [P-E58](P-E58-thay-hang-loat-khong-tinh-chu-go.md) sửa, phiếu này không động tới; tính lại ngày cũ; đổi câu chữ trên màn; chữ ở hồ sơ Wiki ([P-C32](P-C32-nhat-ky-viet-o-ho-so-wiki.md)).

## Tiến độ

- [x] Kế hoạch: viết mã ngay theo lam-tu-dong.md mục 4, bảng ca ở thân PR
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt; ca 1, 4, 7, 8 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1155 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc** 9/9 mục phiếu, 12/12 bước bắt đầu, 1/1 Rust, báo cáo mô phỏng #1101. Ngoài mục lục: phần còn lại của `session_recorder/storage.rs` (phiếu sửa mọi chỗ tạo hàng tổng ngày), bộ thử của N6 và M8.
- **Đã xong** `0006_n6_tieng_go_theo_ngay.sql` thêm `words_typed` vào `act_daily_totals`, trống nghĩa là cách cũ. N6 ghi tiếng gõ ở `add_counts`; dọn quãng và lần ghi phiên đầu tạo hàng với 0. Ngày có hàng `all` đang trống thì hàng mới cũng để trống. Mục tiêu đọc `coalesce(words_typed, words_added)` theo từng ngày. `words_added`, phút, phiên không đổi.
- **Điều cần biết** Nơi nào thêm cách tạo hàng `act_daily_totals` (ví dụ P-C32) phải ghi hàng `all` trước rồi mới tới phạm vi con, và hỏi `is_legacy_day` như hai chỗ đang có. Ở ngày cũ và ngày nâng cấp, Mục tiêu còn gồm chữ dán nên có thể lớn hơn Sản lượng của P-M95 (Mục tiêu 1.400, Sản lượng 400): đúng Bất biến 2.
- **Kiểm** Tám ca ở `goal_words_tests.rs`, ca 5 ở bộ thử gửi lại lô của N6. Trên mã cũ sáu ca đỏ (1, 3, 4, 6, 7, 8); ca 2, 10 là hồi quy, ca 5 được kiểm bằng lỗi cài thử (bảng ở PR). Không bộ thử cũ nào phải sửa kỳ vọng mục tiêu. Bộ kiểm đầy đủ đạt trên Linux; ba ca `p_c13_…` về chỉ mục chỉ đọc đỏ khi chạy bằng root, đạt bằng người dùng thường. Chưa chạy trên Windows, chờ CI.
- **Còn mở** Chạm #1125 ở `goal_progress.rs`, khác đoạn, gộp thử không xung đột ở tệp này. P-C32 lấy migration số kế tiếp sau 0006.
- **Tiêu hao** 1 phiên, không có số đo hạn mức.

**Câu hỏi cho TL, chủ dự án:** không có.

**Đóng phiếu (TL, 29/12):** PR #1155 đã gộp vào `main` qua PR ghép #1185.
