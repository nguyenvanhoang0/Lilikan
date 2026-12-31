# P-G29 · Xuất Markdown: tên tệp mang đúng số Chương, Chương chưa tên vẫn nhận ra được (lõi)

- **Tạo lúc** 2026-12-30 12:45 (UTC+07:00)
- **Ảnh hưởng đến** Xuất Markdown.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 12:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1215-nhap-xuat.md), MD-146. TL đã đọc `export/snapshot.rs`: số ở tên tệp là thứ tự trong lượt xuất (`index + 1`), còn màn ghi «theo thứ tự trong Truyện». TL sửa 30/12 theo mô phỏng [#1408](https://github.com/nguyenvanhoang0/Lilikan/pull/1408). TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md). TL chốt 30/12 theo mô phỏng vòng 2 [#1416](https://github.com/nguyenvanhoang0/Lilikan/pull/1416). TL sửa 30/12 theo [đối chiếu giao diện 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2112-nhap-xuat.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1416 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-A94](P-A94-markdown-trong-noi-sao-luu.md)

## Mục lục đọc

**9 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G29`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/export/snapshot.rs` | dòng 60–170 | 60–170 | 337 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/export/files.rs` | dòng 1–120 | 1–120 | 413 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/export/markdown.rs` | dòng 1–60 | 1–60 | 132 |
| 4 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 215–235 | 215–235 | 108 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/export/snapshot.rs` | dòng 234–328 | 234–328 | 394 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/export/files.rs` | dòng 141–194 | 141–194 | 145 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 495–537 | 495–537 | 231 |
| 8 | `app/src/lib/features/transfer/export-session.ts` | dòng 40–52 | 40–52 | 42 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/export/mod.rs` | dòng 156–254 | 156–254 | 351 |

## Mục tiêu

Xuất Quyển 2 gửi biên tập: tệp là `026-Cầu Bến Gió.md` đến `050-…`, đúng số Chương người nhận thấy trong truyện. Xuất riêng Chương 26 cũng ra `026-`. Nay lượt nào cũng đánh từ `001`, nên Quyển 2 trông như Chương 1, và hai Chương chưa tên xuất riêng thì đè nhau.

## Bất biến

1. Số ở tên tệp là số Chương đang hiện trong Truyện, không phụ thuộc phạm vi xuất.
2. Hai Chương khác nhau không bao giờ ra cùng một tên tệp trong một thư mục của cùng Truyện.
3. Không tự xóa tệp nào; không đè khi chưa được đồng ý.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; Quyển 1 rồi Quyển 2 vào cùng thư mục | hai Quyển không xen nhau, không trùng số |
| 2 | Chương chưa có tên | tệp `026-Chương 26.md`, dòng đầu «# Chương 26»; nay là dấu `#` trống. Sao chép Markdown của một Chương cũng theo dòng này |
| 3 | Đưa một Chương lên đầu rồi xuất lại cả Truyện vào thư mục cũ | tệp mới theo số mới; kết quả nêu tên các tệp của lượt trước nay thừa, không xóa |
| 4 | Ngoại truyện (loại đánh số riêng, `own_seq`); loại không số (`none`) | `NT-001-Đêm hội đèn.md`, chưa tên thì dòng đầu «# Ngoại truyện 1»; chưa tên thì tệp `NT-001-Ngoại truyện 1.md`; loại không số: `KS-<tên>.md`, `KS-Chưa đặt tên.md` |
| 5 | Hai tệp ra cùng tên (chưa đặt tên, tên dài bị cắt giống nhau) | thêm « (2)», « (3)» trước `.md` |
| 6 | Truyện trên 999 Chương; tên có ký tự Windows cấm; tên rất dài | ít nhất ba chữ số, từ 1000 thì bốn; theo luật làm sạch sẵn có |
| 7 | Xuất cả Lưu trữ, hai Chương ở Lưu trữ cùng chưa có tên | `LT-Chưa đặt tên.md`, `LT-Chưa đặt tên (2).md`: Chương ở Lưu trữ **không có số**, dùng số cũ là trùng; kết quả nêu số tệp từ Lưu trữ |
| 8 | Truyện, Quyển không có Chương nào | câu trống sẵn có, nút Xuất mờ; mọi Chương đều ở Lưu trữ thì câu nói đánh dấu ô «Gồm cả Chương đang ở Lưu trữ». Nay chạy rồi báo «Đã xuất 0 tệp» (HD-256) |
| 9 | Thư mục đích đã mất, rút USB; đường dẫn Windows không nhận | «Không còn tới được nơi lưu: ổ đã rút hoặc đường dẫn đã mất.», nút «Chọn thư mục khác…». Nay ghi «Tệp có thể bị hỏng hoặc không phải của Lilikan» (HD-257) |
| 10 | Mở màn, chưa chọn thư mục | «Chưa chọn» màu chữ phụ; nút Xuất mờ có chú giải «Chọn thư mục đích trước» (HD-263) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/export/` và bộ thử; `crates/lilikan-core/src/foundation/n2_library/` (chỉ mở cách đánh số để dùng chung); `app/src/lib/features/transfer/` (câu báo, ca 8 đến 10, `vi.json`), `app/tests/`; sửa Bất biến 2 của P-A19 (ghi một dòng trỏ sang phiếu này). Không migration, không lệnh mới.

## Hợp đồng

- Số Chương lấy cùng cách tính với trang Truyện, không tính lại ở đây.
- **Tệp của lượt trước:** từ các việc xuất đã xong của kho này, cùng ngữ cảnh, cùng thư mục và **cùng phạm vi** (`op_jobs`, `op_item_results`): xuất cả Truyện thì so mọi lượt; xuất một Quyển thì chỉ so lượt của Quyển đó, để ca 1 không báo Quyển 1 là thừa; xuất một Chương thì chỉ so lượt của Chương đó; tệp còn trên đĩa và dấu băm khớp thì là tệp thừa. Tác giả đã sửa tệp, hay tệp lạ, thì không nhắc. Không ghi thêm tệp nào vào thư mục.
- Tệp thừa và số tệp từ Lưu trữ trả trong `receipt` (JSON sẵn có), cho cả Quyển, Truyện; khóa nào trống thì không ghi, cả hai trống thì `receipt` vẫn trống như nay (bộ thử `package_jobs.rs` chốt điều này); không đổi kiểu của `vault_job_status`.
- P-A94 dùng luật đặt tên này.
- Chương đang dùng nằm trong Quyển ở Lưu trữ cũng không có số ở trang Truyện: đặt tên theo `LT-`.
- «Sao chép Markdown» của một Chương dùng cùng dòng đầu với tệp xuất ở ca 2, 4, 7.
- Ca 9: `export_io` ở `export/files.rs` đổi lỗi chung nên mất lý do; dùng cách phân loại của `file_errors.rs` (`target_lost`, `path_rejected`). Ca thử chạy qua lõi thật, không đặt sẵn lý do.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05.
- **Ngoài miền:** xuất Word; gộp cả Quyển vào một tệp.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 3 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1523 đã duyệt Đạt.

## Không làm

Đổi nội dung Markdown, trừ dòng tên trống ở ca 2, 4 và 7 (ca 7: «# Chưa đặt tên»); xuất bản thảo ngoài Truyện.

## Bàn giao

**Trạng thái: chờ duyệt.** Đã đọc 9/9. Đọc thêm: phần còn lại của `export/`, `file_errors.rs`, màn Xuất (phiếu sửa chính các tệp này).

**Đã làm**

- **Tên tệp** (`export/naming.rs`): số lấy từ `read_chapters` của N2, không tính lại. Tên được đặt cho cả Truyện rồi mới lọc theo phạm vi, nên một Chương ra cùng tên ở mọi phạm vi. Hai tên chỉ khác chữ hoa coi là trùng, như Windows.
- **Biên nhận** có thêm `leftover_files` và `archived_count`, chỉ ghi khi có. Màn Xuất nêu cả hai.
- **Tệp thừa:** tệp do lượt trước cùng phạm vi ghi, còn nguyên trên đĩa, mà lượt này không ghi.
- **Màn Xuất:** ca 8, 9, 10. Chỉ đọc Lưu trữ khi Truyện có Quyển trống hoặc không có Chương.

**Ngoài Phạm vi sửa:** thêm hàm `destination_error` ở `n1_vault/file_errors.rs`, để `export_io` dùng đúng cách phân loại phiếu yêu cầu. Bên gọi cũ không đổi. `n2_library/` không phải sửa.

**Ca cũ đổi kỳ vọng:** các ca xuất riêng một Chương hay một Quyển ở `export/tests.rs`, `tests/replacement.rs`, `files.rs` chốt số `001`, nay là số Chương trong Truyện; Chương ở Lưu trữ nay là `LT-`.

**Giới hạn**

- Xuất một Chương ở Soạn thảo không hiện tệp thừa: màn đó ngoài phạm vi, biên nhận đã có dữ liệu.
- Mã đường dẫn Windows (3, 21, 206…) kiểm bằng ca sẵn có của `file_errors.rs`; ca 9 qua lõi thật mới chạy trên Linux tại máy.

**Câu hỏi cho TL**

1. Xuất có Lưu trữ rồi xuất lại không có: tệp `LT-…` của lượt trước bị nêu là thừa, theo đúng chữ của phiếu. Giữ vậy không? Đề xuất: giữ.
2. Loại không số chưa có tên: phiếu chỉ chốt tên tệp, đã chọn dòng đầu «# Chưa đặt tên» như ca 7.
3. Ba câu mới ở `transfer/vi.json` (tệp thừa, tệp từ Lưu trữ, mọi Chương ở Lưu trữ) do người làm đặt.

**Tiêu hao:** một phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1523 đã gộp vào `main` qua PR ghép #1572. Ba câu ở Bàn giao đã trả lời ở PR. Ca `g29_01` dựng đủ hai Quyển: P-F77 hàng 13.
