# P-G15 · Sao lưu: quá năm bản thì dọn bản tự động trùng ngày trước, bản cuối các ngày trước còn nguyên (lõi)

- **Tạo lúc** 2026-12-30 05:55 (UTC+07:00)
- **Ảnh hưởng đến** Sao lưu.
- **Bản sửa của** Không có. Câu 8 của mô phỏng [#1332](https://github.com/nguyenvanhoang0/Lilikan/pull/1332): mỗi Truyện giữ 5 bản, nên một tối nghỉ tay năm lần là mất hết bản của các ngày trước. TL chọn 30/12, chủ dự án đổi được. TL sửa 30/12 theo mô phỏng [#1349](https://github.com/nguyenvanhoang0/Lilikan/pull/1349). Ca 1c theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0630.md), mục 1. TL chốt 30/12 theo mô phỏng vòng 2 [#1383](https://github.com/nguyenvanhoang0/Lilikan/pull/1383).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1383 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md)

## Mục lục đọc

**11 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G15`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md` | dòng 30–62 | 30–62 | 890 |
| 2 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 28–46 | 28–46 | 620 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 252–304 | 252–304 | 182 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 64–92 | 64–92 | 100 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 728–816 | 728–816 | 314 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/backup/runner.rs` | dòng 236–251 | 236–251 | 40 |
| 7 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 630–640 | 630–640 | 664 |
| 8 | `src-tauri/src/journal.rs` | dòng 460–472 | 460–472 | 29 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 290–314 | 290–314 | 79 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 475–517 | 475–517 | 149 |
| 11 | `src-tauri/src/backup/manual.rs` | dòng 323–343 | 323–343 | 68 |

## Mục tiêu

Ba tối liền tác giả viết, mỗi tối nghỉ tay vài lần. Sang tối thứ tư, nơi lưu vẫn có bản của cả ba tối. Theo luật dọn nay thì chỉ còn năm bản của tối thứ ba.

## Bất biến

1. Tối đa năm bản sau mỗi lượt dọn thành công. Không xóa được thì tạm dư tới lượt sau, và lượt sao lưu vẫn là thành công.
1b. **Chưa đủ năm bản thì không dọn gì.** Luôn còn ít nhất một bản hợp lệ liền trước bản mới nhất (17 §7.3 điểm 4).
2. Khi phải dọn: bỏ bản tự động cũ nhất có một bản **tự động** mới hơn cùng ngày; không có thì bỏ bản cũ nhất, như nay. Bản do tác giả bấm không làm bản tự động nào bị coi là trùng.
3. Bản mới công bố xong và kiểm đạt rồi mới dọn bản cũ.
4. Bản mới nhất chọn theo **số thế hệ**, không theo giờ; bản mới nhất đọc được không bao giờ bị dọn, kể cả khi đồng hồ máy lùi. Bản hỏng trùng ngày không làm bản lành bị bỏ.
5. **Ngày của một bản là ngày của lượt lưu mới nhất nằm trong bản,** không phải ngày chụp. Đổi giờ lưu sang ngày bằng độ lệch múi giờ của máy **lúc chụp**, vì kho không giữ múi giờ của từng lượt lưu. Tác giả đổi múi giờ giữa hai tối thì ngày có thể lệch một; chấp nhận.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | mỗi ngày trước còn ít nhất bản cuối ngày |
| 1b | Truyện mới, tối đầu tiên nghỉ tay ba lần | còn cả ba bản |
| 1c | Ba tối liền đều đóng thẳng cửa sổ, tối sau mở lại thì app tạo bù rồi viết tiếp | bản tạo bù mang ngày của tối trước, không bị bản tối nay thay |
| 2 | Đã đủ năm bản; cùng ngày có hai bản tự động, một bản bấm tay | bản tự động cũ hơn bị dọn; bản bấm tay còn |
| 3 | Viết qua nửa đêm; 23:50 và 00:10 cùng một ngày UTC | hai ngày, hai bản |
| 4 | Sáu ngày liền | còn năm bản gần nhất, như nay |
| 5 | Đổi múi giờ, đồng hồ lùi | theo Bất biến 4; chỉ coi là trùng ngày khi hai bản tự động liền nhau theo số thế hệ, bỏ qua bản tay ở giữa |
| 5b | Bản cũ chưa ghi ngày | dùng giờ công bố với độ lệch của bản mới nhất |
| 6 | Bản cũ trong ngày đang được phục hồi, hay tệp đang bị giữ | để lại, lượt này vẫn báo thành công, dọn ở lượt sau; nay cả lượt báo lỗi dù bản mới đã công bố |
| 7 | Gói Toàn Thư viện | theo luật giữ của P-A92, không đổi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` và bộ thử; `src-tauri/src/backup/` (chỉ truyền độ lệch múi giờ) và các chỗ dựng `BackupRequest` trong bộ thử; 17 §7.3 (một câu). Không đổi DDL, không thêm tham số.

## Hợp đồng

- Ngày ghi thành một trường **có thể vắng** trong `publication.json`, không đụng DDL. Độ lệch múi giờ đi vào `BackupRequest`, adapter truyền như nhật ký đang làm; lõi không tự đọc múi giờ.
- «Lượt lưu mới nhất» là `MAX(saved_utc_ms)` của `doc_revisions` trong ảnh chụp. Bản không có revision nào mới hơn bản trước (chỉ đổi Wiki, tên Chương) thì lấy giờ công bố.
- Xóa bản cũ: đổi sang tên tạm với **tiền tố riêng**, không dùng `.tmp-` (tiền tố đó làm app báo có lượt sao lưu dở); lượt sau dọn tiếp, gặp tệp đang bị giữ thì bỏ qua, không trả lỗi. Đổi tên rồi mới xóa, để thư mục xóa dở không bị đếm là gói hỏng. `status` cũng dọn theo luật này.
- «Tự động» là bản có chính sách `session_end` hoặc tạo bù; phân biệt bằng chính sách đã lưu, không thêm mã.
- Áp cho mọi lượt tự động, gồm cả lượt rời trang viết của P-B61.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06.
- **Ngoài miền:** chọn số bản giữ ở Cài đặt.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca, dùng đồng hồ giả; ca 1, 1c, 2, 6 đỏ trước khi sửa.
- [x] Bộ thử của P-A16, P-B61, P-A92 đạt, không đổi kỳ vọng ca nào.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1400 đã duyệt Đạt.

## Không làm

Đổi lúc sao lưu ([P-E97](P-E97-tu-sao-luu-khi-ngung-go.md)).

## Bàn giao

- **Trạng thái:** đủ 10 ô Bảng ca, chờ duyệt. Đã đọc 11/11.
- **Đã làm:** Truyện và mục Thư viện quá năm bản thì bỏ gói hỏng trước, rồi bản tự động có bản tự động kế tiếp cùng ngày, rồi bản cũ nhất. Mỗi bản ghi `content_day` (ngày, độ lệch, giờ lượt lưu mới nhất) vào `publication.json`. Bản cũ đổi tên sang `.pruned-…` rồi mới xóa; đang bị giữ thì để lại, lượt vẫn thành công. Luật chọn ở `publications/retention.rs`, bộ thử ở `tests/daily.rs`.
- **Ca đỏ:** 1, 1c, 2, 3, 5, 5b, 6 đỏ trên luật cũ. 1b, 4 và gói hỏng trùng ngày là hồi quy, xanh trên mã cũ. 7 do bộ thử P-A92 giữ.
- **Ngoài phạm vi:** `common/file_ops.rs` (chỉ bộ thử) thêm điểm tiêm lỗi xóa thư mục, vì không có thì không thử được ca 6 trên Linux.
- **Đọc ngoài mục lục:** các tệp trong `n1_vault/backup/`, `package/snapshot.rs` (tập Doc của gói), để biết lượt lưu nào nằm trong ảnh chụp.
- **Cách hiểu hẹp:**
  - Bài của hồ sơ Dùng chung không tính là lượt lưu của Truyện, theo «chỉ đổi Wiki thì lấy giờ công bố».
  - Bản mới nhất cũng chưa ghi ngày thì không coi bản nào là trùng, dọn như trước.
  - Việc để lại bản đang bị giữ áp cho cả gói Toàn Thư viện; số gói giữ của P-A92 không đổi.
- **Bộ kiểm:** đạt, trừ ba ca `p_c13_…` của N5 hỏng khi chạy bằng root; cùng tệp nhị phân chạy bằng tài khoản thường thì đạt.
- **Chưa kiểm:** giữ tệp thật trên Windows; ca 6 dùng lỗi tiêm.
- **Câu hỏi cho TL:** bốn ngày trước mỗi ngày một bản, hôm nay hai bản: Bất biến 2 bỏ bản đầu hôm nay, nên bản liền trước bản mới nhất là của hôm qua. Mã theo Bất biến 2. TL có muốn giữ bản kề ngay trước không?
- **Bước kế:** [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md). Mục lục của phiếu khác trỏ số dòng `publications.rs`, `support.rs`, `runner.rs`, `manual.rs` cần TL dời.
- **Tiêu hao:** một phiên; không đo được phần trăm hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1400 đã gộp vào `main` qua PR ghép #1446. Làm theo Bất biến 2 là đúng, không cần luôn giữ bản kề ngay trước.
