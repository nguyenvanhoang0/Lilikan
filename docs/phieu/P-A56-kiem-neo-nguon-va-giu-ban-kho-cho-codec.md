# P-A56 · Nhập gói: kiểm bộ neo nguồn và cho codec biết Doc giữ bản kho

- **Tạo lúc** 2026-12-22 10:29 (UTC+07:00)
- **Ảnh hưởng đến** [P-M35](P-M35-codec-goi-timeline.md) (#528, điểm C).
- **Bản sửa của** Không có. Chủ dự án chốt tách 21/12 19:29 trên #528. Cho viết phiếu 22/12 10:28; tách khỏi P-A55 vì là cơ chế khác.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A55](P-A55-so-khop-truoc-nhap-va-id-nguon-khi-sao-chep.md) đã gộp 22/12 #559, cùng `import/` và `ImportLoadContext`); **Mở khóa** [P-M35](P-M35-codec-goi-timeline.md)

## Mục lục đọc

**4 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A56`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/reader.rs` | dòng 343–413 | 343–413 | 201 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 502–577 | 502–577 | 171 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 192–269 | 192–269 | 237 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 98–121 | 98–121 | 125 |

## Mục tiêu

Gói sửa tay khai phần cảnh dùng lần gắn 99 của một neo chỉ có lần gắn 1. Nhập gói trả `io.unreadable` trước khi ghi: không thêm Truyện, không thêm việc Cần gắn lại. Hiện nay lượt nhập đã ghi một Truyện và một việc.

## Bất biến

1. **Bộ ba phải có thật.** Codec khai được nơi trong bản ghi giữ (neo, số lần gắn, Doc). N1 so từng bộ với bản ghi `anchor_revision` và Doc trong gói. Thiếu neo, thiếu lần gắn hoặc neo thuộc Doc khác: `io.unreadable`.
2. **Trước mọi lô ghi.** Phép kiểm chạy khi đọc gói, cho cả xem trước, nhập và phục hồi. Bộ trống thì bỏ qua; chỉ có một phần (neo mà thiếu số lần gắn) là sai.
3. **Đường dẫn lồng** theo cách viết của P-A46 (`parts[].prose_anchor_id`), nhiều bộ trong một bản ghi.
4. **Kết quả thật của Doc.** `ImportLoadContext` trả lời «Doc này giữ bản ở kho không» theo kết quả N1 đã áp, kể cả khi quyết định đến từ Chương chứa Doc. Lựa chọn trực tiếp cho Doc ưu tiên hơn Chương, riêng Truyện không truyền lựa chọn giữ xuống Doc. Doc có ở kho mà không do quyết định giữ thì trả «không».
5. **Codec cũ không đổi:** không khai bộ neo thì không kiểm thêm.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu bằng codec giả | `io.unreadable`; đếm mọi bảng nghiệp vụ không đổi |
| 2 | Neo có trong gói nhưng thuộc Doc khác | `io.unreadable` |
| 3 | Hai bộ trong một bản ghi, bộ thứ hai sai | `io.unreadable` |
| 4 | Bộ trống; bộ thiếu số lần gắn | đạt; `io.unreadable` |
| 5 | Gói đúng, nhập và phục hồi | đạt |
| 6 | Chọn Giữ bản kho thẳng cho Doc | codec đọc được «giữ» |
| 7 | Chọn Giữ bản kho cho Chương chứa Doc | codec đọc được «giữ» |
| 8 | Doc giống hệt, dùng lại; Doc lấy bản gói; Doc Sao chép | «không giữ» ở cả ba |
| 9 | Ngắt rồi chạy lại cùng `job_id` ở ca 6, 7 | cùng câu trả lời |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/`, `crates/lilikan-core/src/foundation/n1_vault/package/` (bộ đọc, `codecs.rs`), bộ thử của hai thư mục. Không sửa mô-đun.

## Hợp đồng

- Thêm phương thức mặc định cho cả `PackageCodec` và `RestoreCodec`, không đổi chữ ký đang có. Không lệnh, không mã lỗi mới.
- Doc dùng lại vì giống hệt trả «không giữ»: neo của nó trùng bản gói nên codec không cần hòa giải.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- Ngoài miền: sửa hoặc đoán lại neo hỏng trong gói.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Kiểm bộ neo khi đọc gói
- [x] Kết quả giữ bản kho của Doc
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Chín ca của Bảng ca đạt; ca 1–4, 6, 7 đỏ trước khi sửa.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hòa giải neo, mở việc `lost` hay `anchor_relink` (thuộc #528).

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục, 4/4 mục phiếu, 1/1 mục Rust. Đọc thêm #577 và #583 để áp điều kiện, mẫu PR và SO_HUU.toml để đối chiếu phạm vi. Tra codecs.rs, reader/{identity,references}, snapshot/document_records, reference_path, apply/{modules,receipts} và nhánh xử lý đầu trong apply.rs, reconcile.rs để kiểm đường đọc, ánh xạ và biên nhận. Tra DDL neo, bộ thử import, N2 chapter/empty_items và N4 write_revision để dựng hai Doc khác nhau, ngắt đúng lô.
- **Đã xong** Ba điều kiện #583. Hai trait mặc định không khai bộ. Bộ đọc chung đối chiếu từng phần tử với Doc, neo và lần gắn nguồn trước ghi. Doc ưu tiên hơn Chương, Truyện không truyền lựa chọn giữ. Codec hỏi theo ID đích, chỉ đầu khác gói thực sự giữ mới trả đúng. Tiếp tục cùng việc dùng kết quả của đúng đầu đã commit.
- **Kiểm** 7 bài Rust phủ 9 ca. Ca 1–4 đỏ trên mã cũ qua xem trước thư mục/ZIP, nhập và phục hồi. So số dòng mọi bảng và đích phục hồi. Ca 6–7 đỏ với truy vấn tạm. Ca 9 chạy liền xanh, mở lại đỏ khi thiếu đọc biên nhận, nay xanh cả hai và chỉ nạp một lần. Đối chiếu đầu sau nhập cho các lựa chọn và biên #577. Bộ trống, đúng và codec cũ là hồi quy. fmt, Clippy, cargo test (1.791 đạt, 4 bỏ qua), SQLite, hợp đồng, mọi check_*.py và ba lệnh pnpm đạt. B16 lỗi khi kiểm nhanh đã qua ở bộ đầy đủ. Tra incident.rs để xác định lỗi khởi chạy tiến trình con.
- **Còn mở** Không còn (PR #583, Hà Đạt vòng 1, CI 5/5, gộp `6d4f7d6` 22/12). Nên sửa của vòng 1 (gộp hai khai báo trùng của `Fake` trong `outside_package.rs`) để lượt bổ sung bộ thử.
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không còn. Theo MHT-02, MHT-05, MHT-06. Không sửa hay đoán neo, không mở việc gắn lại.
