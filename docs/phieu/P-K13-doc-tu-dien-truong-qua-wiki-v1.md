# P-K13 · Hợp đồng đọc Wiki trả được định nghĩa trường

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md), mô-đun nào ghi giá trị theo trường của Wiki.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1174](https://github.com/nguyenvanhoang0/Lilikan/pull/1174). [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 2 (TL 29/12). TL sửa theo mô phỏng [#1220](https://github.com/nguyenvanhoang0/Lilikan/pull/1220) 29/12. TL sửa theo mô phỏng [#1230](https://github.com/nguyenvanhoang0/Lilikan/pull/1230) 29/12.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Hợp đồng · **Mô phỏng** #1230 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)

## Mục lục đọc

**15 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K13`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 165–219 | 165–219 | 358 |
| 2 | `docs/phat-trien/hop-dong/doc/wiki.v1.toml` | dòng 1–60 | 1–60 | 605 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/definition.rs` | dòng 1–120 | 1–120 | 392 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 42–90 | 42–90 | 117 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/definition.rs` | dòng 239–293 | 239–293 | 188 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/read_model.rs` | dòng 386–398 | 386–398 | 67 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/value.rs` | dòng 173–177 | 173–177 | 22 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 271–279 | 271–279 | 25 |
| 9 | `crates/lilikan-core/src/contracts/fixture.rs` | dòng 132–188 | 132–188 | 123 |
| 10 | `docs/phat-trien/hop-dong/kiem_hop_dong.py` | dòng 670–688 | 670–688 | 71 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/tests/migration.rs` | dòng 73–86 | 73–86 | 51 |
| 12 | `crates/lilikan-core/src/modules/m02_wiki/tests/wiki_reader.rs` | dòng 96–140 | 96–140 | 170 |
| 13 | `docs/phat-trien/hop-dong/kiem_hop_dong.py` | dòng 510–520 | 510–520 | 61 |
| 14 | `crates/lilikan-core/src/modules/m02_wiki/definition.rs` | dòng 500–512 | 500–512 | 30 |
| 15 | `crates/lilikan-core/src/contracts/mod.rs` | dòng 35–68 | 35–68 | 112 |

## Mục tiêu

M7 ghi «tuổi của Hạnh là mười bảy» (chữ) cho một trường kiểu số. Lõi hỏi `wiki.v1` định nghĩa của trường, thấy kiểu số và từ chối, nêu trường. Nay M7 không có đường nào biết kiểu, và nhận cả giá trị cho một trường không tồn tại.

## Bất biến

1. Hỏi theo **lô mã**, đúng hai câu SQL đọc từ điển cho mọi cỡ lô (định nghĩa, tùy chọn), không kể phần kiểm phạm vi và công tắc; không N+1.
2. Trả đúng từ điển của `scope_id`, gồm trường có sẵn và trường tự tạo. **Không** lấy thêm từ Thư viện, đúng luật M2 hôm nay; trường Dùng chung thì hỏi bằng phạm vi Thư viện.
3. Mã không có thì trả là không có, không làm hỏng cả lô.
4. Các phương thức cũ, JSON Schema cũ và bản giả cũ không đổi nghĩa.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Trường chữ, số có đơn vị, ngày, tùy chọn, tham chiếu | đủ kiểu, đơn vị, danh sách tùy chọn (ID, tên, đang ẩn) |
| 2 | Mã lạ lẫn trong lô mười mã | chín mục và một mã ở `missing` |
| 3 | Trường, tùy chọn đang ẩn | vẫn trả, có cờ ẩn |
| 4 | Hai Truyện có trường tự tạo trùng tên | đúng trường của phạm vi hỏi |
| 5 | Wiki tắt | `contract.provider_off` như phương thức khác |
| 6 | Bản giả Python và bên thật trên cùng dữ liệu | cùng kết quả |
| 7 | Mã chỉ có ở từ điển Thư viện, hỏi bằng phạm vi Truyện | ở `missing` |
| 8 | 0 mã, 201 mã, mã lặp | hai ca đầu `input.invalid` ở `codes`; mã lặp trả lặp |

## Phạm vi sửa

`crates/lilikan-core/src/contracts/wiki.rs`, `docs/phat-trien/hop-dong/doc/wiki.v1.toml`, JSON Schema, bản giả và `kiem_hop_dong.py` (chỉ thêm, phiếu cho phép); `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` và bộ thử; mọi bên cài `WikiProvider` trong bộ thử M3, M6, M7, M10 (thêm một hàm ngắn); `docs/phat-trien/sqlite/du_lieu_mau/wiki_truong.sql` (mới), `crates/lilikan-core/src/modules/m02_wiki/definition.rs` (mở câu đọc), `crates/lilikan-core/src/contracts/mod.rs`, `crates/lilikan-core/src/contracts/fixture.rs` và `fixture/tests.rs` (phiếu cho phép). Không migration.

## Hợp đồng

- Phương thức mới `attribute_definitions(tx, scope_id, codes)`: 1 đến 200 mã, ngoài cận `input.invalid` ở `codes`; mã lặp trả lặp đúng thứ tự như `profile_get`; mã rỗng vào `missing`; phạm vi không có trả `notfound.object`. Trả `items` theo thứ tự hỏi và `missing`; tùy chọn xếp theo `sort`, rồi `option_id`. Mỗi mục: `code`, `label`, `kind`, `unit`, `options`, `hidden`. Kho không ghi trường tham chiếu nhận một hay nhiều hồ sơ, nên hợp đồng không trả điều đó.
- Thêm phương thức vào hợp đồng cùng phiên bản `wiki.v1`: chỉ thêm, không đổi cái cũ. Phương thức **bắt buộc cài** trong trait, không thân mặc định: bên thật có hai bản (Transaction, Connection), quên một bản phải lộ ra lúc biên dịch.
- **Dữ liệu mẫu:** thêm năm trường đủ năm kiểu, một trường ẩn, một tùy chọn ẩn và một trường chỉ có ở Thư viện vào **tệp mới** `du_lieu_mau/wiki_truong.sql`, nạp sau `workspace.sql` ở `kiem_hop_dong.py` và ở ca thử mới của M2. Không thêm vào `workspace.sql`: năm ca M2 nạp tệp đó vào kho bản `0001`, chưa có bảng từ điển (mô phỏng đã chạy, năm ca đỏ).
- Thêm hàm tham chiếu của phương thức mới vào `THAM_CHIEU`: thiếu thì bộ kiểm vẫn xanh mà không so gì.
- Cận 200: một hàm nhận cận ở `contracts/mod.rs`, `validate_id_batch` gọi lại; bên thật và bản giả dùng chung.
- #1182 và #1197 cũng sửa `wiki_reader.rs`: bên gộp sau lấy `main`.
- Mô tả ở hợp đồng ghi: bên ghi chịu trách nhiệm từ chối; hợp đồng này chỉ đọc.

## Miền hỗ trợ

- Trong miền: MHT-02; 500 trường.
- **Ngoài miền:** đọc giá trị của trường; sửa từ điển.

## Tiến độ

- [x] Kế hoạch: không nộp, theo [lam-tu-dong.md](../quy-trinh/lam-tu-dong.md) mục 4
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt.
- [x] Bộ thử hợp đồng của `wiki.v1`, M3, M6, M7, M10 đạt; hai bộ thử đang `panic!` với phương thức lạ được thêm nhánh, kỳ vọng khác giữ nguyên.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1260 đã duyệt Đạt.

## Không làm

Kiểm kiểu ở M7 (P-E43); giao diện.

## Bàn giao

- **Đã đọc** 15/15. Đọc thêm: báo cáo mô phỏng #1230; `definition.rs` 293–395 (đổi kiểu có giữ tùy chọn không); `catalog.rs` 22–50 (tên trường có sẵn cho dữ liệu mẫu); hai bộ thử đếm câu SQL có sẵn, để làm theo.
- **Đã xong** `wiki.v1` có `attribute_definitions`: hỏi 1 đến 200 mã, nhận kiểu, đơn vị, tùy chọn và cờ ẩn, đọc bằng hai câu SQL. Chỉ đọc từ điển của phạm vi được hỏi. Có kiểu Rust, JSON Schema, ba ca bản giả, hàm tham chiếu Python và từ điển mẫu `wiki_truong.sql`. Các phương thức và ca giả cũ giữ nguyên.
- **Đỏ trước** Tám ca ở `tests/wiki_reader/attribute_definitions.rs` đều đỏ khi bên thật còn là thân tạm (mọi mã vào `missing`), vì mã cũ chưa có phương thức để gọi. Sau đó gài sáu lỗi vào mã đúng, lỗi nào cũng có ca đỏ: lấy thêm từ Thư viện, bỏ trường ẩn, tùy chọn lẫn phạm vi, sai thứ tự, trả tùy chọn của kiểu cũ, đọc từng mã.
- **Kiểm** Trên cây đã lấy `main`: fmt, clippy, kiểu TS, mọi `check_*.py` đạt; `kiem_tra.py` 2457, `kiem_hop_dong.py` 770. Lõi 3611 ca đạt, Tauri 423 ca đạt. Ba ca `p_c13` về tệp chỉ đọc hỏng do chạy bằng root; người dùng thường thì đạt 21/21. App `check`, `lint`, `format:check` đạt. Không có ca Người kiểm.
- **Cần biết khi gộp** Đã lấy `main` sau #1238 (có #1182, #1197); xung đột chỉ ở phần `use` của `wiki_reader.rs`. PR nào thêm bên cài `WikiProvider` mới thì phải thêm hàm này mới biên dịch được. Chữ chẩn đoán của lỗi cận lô đổi từ «IDs» thành «items» vì hàm nay dùng chung; mã lỗi và trường lỗi không đổi.
- **Còn mở** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md) dùng phương thức này để từ chối giá trị sai kiểu ở M7.
- **Tiêu hao** Một phiên, không đo được % hạn mức.

**Câu hỏi cho TL:** Trường đổi từ kiểu `option` sang kiểu khác vẫn giữ tùy chọn trong kho. Phiếu không nói hợp đồng có trả chúng không. Đã chọn trả danh sách trống, như danh sách chọn của M2, và ghi điều này vào mô tả hợp đồng. Có đúng ý không?

**Đóng phiếu (TL, 30/12):** PR #1260 đã gộp vào `main` qua PR ghép #1298. TL trả lời: đúng ý, trả danh sách trống khi trường không còn là kiểu `option`.
