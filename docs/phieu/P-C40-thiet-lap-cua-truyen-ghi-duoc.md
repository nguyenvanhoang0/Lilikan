# P-C40 · Ghi được thiết lập riêng của Truyện: ngôn ngữ mặc định (lõi và lệnh)

- **Tạo lúc** 2026-12-30 10:45 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt, Soạn thảo.
- **Bản sửa của** Không có. Tách 30/12 từ [P-G24](P-G24-doi-ngon-ngu-tai-lieu.md) theo mô phỏng [#1375](https://github.com/nguyenvanhoang0/Lilikan/pull/1375). TL đã tra: `scope_settings` chỉ được ghi ở phiên bản mặc định và lúc nạp gói, không lệnh nào của tác giả ghi được. TL sửa 30/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1130.md). TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md).

- **Làn** C · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N6), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C40`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/configuration/module.rs` | dòng 45–150 | 45–150 | 429 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/configuration/received.rs` | dòng 15–75 | 15–75 | 179 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/configuration/local.rs` | dòng 95–180 | 95–180 | 356 |
| 4 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 279–291 | 279–291 | 251 |
| 5 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 202–209 | 202–209 | 249 |

## Mục tiêu

Viết một Truyện tiếng Anh: đặt ngôn ngữ mặc định của Truyện là «Tiếng Anh» một lần, Chương nào tạo sau đó cũng là tiếng Anh. Nay kho có sẵn chỗ lưu và lượt đọc đã theo, nhưng không lệnh nào ghi được, nên mọi Chương mới đều là tiếng Việt.

## Bất biến

1. Bản này chỉ nhận **`lang.default`**; mọi khóa khác trả `input.invalid`. Phiếu nào làm phần đọc của khóa nào thì mở khóa đó, kèm phép kiểm riêng: năm khóa trong danh mục nay chưa mã nào đọc, ghi được mà không đổi gì là nói sai.
2. Thiếu dòng là kế thừa: bỏ giá trị riêng thì về giá trị của cấp trên. Cấp trên của Truyện là bộ mặc định Truyện đã nhận lúc tạo, không phải giá trị Thư viện hiện tại. Chỉ nhận Truyện và Quyển, chưa nhận Thư viện.
3. Đổi thiết lập không chạm Chương, bản thảo đã có.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Đặt `lang.default` = `en` cho Truyện, tạo Chương, tạo bản thảo trong Truyện | cả hai là `en`; Chương cũ giữ nguyên |
| 2 | Đặt ở Quyển khác Truyện | Chương mới của Quyển theo Quyển |
| 3 | Bỏ giá trị riêng | về kế thừa; lượt đọc nói giá trị đến từ cấp nào |
| 4 | Khóa lạ, sai kiểu, ngoài tập giá trị, khóa nội bộ; thẻ ngôn ngữ sai dạng | `input.invalid`, không ghi |
| 5 | Giá trị bằng giá trị đang có; gửi lại cùng `op_id` | không ghi thêm, không sự kiện thứ hai |
| 6 | Truyện ở Lưu trữ; kho chỉ đọc | từ chối theo luật sẵn có |
| 7 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện | đi theo như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/configuration/` và bộ thử; `src-tauri/src/configuration.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (**một** lệnh `cfg_scope_set`, phiếu cho phép); một loại sự kiện ở `danh_muc_ma.toml` nếu chưa có loại dùng được; tệp sinh. Không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** nêu lượt tạo Chương, bản thảo đọc `lang.default` ở đâu và mọi khóa sẽ ghi được qua lệnh này.
- Lượt đọc là `cfg_scope_get`, đã trả giá trị hiệu lực và nguồn.
- Phép kiểm dạng thẻ ngôn ngữ giống [P-G24](P-G24-doi-ngon-ngu-tai-lieu.md); đặt hàm ở `common/`, phiếu sau dùng lại (đặt ở N3 thì thành phụ thuộc vòng: N3 đang đọc thiết lập từ N6).
- Màn đặt là một ô ở hộp «Ngôn ngữ…» của [P-F05](P-F05-menu-tai-lieu-du-lenh.md).
- Ý tưởng và bài hồ sơ tạo sau cũng theo ngôn ngữ này, vì cùng đọc `lang.default`; có một ca cho mỗi loại.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** màn Cài đặt của Truyện (đợt 6, câu 21 của chủ dự án); thiết lập theo máy.

## Tiến độ

- [ ] Kế hoạch
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
