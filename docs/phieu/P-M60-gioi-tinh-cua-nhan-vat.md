# P-M60 · Trường Giới tính có sẵn, để trống được, cho hồ sơ Wiki

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** cây gia đình và xưng hô tự tính (phần còn lại của 8A-3), giao diện Wiki (P-B47, dự kiến).
- **Bản sửa của** Không có. Xưng hô ở A18 cần giới tính để phân biệt chú với cô, mà Wiki chưa có chỗ ghi; chủ dự án đồng ý 23/12 09:24. Sửa 23/12 (TL) theo mô phỏng #697, chủ dự án đồng ý 22:07: so sau khi nhập theo mã, trường `gender` của tác giả, hai giá trị, bộ thử phải sửa. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: bỏ hàng mục lục trùng, chỉ sang định nghĩa «thiếu» của P-B91.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** S · **Hạng** Thường · **Dấu** Schema · **Mô phỏng** #697 đã duyệt 23/12 · **Trạng thái** dang_lam · **Nhận** linhLan22
- **Cần có trước** — ([P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md) đã gộp); **Mở khóa** phiếu cây gia đình và xưng hô (chưa viết)

## Mục lục đọc

**11 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M60`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 23–41 | 23–41 | 63 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 83–106 | 83–106 | 140 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/definition.rs` | dòng 280–370 | 280–370 | 348 |
| 4 | `docs/phat-trien/sqlite/workspace/m02_wiki/0002_dinh_nghia_truong.sql` | dòng 1–30 | 1–30 | 175 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/load/fields.rs` | dòng 131–190 | 131–190 | 188 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/copy/fields.rs` | dòng 72–110 | 72–110 | 176 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/package/load/fields.rs` | dòng 270–293 | 270–293 | 86 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 274–331 | 274–331 | 177 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 270–300 | 270–300 | 104 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 255–263 | 255–263 | 26 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/tests/migration.rs` | dòng 85–155 | 85–155 | 186 |

## Mục tiêu

Hồ sơ Nhân vật có sẵn trường «Giới tính» với ba lựa chọn Nam, Nữ, Khác. Tác giả chọn Nữ cho Hạnh, đổi tên lựa chọn «Nữ» thành «Con gái»: phần mềm vẫn hiểu Hạnh là nữ. Lão Lục để trống: không ai đoán thay.

## Bất biến

1. **Để trống là hợp lệ và là mặc định.** Không suy từ tên, xưng hô hay quan hệ. Không có trong danh sách trường bắt buộc nào.
2. **Hiểu theo mã, không theo chữ.** Ba lựa chọn có sẵn mang mã `male`, `female`, `other`; đổi tên, ẩn, đổi thứ tự không đổi mã. Lựa chọn tác giả tự thêm không có mã và đọc ra như chưa biết.
3. **Bù cho phạm vi đã có**, qua `initialize_scope` như các mặc định khác: chạy lại không nhân đôi, không ghi đè tên đã sửa. Khi nào một phạm vi tính là thiếu: Hợp đồng của [P-B91](P-B91-muc-mac-dinh-cua-wiki.md).
4. **Không đụng trường tác giả đã tạo.** Phạm vi đã có trường mã `gender` do tác giả tạo thì giữ nguyên trường đó, không thêm lựa chọn, đọc ra chưa biết.
5. **Gói và sao chép giữ mã.** Nhập gói, sao chép hồ sơ sang phạm vi khác khớp lựa chọn theo mã trước, theo tên sau. Gói cũ không có mã thì khớp theo tên như hiện nay. Bước so sau khi nhập (`equivalent` ở `package/load/fields.rs`) nay so theo tên, nên phải so theo mã khi hai bên cùng có mã; không sửa thì nhập vào Truyện đã đổi tên «Nữ» hỏng cả lượt. Khi **sao chép trong cùng kho**, lựa chọn không mã chỉ khớp tên với lựa chọn không mã; khi **nhập gói** thì khớp tên với mọi lựa chọn.
6. **Lựa chọn có mã đi vào trường `gender` của tác giả** (nhập gói, sao chép): khớp theo tên, thiếu thì thêm lựa chọn **không** mang mã, nên đọc ra chưa biết. Phục hồi vào kho mới giữ nguyên văn.
7. **Hồ sơ có hai giá trị `gender`** mang mã khác nhau: chưa biết, không chọn thay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | Hạnh `female`, Lão Lục chưa biết |
| 2 | `initialize_scope` hai lần, giữa hai lần đổi tên và ẩn một lựa chọn | ba lựa chọn, tên và cờ ẩn giữ |
| 3 | Chọn lựa chọn tự thêm «Rồng cái» | giá trị lưu đúng, đọc ra chưa biết |
| 4 | Truyện có trường chữ mã `gender` từ trước | trường cũ nguyên, đọc ra chưa biết |
| 5 | Sao lưu rồi phục hồi vào kho mới, lựa chọn đã đổi tên | vẫn `female` |
| 6 | Sao chép hồ sơ sang Truyện có «Nữ» tên khác | trỏ đúng lựa chọn mã `female` của Truyện đích |
| 7 | Nhập gói tạo trước phiếu này | như hiện nay, trừ gói có trường `gender` khác kiểu: `conflict.state` theo quy tắc chung của P-M34 |
| 8 | Migration trên kho có lựa chọn tự đặt | hàng cũ nguyên, mã trống |
| 9 | **Nhập gói** (không phải phục hồi) vào Truyện đã đổi tên «Nữ» thành «Con gái»; nhập lại lần nữa | cả hai lượt đạt, trỏ lựa chọn `female`, không thêm lựa chọn |
| 10 | Truyện đích có trường `gender` tự tạo, kiểu `option`; nhập hồ sơ `female` | trường giữ nguyên, thêm lựa chọn không mã, đọc ra chưa biết |
| 11 | Trường có sẵn đã đổi sang kiểu chữ, gọi lại `initialize_scope` | trường giữ nguyên, không lỗi |
| 12 | Hồ sơ có hai giá trị `male`, `female` | chưa biết |
| 13 | Sao chép trong cùng kho: nguồn có «Con gái» tự thêm, đích đổi «Nữ» thành «Con gái» | không khớp vào `female`; đọc ra chưa biết |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (danh mục mặc định, định nghĩa, `package/`, `copy/`, bộ thử), một migration mới của `m02_wiki`. Hai bộ thử sẽ đỏ và được sửa: `m02_wiki/tests/migration.rs` (số thứ tự `2`, danh sách định nghĩa) và `tests/wiki_reader/scope.rs` (`INSERT` không nêu cột). P-M48 (#606) đã sửa `package/` và đã gộp: làm trên `main` mới nhất.

## Hợp đồng

- Migration: `wiki_attribute_options.builtin_code TEXT`, chỉ mục duy nhất `(scope_id, attribute_code, builtin_code) WHERE builtin_code IS NOT NULL`.
- Trường mã `gender`, kiểu `option`, không theo mốc, mục gợi ý `overview`. Giao diện chỉ gợi ý ở hồ sơ Nhân vật; lõi không chặn nhãn khác.
- `profile_gender(conn, profile_id) -> Option<Gender>` với `Male`, `Female`, `Other`; theo chuyển hướng gộp.
- Bản ghi lựa chọn trong gói thêm trường tùy chọn `builtin_code`; `codec_version` giữ 1.
- Ba mã lấy từ `[m02.attribute] gender_code` của `danh_muc_ma.toml` (TL thêm ở PR danh mục 23/12), không chép tay ở mã.
- App chưa nơi nào gọi `initialize_scope`: gộp phiếu này xong, trường chỉ hiện ở Truyện thật sau khi [P-B91](P-B91-muc-mac-dinh-cua-wiki.md) gộp.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-13. Ngoài miền: giới tính đổi theo mốc; bản app cũ đọc gói mới (chưa phát hành).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [ ] Migration, danh mục, hàm đọc
- [ ] Gói, sao chép, Bàn giao

## Nghiệm thu

- [ ] Mười ba ca của Bảng ca đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đưa giới tính vào `wiki.v1` và tính xưng hô (phiếu sau); giao diện; gợi ý giới tính từ bản văn.

## Bàn giao
