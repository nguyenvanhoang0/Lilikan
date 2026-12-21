# P-A40 · Sao lưu thiếu codec báo rõ mô-đun nào

- **Tạo lúc** 2026-12-19 08:20 (UTC+07:00)
- **Ảnh hưởng đến** thẻ sao lưu của [P-B28](P-B28-noi-man-sao-luu-lenh-that.md), lỗi trả qua [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md).
- **Bản sửa của** Không có. Mở 19/12 theo lượt kiểm 07:30 (🟠: thiếu codec chỉ ra `io.unreadable` không lý do; phần này ở N1, ngoài làn P-B24), chủ dự án đồng ý 08:14. Sửa 20/12 theo mô phỏng [#439](https://github.com/nguyenvanhoang0/Lilikan/pull/439), chủ dự án đồng ý 08:46.

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Thẳng · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** P-B28

## Mục lục đọc

**5 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A40`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 285–302 | 285–302 | 78 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/tests/scope_cases.rs` | dòng 1–53 | 1–53 | 143 |
| 3 | `crates/lilikan-core/src/common/error.rs` | dòng 7–28 | 7–28 | 93 |
| 4 | `docs/phat-trien/hop-dong/loi.toml` | dòng 28–28 | 28–28 | 124 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/package/tests/fixture.rs` | dòng 218–236 | 218–236 | 49 |

## Mục tiêu

Truyện A có một ý tưởng mà M1 chưa có codec. Sao lưu Truyện A: lỗi vẫn là `io.unreadable` nhưng có `fields[]` gồm `{field: "m01_idea", reason_key: "missing_codec"}`, để P-B28 hiện câu riêng «Chưa sao lưu được dữ liệu Ý tưởng» thay cho câu chung. Hiện chỉ có `detail` chẩn đoán kèm ID đối tượng.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` (chỉ `verify_module_objects` và chỗ gọi nó, thêm tham số `codecs`) và bộ thử `package/tests/`. Phiếu chỉ phủ mô-đun có dòng `objects` (`owner_part` của mô-đun); bảng không tạo `objects` (như `tr_sources`) do P-M38 thêm vào cùng hàm.

## Hợp đồng

- `fields[]` một mục cho mỗi `owner_part` thiếu codec (khác nhau, sắp theo tên); `field` là `owner_part`, `reason_key` là `missing_codec`. Giữ `detail` chẩn đoán như cũ.
- `verify_module_objects` nhận thêm `codecs`: `owner_part` chưa đăng ký codec → `missing_codec`; đã đăng ký mà `capture` bỏ sót đối tượng → `reason_key = "missing_record"` (lỗi của codec).
- Không thêm mã lỗi; `retry` theo `io.unreadable`. `loi.toml` đã ghi hai `reason_key` này (TL 20/12).

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Trả `fields[]`
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu có đúng một mục `fields[]`.
- [x] Thiếu codec ở hai mô-đun: hai mục, sắp theo tên; ID đối tượng của `m02_wiki` nhỏ hơn của `m01_idea` để bắt lỗi sắp sai.
- [x] Một mô-đun có nhiều đối tượng thiếu codec: một mục `fields[]`.
- [x] Codec đã đăng ký bỏ sót một đối tượng: `reason_key = "missing_record"`.
- [x] Ca «Missing module exchange record» hiện có vẫn đạt.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #463, Hà Đạt sau xét lại theo quy tắc tạm §1, CI 4/5 chỉ đỏ b33 Windows, chủ dự án cho gộp 20/12 18:41, `79f89fd`).

## Không làm

Viết codec; khóa chữ và câu giao diện (P-B28).

## Bàn giao

- Đã đọc: 5/5 (đọc thêm: `snapshot.rs` dòng 1–45, 170–340 và `snapshot/sql.rs` để sửa đúng chỗ gọi và kiểm `ORDER BY` trong CTE; `codecs.rs` để kiểm `CodecRegistry::get`; `package/tests/mod.rs` dòng 1–145 để dùng lại hàm dựng test; `P-M34`, `P-M38` qua `rg`, PR #439 và commit `540716f` để đối chiếu quy ước tên codec là `owner_part` và quyết định TL về `missing_codec`/`missing_record`/`loi.toml`).
- Đã xong: `verify_module_objects` trong `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` nhận thêm `codecs: &CodecRegistry<'_>`, truy vấn thêm `owner_part` với `ORDER BY owner_part, object_id`, gom theo `BTreeMap` (không trùng, sắp theo tên) với `reason_key = "missing_record"` khi `codecs.get(owner_part).is_some()` và `"missing_codec"` khi chưa đăng ký, giữ `detail = "Missing module exchange record for {id}"` (ID đầu tiên theo thứ tự đã sắp) và `retry` theo `io.unreadable` (`false`). Thêm 5 ca thử trong `package/tests/scope_cases.rs` (giữ nguyên ca cũ). Commit mã và Bàn giao trên nhánh PR #463 (xem `git log`).
- Kiểm:
  - Ca đỏ trước sửa: `cargo test -p lilikan-core --lib foundation::n1_vault::package::tests::scope_cases` → `2 passed; 5 failed` (5 ca mới đều trượt vì `error.fields == None`).
  - Sau sửa: `cargo fmt --check` đạt; `cargo clippy --all-targets -- -D warnings` đạt; `lilikan-core --lib` `985 passed; 0 failed; 1 ignored` (gồm 7/7 `scope_cases`); `import_package` `22 passed`; `rebuild_d03` `1 passed`; `lilikan-core --doc` `1 passed`; `lilikan` `121 passed; 0 failed; 2 ignored` + `error_catalog` `1 passed`; `lilikan-webview2` `0 tests`. Python: `kiem_tra.py` (`Đạt 2325 · Lỗi 0`), `kiem_hop_dong.py` (`Đạt 282 · Lỗi 0`), `check_boundaries.py` (`Đạt 293 · Lỗi 0`), `check_generated_ts.py` đạt, `kiem_bo_tep.py` đạt, `kiem_tim_mau.py` `52 queries` đạt, `unittest tools/test_generated_ts.py` `10/10 OK`. Không đổi kiểu TS sinh ra.
  - Chờ CI xanh trên GitHub (để trống ô Nghiệm thu cuối tới khi CI xong).
- Còn mở: `struct Wiki` cũ ở `package/tests/mod.rs` vẫn dùng `name() = "wiki"` nên không đổi (tránh làm lệch ca `c10_wiki_codec_is_independent_of_enablement`); ca `missing_record` mới dùng `PartialWikiCodec` đăng ký tên `"m02_wiki"` theo P-M34/P-M38. Phiếu kế được mở khóa sau khi gộp: `P-B28` (cùng các phụ thuộc khác) và `P-M38` (dùng chung chữ ký `verify_module_objects(..., codecs)`).
- Tiêu hao: không đo được (phiên Antigravity tự động, tiếp tục PR #463 sau khi VM mới có đủ cache Rust và gói Python).
**Câu hỏi cho chủ dự án:** Không có.
