# P-C31 · Mục tiêu viết chỉ tính chữ gõ, không tính chữ dán

- **Tạo lúc** 2026-12-29 07:20 (UTC+07:00)
- **Ảnh hưởng đến** Mục tiêu viết ở Hành trình viết ([P-B49](P-B49-noi-hanh-trinh-viet.md)).
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 07:07: từ nay chỉ tính chữ gõ, ngày cũ giữ nguyên. Lỗi sẵn có tìm ra ở mô phỏng [#1048](https://github.com/nguyenvanhoang0/Lilikan/pull/1048): gõ 4, dán 10 thì mục tiêu ghi 14. TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 6.

- **Làn** C · **Bước** Đợt 3 (7D) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N6), Schema · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-C17](P-C17-tong-phien-da-chot-va-do-phu.md), [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C31`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql` | dòng 84–99 | 84–99 | 92 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 210–255 | 210–255 | 115 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 420–528 | 420–528 | 401 |
| 4 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 314–345 | 314–345 | 179 |

## Mục tiêu

Mục tiêu 1.000 tiếng mỗi ngày. Hôm nay tác giả gõ 400 tiếng rồi dán 800 tiếng từ tệp khác: mục tiêu ghi 400, chưa đạt. Những ngày trước khi cập nhật app vẫn hiện đúng số cũ.

## Bất biến

1. **Tiếng của mục tiêu là tiếng gõ thêm** (`txn_kind = 'typing'`), cùng nghĩa với mục Sản lượng ([P-M95](P-M95-so-tieng-theo-ngay.md)). Dán, nhập, hoàn tác không tính.
2. **Ngày cũ không đổi số.** Ngày đã có số trước khi nâng cấp, kể cả ngày đang dở lúc nâng cấp, đọc theo cách cũ trọn ngày. Xét **theo từng phạm vi**, vì tổng ngày lưu riêng: ở ngày nâng cấp, Truyện chưa có hàng thì theo cách mới, còn cả Thư viện vẫn theo cách cũ.
3. **`words_added` giữ nguyên nghĩa** và vẫn được ghi: cột mới thêm bên cạnh, không thay.
4. **Phút và số phiên của mục tiêu không đổi.**
5. **Gửi lại lô cũ không cộng hai lần,** như nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | 400 |
| 2 | Nhật ký cũ có ngày 20 với 1.400 tiếng gồm dán; nâng cấp; đọc ngày 20 | 1.400 như trước |
| 3 | Nâng cấp giữa ngày 21 đã có 500 tiếng; gõ thêm 100, dán 50 | 650, cách cũ trọn ngày 21; ngày 22 theo cách mới |
| 4 | Hoàn tác một lượt gõ, nhập một gói | không tăng tiếng |
| 5 | Gửi lại cùng lô | không đổi |
| 6 | Dọn quãng cũ tạo hàng cho ngày chưa có tổng, rồi viết trong chính ngày đó | tiếng gõ đúng |
| 7 | Mục tiêu theo tuần gồm ngày cũ và ngày mới | cộng từng ngày theo cách của ngày đó |
| 8 | Mục tiêu theo Truyện; theo cả Thư viện, gồm chữ ở bản thảo độc lập | cả hai theo cách mới |
| 9 | Nhật ký phục hồi từ bản sao lưu cũ | như ca 2 |
| 10 | Ngày nâng cấp: Thư viện đã có 500 tiếng, Truyện B viết lần đầu sau khi nâng cấp, gõ 100, dán 50 | Truyện B 100; cả Thư viện 650 |

## Phạm vi sửa

`docs/phat-trien/sqlite/journal/nen/` (một migration mới) và tệp mẫu, tệp sinh đi kèm; `crates/lilikan-core/src/foundation/n6_framework/session_recorder/` và bộ thử; `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` và bộ thử (làn D, phiếu cho phép).

## Hợp đồng

- Migration thêm `words_typed INTEGER` (trống được, `>= 0`) vào `act_daily_totals`. Trống nghĩa là hàng của cách cũ.
- `add_counts` nhận thêm tiếng gõ; hàng mới ghi số, hàng đang trống thì **giữ trống** (Bất biến 2). Chỗ khác tạo hàng mới (`DailyTime::write`, lúc khép phiên) phải ghi 0, không để trống.
- Đọc mục tiêu: `coalesce(words_typed, words_added)` theo từng ngày.
- Bộ thử cũ nào đang đòi mục tiêu tính cả chữ dán thì được sửa kỳ vọng; nêu từng ca ở PR.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-06; nhật ký 5 năm.
- **Ngoài miền:** tính lại ngày cũ; đổi câu chữ trên màn; chữ ở hồ sơ Wiki ([P-C32](P-C32-nhat-ky-viet-o-ho-so-wiki.md)).

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 4, 7, 8 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
