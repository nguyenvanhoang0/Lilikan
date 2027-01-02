# P-G70 · Lịch sử tự lưu được dọn thật: kho không phình mãi, không khựng lúc viết

- **Tạo lúc** 2026-12-31 16:50 (UTC+07:00)
- **Ảnh hưởng đến** kho Truyện, cột Phiên bản, chỉ mục.
- **Bản sửa của** Không có. [kiểm định mã nguồn 31/12 15:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1548.md), mục 2. Hai hàm dọn đã viết ở [P-A08](P-A08-don-lich-su-va-so-sanh.md) nhưng app chưa gọi ở đâu. TL sửa 31/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1630.md). TL sửa 31/12 theo mô phỏng [#1776](https://github.com/nguyenvanhoang0/Lilikan/pull/1776). TL sửa 31/12 theo mô phỏng [#1780](https://github.com/nguyenvanhoang0/Lilikan/pull/1780). MD-342 ở [đối chiếu mục đích 1/1 8:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0817-phien-ban.md). TL sửa 1/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0930.md). Chủ dự án chốt 1/1 20:08, câu 54 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 1/1 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2030.md). TL sửa 2/1 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0230.md). TL sửa 2/1 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1530.md), mục 5.

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N4, N1) · **Mô phỏng** #1780 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G86](P-G86-giu-moc-truoc-khi-khoi-phuc.md) ([P-E95](P-E95-lay-lai-doan-vua-xoa-trong-ngay.md) đã gộp #1636); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G70`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/retention.rs` | dòng 1–418 | 1–418 | 1.399 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/core_events.rs` | dòng 270–302 | 270–302 | 114 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/holds.rs` | dòng 40–114 | 40–114 | 250 |
| 4 | `src-tauri/src/backup/automatic/idle.rs` | dòng 90–217 | 90–217 | 420 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 115–135 | 115–135 | 65 |
| 6 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 17–46 | 17–46 | 729 |
| 7 | `crates/lilikan-core/src/foundation/n4_versions/retention/storage.rs` | dòng 1–175 | 1–175 | 755 |

## Mục tiêu

Viết ba tháng, mỗi Chương lưu 300 lần: kho giữ đủ phiên bản, mốc cuối phiên, các mốc trong ngày, và không to thêm vì hàng trăm bản tự lưu cũ. Nay không bản nào từng bị dọn: Truyện 1.000 Chương ước khoảng 5 GB, và các giới hạn ở `tham_so_mac_dinh.toml` chưa có tác dụng.

## Bất biến

1. Chỉ bỏ thứ luật giữ của P-E95 cho bỏ. Phiên bản, mốc có tham chiếu, bản đang viết, bản mà một lượt sao lưu hay xuất **đang chạy** còn giữ không bao giờ bị bỏ. Chưa sao lưu thì vẫn dọn theo luật, nếu không người tắt sao lưu sẽ có kho phình mãi.
2. Dọn không làm lượt lưu chữ nào chậm hay lỗi: đang gõ, đang lưu, đang sao lưu, xuất, nhập, phục hồi thì nhường.
3. Ngắt lúc nào (tắt app, mất điện) thì kho vẫn đúng; lần sau dọn tiếp.
4. Tham số lạ (thiếu, bằng 0, âm) thì không dọn, không sập. Đồng hồ lùi thì theo luật sẵn có của P-E95.

## Bảng ca

| # | Tình huống | Ngắt ở đâu | Được |
|---|---|---|---|
| 1 | Kho có 300 bản tự lưu một Chương, app rảnh hai phút | — | lượt dọn chạy ở nền, giữ đúng tập của luật |
| 1b | Chương viết hai năm, mỗi tuần một buổi | — | 30 ngày đầu mỗi ngày một mốc; tới 180 ngày mỗi tuần một mốc; **sau đó mỗi tháng một mốc, không có hạn**. Vượt ngân sách thì bỏ mốc cũ nhất trước, như nay |
| 1c | Mốc đang xuất của lần xuất gói gần nhất (ghim `export`, [P-G94](P-G94-nhap-goi-biet-ben-nao-moi-hon.md)) | — | không bị dọn |
| 2 | Kho đã phình: 300.000 mốc, lần dọn đầu | — | chia lượt ngắn, mỗi lượt giữ hàng ghi dưới 50 ms ở bản phát hành; nghỉ giữa các lượt; vài buổi mới xong cũng được |
| 3 | Đang dọn thì tác giả gõ | — | dừng sau lượt đang chạy; lượt lưu không chờ quá 50 ms |
| 4 | Tắt app, giết tiến trình giữa hai lượt và giữa một lượt | trước và sau khi ghi | không mất mốc nào ngoài tập được bỏ; lần sau dọn tiếp |
| 5 | Đang sao lưu, xuất, nhập, phục hồi, dựng lại chỉ mục | — | không dọn |
| 5b | Cuối danh sách «Các mốc» | — | một dòng nói mốc cũ thưa dần và cách giữ hẳn («Giữ mốc này»), số lấy từ tham số: «Sau 6 tháng, mỗi tháng giữ một mốc. Muốn giữ hẳn thì bấm «Giữ mốc này».» |
| 6 | Mở một mốc cũ ở khung xem, lượt dọn bỏ đúng mốc đó | — | khung giữ nội dung đang hiện; mở lại thì `notfound.object` và đọc lại danh sách |
| 7 | Sự kiện nền quá 90 ngày (`prune_core_events` có sẵn mà app chưa gọi ở đâu); một nơi nhận chưa đọc kịp | — | dọn theo lô ngắn như ca 2, bỏ theo luật đã chốt (`giu_su_kien_nen`); nơi nhận đó được đánh dấu để đối chiếu lại từ đầu, như hàm nay đã làm. Hoàn tác một lượt quá 90 ngày thì nói đã hết hạn, không lỗi lạ |
| 8 | Kho chỉ đọc; kho bản cũ mở lần đầu | — | không dọn; dọn sau khi migration xong |
| 8b | Máy tắt sao lưu tự động, chưa đặt nơi lưu | — | vẫn dọn |
| 8c | Khôi phục một mốc, viết tiếp, dọn sau 25 giờ và 200 ngày | — | bản bị thay còn, theo [P-G86](P-G86-giu-moc-truoc-khi-khoi-phuc.md) |
| 8d | Một ý sửa nhiều lần: mỗi lần ngừng gõ 0,8 giây ghi một mốc loại lưu **tay**, nay không bao giờ bị dọn | — | quá 30 ngày thì giữ đúng các mốc mà hàm gom của [P-K40](P-K40-ban-truoc-cua-y-tuong.md) kê (ca 2, 2b, 2c), bỏ phần còn lại; lượt lưu tay ở Chương không đổi |
| 9 | Chỗ trống sau khi dọn | — | dùng lại cho lượt ghi sau; **không** `VACUUM` cả kho. Ghi số đo cỡ tệp trước và sau |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/`, `crates/lilikan-core/src/foundation/n1_vault/` (`core_events.rs`, lịch việc nền, `package/holds.rs`, `import/apply.rs`, `rebuild/restore.rs`) và bộ thử; `crates/lilikan-core/src/foundation/n6_framework/diagnostics/`, `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại mẫu, phiếu cho phép); `src-tauri/src/` (nơi chạy việc nền, `search/`); `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (thời gian rảnh, cỡ một lượt; phiếu cho phép). `app/src/lib/features/versions/`, `app/tests/` (chỉ câu ở ca 5b). Không migration, không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `prune_history` nay đọc **mọi** mốc của Thư viện, tính ngân sách rồi xóa, tất cả trong giao dịch ghi: giới hạn số mốc bị xóa không bớt phần đọc. Tách hai chặng: đọc và chọn mốc ở giao dịch **đọc**; giao dịch ghi chỉ kiểm lại từng mốc của lô nhỏ (chưa có tham chiếu mới, không phải bản đang viết) rồi xóa. Kho đổi nhiều thì chọn lại. Nhả ghim và dọn phần chữ không còn ai dùng cũng chia lô. Giữ nguyên luật chọn của P-E95, thêm bậc mỗi tháng cho mốc quá `moc_phien_hang_tuan_den` (ca 1b; `RetentionBucket` ở `n4_versions/retention.rs`, phiên sau cùng của mỗi tháng); một ca so tập còn lại của cách chia lượt với cách chạy một lần.
- **Nơi chạy:** nay chỉ có `IdleWatch` của sao lưu, chạy sau 10 phút ngừng gõ khi có chữ mới và có nơi lưu. Mở rộng nó thành một bộ chạy lúc rảnh dùng chung, một luồng: dọn sau hai phút rảnh, không phụ thuộc nơi lưu, tính cả khi mở kho mà chưa gõ chữ nào; sao lưu giữ nguyên điều kiện.
- **Đang bận (ca 5):** một hàm ở `n1_vault` trả lời có lượt sao lưu, xuất, nhập, phục hồi đang chạy hay không: `CaptureHold` nay chỉ phủ lượt chụp gói, nên lượt nhập và phục hồi thêm cùng kiểu đếm trong tiến trình, không hỏi kho trước mỗi lô; lượt dựng lại chỉ mục báo qua một cờ ở `search/`. Xét lại trước mỗi lô.
- Khóa `with_content_cleanup` chỉ giữ trong từng lô ngắn, không suốt lượt dọn.
- Mỗi lượt có bỏ gì thì ghi một mẫu chẩn đoán `history_cleanup`: số mốc (`value_num`) và thời gian (`value_ms`), `result_code` để trống, không cột mới, không tên hay chữ. Số byte chỉ đo ở Bàn giao.
- Ghi số đo thật cho Chương 3.000 tiếng lưu 300 lần: cỡ kho trước, sau.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** thu nhỏ tệp kho; cho tác giả đặt luật giữ; dọn gói sao lưu (đã có).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 4 ngắt thật ở tiến trình con.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nút dọn tay ở Cài đặt.

## Bàn giao

Điền trước khi mở PR.
