# P-A50 · Kho ảnh: nhập, liệt kê và đọc ảnh (lõi)

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** [P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md); Thư viện › Ảnh, chân dung Wiki và ảnh trong bản văn (phiếu sau dùng lại); `lenh_nen_v0.toml` (ba lệnh `lib_image_*`).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25: đổi ảnh bìa lấy từ thư viện ảnh hoặc từ máy. Kho đã có bảng `asset_items`, `asset_versions` và hàm byte của P-A06, nhưng chưa có ca dùng nào tạo mục Ảnh ngoài đường nhập gói.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-A06](P-A06-viec-nen-va-anh.md), [P-A24](P-A24-sieu-du-lieu-phien-ban-anh.md) đã gộp); **Mở khóa** [P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md)

## Mục lục đọc

**4 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A50`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/assets.rs` | dòng 1–271 | 1–271 | 943 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 55–114 | 55–114 | 334 |
| 3 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | 8. Ảnh và tài nguyên bản đồ (D-12) | 146–157 | 251 |
| 4 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | 4 · Kho ảnh và dùng ảnh làm bìa | 140–147 | 54 |

## Mục tiêu

Tác giả chọn `cau-ben-gio.jpg` (4000 × 3000, 3 MB, có GPS) trên máy. Kho có một mục Ảnh tên «cau-ben-gio», kích thước 4000 × 3000, tệp lưu không còn GPS và EXIF, xem vẫn đúng chiều. Chọn lại đúng tệp đó thì dùng lại mục cũ, không thêm ảnh thứ hai. Danh sách ảnh trả mục này; đọc byte ra đúng tệp đã lưu.

## Bất biến

1. **Một giao dịch.** Byte công bố, `asset_objects`, dòng `objects`, `asset_items`, `asset_versions` (`ver = 1`, `exif_stripped = 1`) ghi cùng một giao dịch. Lỗi ở bất kỳ bước nào: không có mục Ảnh; tệp byte thừa hợp lệ được phép còn lại cho lượt sau (hợp đồng P-A06).
2. **Không mang dữ liệu riêng tư.** Byte lưu không chứa EXIF, GPS, XMP. Ảnh có hướng xoay EXIF thì lưu ở chiều đã xoay đúng, không để ảnh nằm ngang sau khi bỏ EXIF.
3. **Nội dung quyết định loại, không phải đuôi tệp.** Nhận PNG, JPG, WebP, GIF theo byte đầu và đọc được kích thước. Tệp khác, tệp cụt, `ghi-chu.txt` đổi đuôi `.png`: `input.invalid` (`file`, `unsupported_image`).
4. **Chặn trước khi đọc hết.** Tệp quá `[thu_vien] anh_byte_toi_da` trả `input.too_large` trước khi chép; cạnh quá `[thu_vien] anh_canh_toi_da` trả `input.too_large` trước khi giải mã điểm ảnh.
5. **Trùng thì dùng lại.** Cùng `sha256` của byte lưu, cùng phạm vi sở hữu, mục còn hoạt động: trả ID mục cũ với `reused: true`.
6. **Tệp gốc không đổi.** Ảnh trên máy tác giả chỉ được đọc.

## Bảng ca

| # | Đầu vào | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | một mục Ảnh, byte không còn GPS |
| 2 | Nhập lại cùng tệp | `reused: true`, một mục |
| 3 | JPG chụp dọc, hướng EXIF 6 | kích thước và điểm ảnh theo chiều dọc |
| 4 | PNG trong suốt, WebP, GIF động | nhận; độ trong suốt và số khung hình giữ nguyên |
| 5 | Tệp chữ đổi đuôi `.png`; PNG bị cắt nửa | `input.invalid`, không có mục, không còn tệp tạm |
| 6 | Tệp hơn trần byte; PNG khai 100.000 × 100.000 | `input.too_large`, bộ nhớ không tăng theo kích thước khai |
| 7 | Lỗi sau khi công bố byte, trước commit | không có mục; nhập lại thành công |
| 8 | Gửi lại cùng `op_id` sau khi commit | cùng `asset_id`, một mục |
| 9 | Sao lưu rồi phục hồi Truyện có bìa là ảnh cấp Thư viện | ảnh và bìa còn đủ, cùng ID |
| 10 | Đọc ảnh mất tệp byte | `io.unreadable`, không sập |
| 11 | 31 ảnh khớp, vắng `limit`, rồi `offset: 24` | 24 rồi 7, cả hai lượt có `total: 31`, không trùng, không sót |
| 12 | Gió (NFC và NFD), Giò, Gio | lọc gió ở NFC và NFD đều ra đúng hai Gió, lọc gio chỉ ra Gio |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (tệp mới cho mục Ảnh, bộ thử). `n1_vault/assets.rs` chỉ sửa khi kế hoạch chứng minh cần. Kiểu TS sinh lại.

## Hợp đồng

- **`lib_image_import`** (mutation): lõi nhận `{ op_id, scope_id, path, display_name? }`; `op_id` là ID mục mới; Res `{ image, reused }`. `display_name` vắng thì lấy tên tệp bỏ đuôi. Ảnh bìa nhập ở phạm vi Thư viện để Truyện khác dùng lại được (TL 22/12).
- **`lib_image_list`** (query): `{ story_id?, offset?, limit?, name_filter? }`; trả ảnh thư mục `images` còn hoạt động của Thư viện và của Truyện nếu có, mới nhất trước. Vắng `limit` lấy 24 ảnh, có thì theo số truyền vào. `total` tính sau lọc, trước cắt trang. Tìm đoạn con không phân biệt hoa thường, có phân biệt dấu, coi NFC và NFD tương đương, trả tên gốc. `image` gồm `asset_id`, `display_name`, `width`, `height`, `mime`, `byte_size`, `created_utc_ms`.
- **`lib_image_read`** (query): `{ asset_id }`; lõi trả MIME và luồng byte của phiên bản hiện hành.
- **Thư viện giải mã ảnh:** kho chưa có. Kế hoạch so ít nhất hai cách (chỉ sửa phần đầu tệp và bỏ đoạn siêu dữ liệu; giải mã rồi mã hóa lại), nêu crate, giấy phép, kích thước thêm, cách xử lý bất biến 2 cho từng định dạng. **Thêm phụ thuộc workspace thì chờ chủ dự án đồng ý trên PR rồi mới viết mã.**
- Ảnh bìa đi trong gói sao lưu theo đường đã có của P-A15; ca 9 kiểm, nếu ảnh cấp Thư viện không đi theo gói Truyện thì dừng và báo TL.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-07, MHT-10; ảnh tĩnh và GIF động trong hai trần ở Bất biến 4.
- Ngoài miền: SVG (cần vẽ lại thành ảnh thường, phiếu sau), HEIC, AVIF, ảnh RAW.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca (đối chứng và giới hạn ở Bàn giao)
- [x] Nhập, liệt kê, đọc
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (ca 9 có thể là ca hồi quy). (PR #555, duyệt vòng 2 Đạt, gộp `0d3fbb4` 23/12; ca 11, 12 thêm theo Quyết định TL 23/12 cũng đạt)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  - Để trống theo quy tắc tạm ở `duyet-pr.md` §1: job Lõi Rust Windows chỉ đỏ `b33_native_close_latency` sau một lần chạy lại ([nhật ký](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/51287959964/job/158431780328)), năm job còn lại xanh, PR không đổi `src-tauri/`. Chủ dự án cho đưa về `main` 23/12 19:56.

## Không làm

Ảnh thu nhỏ lưu sẵn, thay tệp tạo phiên bản mới, xóa và Lưu trữ ảnh, Tài nguyên bản đồ, `asset_uses`, trang Thư viện › Ảnh, lệnh Tauri và giao diện ([P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md)).

## Bàn giao

- **Đã đọc** 6/6 mục bước sửa góp ý + 4/4 mục phiếu. Tra thêm storage/mod.rs và writer.rs để kiểm vòng đời kết nối ghi. 12/12 mục bắt đầu, 5/5 tiếp tục, 4/4 phiếu (cập nhật A21), 1/1 Rust. Tra thêm mẫu PR, SO_HUU, danh mục, tham số và hợp đồng để kiểm phạm vi, trần, lỗi, lệnh. Tra bộ thử N1 package, rebuild/restore và đoạn chọn bìa snapshot.rs để dựng gói thật. Tra mã codec để kiểm hướng và XMP.
- **Đã xong** Nhập, liệt kê, đọc ảnh N2 và kiểu TS. MHT-06 giữ ID và reused trong bảng TEMP riêng kết nối ghi, cùng giao dịch với kết quả, tra trước khi mở nguồn. Không lưu qua đóng kho. Kiểm mốc kết thúc JPEG chính, biên RIFF và khối WebP. Trang mặc định 24, total trước cắt. Tìm đoạn con không phân biệt hoa thường, phân biệt dấu, NFC và NFD tương đương, giữ tên gốc. Dùng chung helper thử.
- **Phụ thuộc** Chọn image 0.25.10 theo TL vì mới hơn 0.25.9 và cùng yêu cầu Rust 1.88. Kiểm bằng rustc 1.100.1 của repo. Linux x86_64, cargo build --release -p lilikan, cùng app/dist trước gộp P-A51, trước 33.036.008 byte, sau 33.135.648 (+99.640). Chưa đo Windows, chưa nối Tauri.
- **Giấy phép** image và các gói gián tiếp gif 0.14.2, image-webp 0.2.5, quick-error 2.0.1, weezl 0.1.12 dùng MIT hoặc Apache-2.0. zune-core 0.5.5 và zune-jpeg 0.5.17 còn có Zlib. moxcms 0.8.2 và pxfm 0.2.2 dùng BSD-3-Clause hoặc Apache-2.0. byteorder-lite 0.1.0 dùng Unlicense hoặc MIT. color_quant 1.1.0 dùng MIT.
- **Kiểm** `cargo test -p lilikan-core --lib n2_library::images::tests::review_` đỏ cả 5 ca A, B, C, 11, 12 trước sửa (39df46ff). Sau sửa 18/18 nhóm n2_library::images xanh, kể cả rollback khi dùng lại. fmt, Clippy, SQLite, hợp đồng, tools/check_*.py và pnpm check, lint, format:check đạt. Kết quả toàn workspace ghi trong phản hồi vòng 1.
- **Còn mở** Duyệt PR. CI theo PR. Ô CI để trống chờ lượt Windows sau sửa theo duyet-pr.md §1 (b33, b34, b37).
- **Tiêu hao** 5 phiên, không có số đo hạn mức 5 giờ hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn.
