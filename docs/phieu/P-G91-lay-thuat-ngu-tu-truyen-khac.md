# P-G91 · Bảng Thuật ngữ: «Lấy từ Truyện khác…»

- **Tạo lúc** 2027-01-01 11:35 (UTC+07:00)
- **Ảnh hưởng đến** Thuật ngữ bản dịch.
- **Bản sửa của** Không có. MD-354 ở [đối chiếu mục đích 1/1 11:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1115-ban-dich.md). Khuôn: ca 6 của [P-F96](P-F96-lich-dat-ngay-va-lay-tu-truyen-khac.md). TL sửa 1/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1230.md).

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-F76](P-F76-thuat-ngu-danh-sach-va-trang-doc.md) đã gộp #1788); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G91`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m10_tr/terms.rs` | dòng 285–345 | 285–345 | 188 |
| 2 | `crates/lilikan-core/src/modules/m10_tr/terms.rs` | dòng 505–520 | 505–520 | 81 |
| 3 | `docs/phieu/P-F96-lich-dat-ngay-va-lay-tu-truyen-khac.md` | dòng 20–60 | 20–60 | 543 |

## Mục tiêu

Dịch xong phần một với 60 thuật ngữ, có ghi chú. Mở bảng của phần hai: «Lấy từ Truyện khác…», chọn phần một, 58 mục vào bảng, app nêu hai mục đã có. «Windward Wharf» ở cả hai phần là một cách viết. Nay bảng trống, phải gõ lại từng mục.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; Hoàn tác | như Mục tiêu; gỡ đúng các mục vừa lấy, mục đã sửa sau đó thì giữ và nêu tên |
| 2 | Chỉ lấy mục Đã duyệt của cặp ngôn ngữ đang xem | giữ ghi chú, vào thẳng trạng thái Đã duyệt |
| 3 | Mục trùng tên gốc | bảng này đã có mục Đã duyệt hay Đề xuất thì bỏ qua, nêu tên; mới có «Từ chối» thì vẫn lấy. Bảng kia có hai cách dịch cùng duyệt thì lấy cả hai |
| 4 | Mục gắn hồ sơ Wiki của Truyện kia | vào thành mục chưa gắn hồ sơ; Truyện này có đúng một hồ sơ cùng tên thì bước xem trước có «Gắn luôn 41 mục vào hồ sơ cùng tên», chọn sẵn, kể tên được, chung một Hoàn tác |
| 4b | Lấy 58 mục, 41 mục có hồ sơ cùng tên, 2 tên trùng nhiều hồ sơ | 41 hồ sơ hết «Chưa có tên đích» và có «Tên theo ngôn ngữ»; hai tên trùng để chưa gắn |
| 5 | Truyện kia không có mục nào cho cặp này; chỉ có một Truyện; Truyện kia ở Lưu trữ | mờ trong danh sách kèm lý do; mục lệnh mờ; **hiện**, ghi «Lưu trữ», chọn được, như ca 8 của [P-F96](P-F96-lich-dat-ngay-va-lay-tu-truyen-khac.md) |
| 6 | Sau đó sửa ở một trong hai bảng | bảng kia không đổi |
| 7 | Gửi lại cùng `op_id`; kho chỉ đọc; Thuật ngữ tắt | một lượt; mờ kèm lý do; không có lối |
| 8 | 2.000 mục | một giao dịch; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/` và bộ thử; `src-tauri/src/translation.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh, phiếu cho phép), `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại sự kiện, phiếu cho phép); `app/src/lib/features/translation-terms/`, `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- Chép, không dùng chung: hai bảng về sau riêng nhau.
- Hộp chọn Truyện dùng `StoryDialog` sẵn có; mục lệnh ở ⋯ của bảng và ở trạng thái trống của bảng.
- Bản sao thiết kế chưa vẽ: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** gắn thuật ngữ vào hồ sơ Dùng chung (sau beta, cùng câu 27 của Kế hoạch đợt 5 và 6); nhập từ tệp.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, qua lệnh thật.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1939 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1939 đã duyệt Đạt.

## Không làm

Bảng thuật ngữ chung cho nhiều Truyện.

## Bàn giao

- **Đã đọc** 3/3 mục phiếu, 12/12 bước bắt đầu. Đọc thêm: phần còn lại của `terms.rs`, `clear.rs` (khuôn hoàn tác qua `core_events`), `wiki_reader.rs` (khi nào Wiki từ chối đọc), các tệp của `translation-terms/`, `StoryDialog.svelte`.
- **Lõi** `m10_tr/term_copy.rs`. Hai lệnh: `tr_term_copy_preview` (mọi Truyện khác, thêm phần xem trước khi có `from`) và `tr_term_copy` (`change` là `copy` hoặc `undo`, vì phiếu chỉ cho hai lệnh). Sự kiện `tr.terms_copied` giữ kết quả cho lượt gửi lại, và dấu nội dung từng mục để hoàn tác biết mục nào đã sửa; đổi trạng thái cũng là đã sửa.
- **Giao diện** `CopyTerms.svelte`, `copy-terms.ts`; mục lệnh ở ⋯ cạnh số thuật ngữ và ở trạng thái trống. Câu kể tối đa năm tên; hộp xem trước mở ra được đủ tên. `story-terms.ts` nghe thêm `trTermCopy` để «Tên theo ngôn ngữ» đọc lại.
- **Ca đỏ** mã cũ chưa có hai lệnh nên mọi ca mới đều đỏ vì thiếu lệnh; không ca nào là hồi quy. Cầu mẫu và lõi chạy chung `app/tests/fixtures/p-g91/term-copy.json`.
- **Số đo** 2.000 mục, bản gỡ lỗi, Linux: xem trước 81 ms, lấy 165 ms, hoàn tác 39 ms. Chưa đo Windows.
- **Ngoài phạm vi** một dòng ở `tools/ci_scope.sh` (tệp mẫu dùng chung, phien-code.md §3 cho phép).
- **Chỗ lệch bản sao** [nợ hình](../phat-trien/no-hinh/P-G91.md).
- **Câu hỏi cho TL**
  1. Truyện kia ở Lưu trữ hoặc tắt Wiki thì Wiki không cho đọc tên hồ sơ. Đã chọn: so hồ sơ bằng **tên gốc của thuật ngữ**. Truyện đọc được thì so bằng tên hồ sơ. Đúng ý không?
  2. «Cùng tên» chỉ xét tên chính của hồ sơ, không phân biệt hoa thường, có phân biệt dấu; không xét bí danh, không xét hồ sơ ở Lưu trữ và hồ sơ Dùng chung.
  3. Bảng chưa có cặp nào thì hộp liệt kê từng cặp của Truyện kia («Phần một · VI → EN»), vì phiếu chỉ nói cặp đang xem.
- **Tiêu hao** 1 phiên; không đọc được % hạn mức.

**Đóng phiếu (TL, 2/1):** PR #1939 đã gộp vào `main` qua PR ghép #1974. «Lấy từ Truyện khác…» ở bảng Thuật ngữ. Hai mục Nên sửa ở P-C53 hàng 4, 5.
