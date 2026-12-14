# P-A27 · Dọn dẹp làn A đợt 2: điểm ngắt tệp tạm, nền ca đường dài, tách tệp thử quá dài

- **Tạo lúc** 2026-12-14 20:10 (UTC+07:00)
- **Ảnh hưởng đến** [P-A14](P-A14-dong-ho-va-diem-ngat-cho-bo-thu-rust.md) (vị trí điểm ngắt `vault.after_tmp_write`), [P-A21](P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md) (ca 6), [P-A24](P-A24-sieu-du-lieu-phien-ban-anh.md) (tệp thử chụp gói), `docs/phieu/README.md`
- **Bản sửa của** Gom các mục Nên sửa của P-A14, P-A21, P-A24 (đã gộp) mà PR của phiếu đó chưa làm; TL đã đối chiếu lại với mã trên `main` 2ce8152 ngày 14/12.

- **Làn** A · **Bước** Đợt 2 (dọn dẹp) · **Cỡ** S · **Hạng** Thẳng · **Trạng thái** cho_duyet · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** P-A14, P-A21, P-A24 (đều đã xong); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A27`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/quy-uoc-ma.md` | 3. Rust | 63–74 | 302 |
| 2 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–42 | 2.293 |
| 3 | `docs/phieu/P-A14-dong-ho-va-diem-ngat-cho-bo-thu-rust.md` | Bảng ca | 32–44 | 239 |
| 4 | `docs/phieu/P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md` | Bảng ca | 36–50 | 292 |

## Mục tiêu

Ba việc nhỏ, độc lập, mỗi việc kiểm được:

1. **Điểm ngắt `vault.after_tmp_write` đứng trước nhánh rẽ.** Ở `n1_vault/assets.rs`, điểm ngắt nay nằm trong nhánh «tệp đích chưa có» (sau `if path.try_exists()?`), nên bộ thử không ngắt được ở đường dùng lại tệp đích đã có. Chốt của P-A14 (09/12): điểm này là «tệp tạm đã ghi và đồng bộ, trước khi rẽ nhánh công bố hay dùng lại». Dời lên trước `if path.try_exists()?`. Ví dụ: kho đã có tệp ảnh cùng SHA-256, ghi lại ảnh đó, ngắt ở điểm này → tệp tạm còn trên đĩa như khi tiến trình bị ngắt, tệp đích giữ nguyên byte, không đổi dòng nào ở `asset_objects`; hành vi khi mở lại kho giữ đúng như ca ngắt đang có ở nhánh «chưa có».
2. **Nền của ca 6 P-A21 không phụ thuộc độ sâu thư mục build.** `returns_path_error_before_opening_a_supported_long_path` (`common/file_ops/tests.rs`) dựng đường dẫn đúng 270 đơn vị UTF-16 từ `OUT_DIR` và `expect` khi thư mục đó dài hơn 269 đơn vị, nên ca panic nếu repo nằm ở thư mục lồng sâu. Thử lần lượt `OUT_DIR`, rồi thư mục tạm của hệ điều hành; ca vẫn kiểm đúng 270 đơn vị và đúng hai kết quả của bảng ca (hẹn lỗi 206 thì dừng trước I/O, bỏ lịch lỗi thì mở được). Không có nền nào đủ chỗ thì ca báo rõ lý do trong thông báo lỗi, không panic ở dòng `expect` mơ hồ.
3. **Tệp thử chụp gói dưới khoảng 400 dòng.** `n1_vault/package/tests/capture_cases.rs` dài 532 dòng, vượt quy ước «tệp quá khoảng 400 dòng thì tách» ([quy-uoc-ma.md](../quy-trinh/quy-uoc-ma.md) §3). Tách ca siêu dữ liệu ảnh (`captures_asset_version_metadata` của P-A24) và nhóm ca phạm vi (`story_excludes_reverse_placements_from_another_scope`, `missing_codec_cannot_silently_drop_selected_module_objects`) sang tệp riêng cạnh `capture_cases.rs`, khai ở `tests/mod.rs`. Chỉ di chuyển, không đổi nội dung ca; số ca của nhóm `package` trước và sau tách bằng nhau.

## Bất biến

Phiếu Hạng Thẳng, không có bất biến mới. Hành vi sản phẩm không đổi, trừ vị trí điểm ngắt ở việc 1 (chỉ tồn tại khi `cfg(test)`).

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/assets.rs` (chỉ dời một dòng `breakpoint!`), `crates/lilikan-core/src/foundation/n1_vault/storage/tests/assets/` (ca ngắt ở đường dùng lại), `crates/lilikan-core/src/common/file_ops/tests.rs`, `crates/lilikan-core/src/foundation/n1_vault/package/tests/`. Không chạm mã sản phẩm khác, migration, `src-tauri/`, `app/`.

## Hợp đồng

Không đổi.

## Điểm nối

- `P-A14` → macro `breakpoint!` ở `common/breakpoint.rs`; ca ngắt tệp tạm ở `n1_vault/storage/tests/assets/breakpoint.rs` (hằng `AFTER_TMP_WRITE`).
- `P-A21` → `with_faults`, `open`, `Fault::PathTooLong` ở `common/file_ops/`; ca 6 ở `common/file_ops/tests.rs`.
- `P-A24` → ca siêu dữ liệu ảnh ở `package/tests/capture_cases.rs`, ảnh mẫu `asset-version.jpg` cạnh tệp.

## Dữ liệu

Không có migration.

## Miền hỗ trợ

Chỉ các mã MHT: không thêm đầu vào hỗ trợ mới. Việc 1 giữ MHT-02 (kho do Lilikan tạo): ngắt giữa lúc ghi ảnh không để tệp đích sai byte.

## Tiến độ

- [x] Việc 1: ca ngắt ở đường dùng lại đỏ trước, rồi dời điểm ngắt (ca đang có ở nhánh «chưa có» vẫn đạt)
- [x] Việc 2: nền thay thế cho ca 6 (kiểm bằng cách chạy ca với `OUT_DIR` giả lập dài hơn 269 đơn vị)
- [x] Việc 3: tách tệp thử, so số ca trước và sau
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Việc 1: ngắt ở `vault.after_tmp_write` khi tệp đích đã có → tệp đích giữ nguyên byte, tệp tạm còn như khi bị ngắt, `asset_objects` không đổi; mở lại kho cho cùng kết quả với ca ngắt hiện có
- [x] Việc 2: ca 6 đạt khi `OUT_DIR` dài 300 đơn vị và khi ngắn
- [x] Việc 3: `capture_cases.rs` và các tệp mới đều dưới 400 dòng; `cargo test` ở nhóm `package` cho cùng số ca
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Đổi nội dung ca thử ngoài việc di chuyển; sửa `storage/mod.rs` (809 dòng) hay các tệp thử dài khác ở làn A (phiếu riêng khi có lý do); các mục Nên sửa của P-A15, P-A16, P-A17, P-A22, P-A23 (đã được xử lý trong PR của phiếu đó hoặc chưa kiểm lại); đổi hành vi dọn tệp tạm. Nếu dời điểm ngắt ở việc 1 làm đổi hành vi dọn tệp tạm hay làm ca nào khác đỏ, dừng và báo TL, không tự sửa tiếp.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 4/4 mục phiếu + 1/1 mục Rust. Đọc thêm các mục nghiệp vụ của P-A27, Bàn giao P-A14/P-A21/P-A24 và quyết định hoặc góp ý trên #234, #112, #115, #155, #205 để đối chiếu ba việc. Tra dòng liên quan trong `SO_HUU.toml` và danh mục, danh sách `duyet-pr.md` để tự kiểm L2, khung Bàn giao và mẫu PR để nộp. Đọc thân `assets.rs::publish_asset` vì phiếu sửa đúng điểm rẽ và đọc các ca thử trong phạm vi để tái hiện hoặc di chuyển.
- **Đã xong** `vault.after_tmp_write` ngắt trước khi dùng lại tệp đích còn sau rollback. Tệp tạm còn đủ byte khi ngắt, lần mở lại dọn tệp tạm và giữ đích lẫn số hàng `asset_objects`. Ca đường dài thử `OUT_DIR` rồi đến thư mục tạm hệ điều hành. Ba ca chụp được chuyển nguyên nội dung, ba tệp lần lượt dài 373, 108 và 53 dòng. [Commit sửa `52e4d1f`](https://github.com/nguyenvanhoang0/Lilikan/commit/52e4d1f058d5d321084c06a5339f8069c0f37e19)
- **Kiểm** Mã cũ báo điểm ngắt chạm 0 lần và ca 6 lỗi dựng dữ kiện với `OUT_DIR` dài 300 đơn vị UTF-16. Bản sửa đạt 15/15 ca ảnh, giữ lỗi 206 trước I/O trên đường 270 đơn vị và mở được đường đó khi bỏ lịch. Nhóm `package` đạt 31/31 trước và sau. Kiểm nhanh, Rust fmt/Clippy/test toàn workspace (757 đạt, 3 bỏ qua sẵn), SQLite, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đạt. `setup_env.sh` gặp lỗi thiếu `sudo`, bộ kiểm chạy với môi trường có sẵn. [CI trên PR #236](https://github.com/nguyenvanhoang0/Lilikan/pull/236/checks)
- **Tự kiểm §4** Đã rà quyết định của chủ dự án trong phiếu và PR. Hai ca đỏ đi qua nhánh dùng lại và bước dựng đường dài trên mã cũ. Bản sửa đặt điểm ngắt tại điểm rẽ chung và chọn nền ở bước dựng dữ kiện. Cả ba việc đã chốt đều có kết quả đối chứng.
- **Còn mở** Duyệt vòng 1.
- **Tiêu hao** 1 phiên. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất chưa có số đo.

**Câu hỏi cho chủ dự án**

Không có.
