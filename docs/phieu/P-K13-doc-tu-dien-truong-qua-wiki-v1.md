# P-K13 · Hợp đồng đọc Wiki trả được định nghĩa trường

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md), mô-đun nào ghi giá trị theo trường của Wiki.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1174](https://github.com/nguyenvanhoang0/Lilikan/pull/1174). [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 2 (TL 29/12).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)

## Mục lục đọc

**6 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K13`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 165–219 | 165–219 | 358 |
| 2 | `docs/phat-trien/hop-dong/doc/wiki.v1.toml` | dòng 1–60 | 1–60 | 605 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/definition.rs` | dòng 1–120 | 1–120 | 392 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/value.rs` | dòng 21–52 | 21–52 | 103 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 158–197 | 158–197 | 87 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 42–90 | 42–90 | 117 |

## Mục tiêu

M7 ghi «tuổi của Hạnh là mười bảy» (chữ) cho một trường kiểu số. Lõi hỏi `wiki.v1` định nghĩa của trường, thấy kiểu số và từ chối, nêu trường. Nay M7 không có đường nào biết kiểu, và nhận cả giá trị cho một trường không tồn tại.

## Bất biến

1. Hỏi theo **lô mã**, một lượt đọc cho cả lô; không N+1.
2. Trả đúng định nghĩa **đang hiệu lực** của phạm vi: trường của Truyện, trường mặc định và trường Dùng chung, đúng luật mà trang hồ sơ đang dùng.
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

## Phạm vi sửa

`crates/lilikan-core/src/contracts/wiki.rs`, `docs/phat-trien/hop-dong/doc/wiki.v1.toml`, JSON Schema, bản giả và `kiem_hop_dong.py` (chỉ thêm, phiếu cho phép); `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` và bộ thử; mọi bên cài `WikiProvider` trong bộ thử (chỉ thêm hàm mặc định). Không migration.

## Hợp đồng

- Phương thức mới `attribute_definitions(tx, scope_id, codes)`: tối đa 200 mã, trả `items` theo thứ tự hỏi và `missing`. Mỗi mục: `code`, `label`, `kind`, `unit`, `options`, `hidden`. Kho không ghi trường tham chiếu nhận một hay nhiều hồ sơ, nên hợp đồng không trả điều đó.
- Thêm phương thức vào hợp đồng cùng phiên bản `wiki.v1`: chỉ thêm, không đổi cái cũ.
- Mô tả ở hợp đồng ghi: bên ghi chịu trách nhiệm từ chối; hợp đồng này chỉ đọc.

## Miền hỗ trợ

- Trong miền: MHT-02; 500 trường.
- **Ngoài miền:** đọc giá trị của trường; sửa từ điển.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt.
- [ ] Bộ thử hợp đồng của `wiki.v1`, M3, M6, M7 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Kiểm kiểu ở M7 (P-E43); giao diện.

## Bàn giao

Điền trước khi mở PR.
