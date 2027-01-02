# P-G86 · Khôi phục bản cũ thì bản vừa bị thay luôn còn; «Giữ mốc này» để một mốc không bị dọn

- **Tạo lúc** 2027-01-01 08:55 (UTC+07:00)
- **Ảnh hưởng đến** cột Phiên bản, Lịch sử, lượt dọn.
- **Bản sửa của** Không có. MD-342 (mức đỏ), MD-343 ở [đối chiếu mục đích 1/1 8:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0817-phien-ban.md). Phải gộp **trước** [P-G70](P-G70-don-lich-su-chay-that.md): từ lượt dọn đầu tiên là mất thật. TL sửa 31/12 theo mô phỏng [#1801](https://github.com/nguyenvanhoang0/Lilikan/pull/1801). TL sửa 1/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0930.md). TL sửa 31/12 theo mô phỏng [#1810](https://github.com/nguyenvanhoang0/Lilikan/pull/1810). TL sửa 2/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0330.md).

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N4), Hợp đồng, UI/UX · **Mô phỏng** #1810 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E95](P-E95-lay-lai-doan-vua-xoa-trong-ngay.md) đã gộp #1636) ([P-F46](P-F46-cot-phien-ban-luot-hai.md) đã gộp #1678); **Mở khóa** [P-G70](P-G70-don-lich-su-chay-that.md)

## Mục lục đọc

**12 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G86`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/restore.rs` | dòng 40–139 | 40–139 | 381 |
| 2 | `crates/lilikan-core/src/foundation/n4_versions/retention/storage.rs` | dòng 1–80 | 1–80 | 328 |
| 3 | `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql` | dòng 60–80 | 60–80 | 116 |
| 4 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 110–130 | 110–130 | 319 |
| 5 | `app/src/lib/features/versions/DayMarks.svelte` | dòng 1–133 | 1–133 | 508 |
| 6 | `app/src/lib/features/versions/VersionsPanel.svelte` | dòng 255–305 | 255–305 | 154 |
| 7 | `app/src/lib/features/versions/version-book.ts` | dòng 15–82 | 15–82 | 281 |
| 8 | `app/src/lib/features/versions/RestoreMark.svelte` | dòng 1–60 | 1–60 | 187 |
| 9 | `crates/lilikan-core/src/foundation/n4_versions/list.rs` | dòng 58–139 | 58–139 | 382 |
| 10 | `crates/lilikan-core/src/foundation/n4_versions/retention.rs` | dòng 285–382 | 285–382 | 283 |
| 11 | `docs/phieu/P-F48-ghi-da-gui-ban-nao-cho-ai.md` | dòng 50–62 | 50–62 | 277 |
| 12 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 697–733 | 697–733 | 137 |

- **Gấp** (TL 2/1): hộp Khôi phục hứa giữ chữ đang có, mà lượt dọn bỏ mốc đó sau một ngày: mất chữ của tác giả.

## Mục tiêu

Chiều thứ hai viết lại xong Chương 12 mà không ưng, khôi phục bản tuần trước rồi viết tiếp tới tối. Thứ tư nghĩ lại, mở «Các mốc»: bản viết lại hôm thứ hai còn đó, ghi «trước khi khôi phục». Thấy một mốc hay thì bấm «Giữ mốc này»: sáu tháng sau vẫn mở lại được. Nay hộp Khôi phục hứa «Chữ đang có được giữ thành một mốc», nhưng luật dọn bỏ mốc đó sau một ngày.

## Bất biến

1. Bản bị lượt Khôi phục thay thì không lượt dọn nào bỏ, cho tới khi tác giả tự thôi giữ.
2. Mốc tác giả đã giữ thì không lượt dọn nào bỏ, kể cả khi vượt trần dung lượng.
3. Giữ, thôi giữ không đổi chữ, phiên bản, bản chính, bản đang viết.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Khôi phục mốc cũ, viết tiếp một giờ; dọn sau 25 giờ, sau 200 ngày | bản bị thay còn **và còn hàng ở «Các mốc»**, ghi «trước khi khôi phục», mở và khôi phục lại được; xem lại sau khi dọn ở ngày 2, 31, 200. Nay danh sách chỉ kê mốc cuối phiên và 24 giờ qua, nên chữ còn mà không hàng nào mở được |
| 1b | Phiên bản chỉ có mốc đang giữ, không có mốc nào khác | nút «Các mốc» vẫn hiện |
| 1c | Mốc trước khi chia Chương (`before_splits` của P-A99), xem sau một ngày | còn hàng ở «Các mốc», ghi «trước khi chia, phần sau nay ở Chương 15»; không có «Thôi giữ» |
| 1d | Chia Chương, bấm «Giữ mốc này» ở một trong hai Chương, rồi Hoàn tác lượt chia | hoàn tác được: dấu để biết Chương đã đổi bỏ qua dòng `author_pin`; nay bị từ chối là «đã được sửa tiếp» |
| 2 | Khôi phục ba lần liền, mỗi lần viết thêm | ba bản bị thay đều còn |
| 3 | Khôi phục đúng bản đang viết (không đổi chữ nào); bản bị thay vốn là bản của một phiên bản có tên | không thêm dấu giữ thừa; không hiện «trước khi khôi phục» ở hàng phiên bản |
| 3b | Khôi phục rồi Hoàn tác ngay, chưa gõ chữ nào | bản vừa lấy ra không thành một mốc «trước khi khôi phục» nữa |
| 4 | «Giữ mốc này» ở hàng mốc và ở khung mốc; «Thôi giữ» | mốc có dấu «Đang giữ»; thôi giữ thì theo luật dọn như trước, có Hoàn tác |
| 4b | «Thôi giữ» ở hàng «trước khi khôi phục» | được, như ca 4; Hoàn tác trả lại đúng nhãn «trước khi khôi phục» |
| 5 | Mốc đang được lý do khác giữ (đã đăng, đã gửi, nguồn của phiên bản) | «Thôi giữ» chỉ bỏ dấu của tác giả, lý do kia còn |
| 6 | Mốc vừa bị dọn lúc danh sách đang mở, bấm «Giữ mốc này» | `notfound.object`, đọc lại danh sách, nói mốc không còn |
| 7 | Mọi Chương, bản thảo, bản dịch, bài viết ở Wiki | như nhau; hộp của bài Wiki do [P-K40](P-K40-ban-truoc-cua-y-tuong.md) làm |
| 9 | Lượt Khôi phục đã có từ trước phiếu này | không có dấu, theo luật dọn như thường: app chưa phát hành nên không cần bù |
| 10 | Gửi lại cùng `op_id`; kho chỉ đọc | không ghi lần hai; mục mờ kèm lý do |
| 11 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện | dấu giữ đi theo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/`, `n2_library/chapter_split/stamp.rs` (ca 1d) và bộ thử; `n1_vault/package/`, `n1_vault/import/` nếu dấu giữ chưa đi theo gói (thử cả lúc Sao chép Truyện đổi mã của mốc); `src-tauri/src/version.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh, trường mới của `ver_list`, phiếu cho phép); `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` (một câu ở luật giữ lịch sử); `app/src/lib/features/versions/`, `app/src/app/StudioPage.svelte` (chỉ chỗ đặt nút ở đầu khung mốc, cạnh «Khôi phục…»), `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Dùng mã `author_pin` có sẵn của `doc_pins`. Lượt Khôi phục ghim bản bị thay trong cùng giao dịch, `reason_ref` là mốc mới của lượt đó; tác giả tự giữ thì `reason_ref` là chính mốc ấy. Nhờ vậy phân biệt được hai loại mà không thêm mã.
- Lượt dọn đã giữ mọi mốc có dòng ở `doc_pins`, nên không phải sửa luật chọn; kiểm thêm phần cắt theo trần dung lượng (Bất biến 2).
- Hai lệnh `ver_revision_keep`, `ver_revision_unkeep` { `op_id`, `context_id`, `doc_id`, `revision_id` }. Lệnh thôi giữ bỏ **mọi** dấu của tác giả ở mốc đó và trả lại các dấu đã bỏ; lệnh giữ nhận thêm dấu tùy chọn để Hoàn tác gửi lại đúng dấu cũ. Hai lệnh báo sao lưu tự động như `ver_restore`.
- Gửi lại cùng `op_id`: kết quả như nhau vì ghi trùng dấu thì bỏ qua; không thêm bảng biên nhận.
- `ver_list` trả thêm **danh sách mốc đang giữ**, kèm `version_id`, giờ lưu và lý do; cột kê chung với mốc cuối phiên, bỏ trùng.
- Bản bị thay mà `save_kind` khác `auto`, `session_end` thì không ghim: lượt dọn vốn không bỏ (ca 3, 3b). Dấu cũ còn lại sau ca 3b thì giữ trong kho, chỉ không hiện nhãn ở bản đang viết.
- Hai hàm ghim, bỏ ghim đặt ở N4, nhận giao dịch của bên gọi cùng `reason_code`, `reason_part`, `reason_ref`, để [P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md) dùng lại.
- Chữ ở màn là «Giữ mốc này», «Thôi giữ», «Đang giữ»; A24 vẽ «Ghim»: ghi Chỗ lệch.
- Câu nói mốc cũ thưa dần để [P-G70](P-G70-don-lich-su-chay-that.md) thêm, khi lượt dọn có thật.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** cho tác giả đổi luật giữ; số ngày của luật (câu 54 ở Kế hoạch đợt 5 và 6).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa, chạy bằng `ver_restore` và `prune_history` thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật giữ của P-E95.

## Bàn giao

Điền trước khi mở PR.
