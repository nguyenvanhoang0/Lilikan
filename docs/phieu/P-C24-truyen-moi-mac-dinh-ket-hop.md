# P-C24 · Truyện mới mặc định theo cách viết Kết hợp

- **Tạo lúc** 2026-12-25 10:39 (UTC+07:00)
- **Ảnh hưởng đến** `n6_framework/configuration`; mọi Truyện tạo sau phiếu này; [P-E01](P-E01-danh-sach-timeline-that.md), các phiếu nối Timeline và Wiki.
- **Bản sửa của** Không có. Chủ dự án chốt 17/12 (A1.2 #88): mức mặc định khi tạo Truyện là **Kết hợp**. Lõi chưa làm: kho mới tắt mọi mô-đun, và app chưa có chỗ bật (mô phỏng #830 chạy thử). Chủ dự án đồng ý 25/12 10:18. Sửa 25/12 (TL) theo mô phỏng #856, chủ dự án đồng ý 15:37: chỗ đặt mặc định để Truyện cũ không đổi, mức kiểm tra theo bộ, số kỳ vọng mới.

- **Làn** C · **Bước** Đợt 3 (bước 2) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N6) · **Mô phỏng** #856 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-C02](P-C02-cau-hinh-theo-pham-vi.md) đã gộp); **Mở khóa** ô Người kiểm của [P-E01](P-E01-danh-sach-timeline-that.md)

## Mục lục đọc

**10 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C24`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 290–400 | 290–400 | 365 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/configuration/received.rs` | dòng 63–149 | 63–149 | 338 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/configuration/catalog.rs` | dòng 1–45 | 1–45 | 122 |
| 4 | `crates/lilikan-core/src/foundation/n6_framework/configuration/kit.rs` | dòng 138–175 | 138–175 | 127 |
| 5 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 212–222 | 212–222 | 121 |
| 6 | `docs/phieu/P-C02-cau-hinh-theo-pham-vi.md` | dòng 24–40 | 24–40 | 152 |
| 7 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 194–246 | 194–246 | 181 |
| 8 | `crates/lilikan-core/src/foundation/n6_framework/configuration/kit.rs` | dòng 207–245 | 207–245 | 96 |
| 9 | `crates/lilikan-core/src/foundation/n6_framework/configuration/module.rs` | dòng 250–412 | 250–412 | 435 |
| 10 | `docs/phat-trien/sqlite/kiem_tra.py` | dòng 266–277 | 266–277 | 112 |


## Mục tiêu

Tác giả tạo kho mới, tạo Truyện «Mùa gió chướng»: Ý tưởng, Wiki, Quan hệ và Timeline đã bật sẵn ở mức Cơ bản, tạo cảnh được ngay. Sau này tác giả chọn «Viết tự do» làm mặc định cho Truyện mới thì Truyện tạo sau đó chỉ có Ý tưởng; «Mùa gió chướng» không đổi.

## Bất biến

1. **Thư viện chưa áp bộ công cụ nào thì đọc như đang áp Kết hợp.** Đây là giá trị mặc định lúc đọc, **không ghi** dòng nào vào kho.
2. **Lựa chọn của tác giả thắng.** Bộ đã áp ở Thư viện thay hẳn mặc định này. Mô-đun, tính năng tác giả đặt riêng ở Thư viện vẫn đè lên nó như đè lên một bộ.
3. **Hoàn tác bộ đầu tiên của Thư viện** thì trở về Kết hợp.
4. **Truyện đã có không đổi,** kể cả Truyện từ thời chưa có bản chụp mặc định: Truyện đó đọc Thư viện như trước phiếu này.
5. **Kho chỉ đọc, kho phục hồi, gói nhập:** đọc như trên; Truyện trong gói giữ cấu hình của gói.
6. **Mã «mix» lấy từ danh mục,** không viết trong mã Rust.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Kho mới, đọc `cfg_scope_get` ở Thư viện và ở Truyện mới | bốn mô-đun ở mức Cơ bản; `kit_applies` không có dòng |
| 3 | Tắt Wiki ở Thư viện, chưa áp bộ nào, tạo Truyện | Wiki và Quan hệ tắt, Ý tưởng và Timeline bật |
| 4 | Áp «Viết tự do» ở Thư viện, tạo Truyện, hoàn tác, tạo Truyện nữa | Truyện đầu chỉ Ý tưởng; Truyện sau Kết hợp |
| 5 | Áp «Tự chọn từ đầu» ở Thư viện; xem trước bộ đó khi chưa áp gì | mọi mô-đun tắt, mức kiểm tra theo bộ đó; bản xem trước không trộn Kết hợp |
| 6 | Truyện tạo trước phiếu này, có và không có bản chụp mặc định | không đổi |
| 7 | Timeline độc lập ở Thư viện của kho mới | tạo được |
| 8 | Kho chỉ đọc chưa có bộ nào | đọc được, không ghi |
| 9 | Ghim tắt Wiki ở Thư viện rồi chọn «theo cấp trên» | về Kết hợp, Wiki bật lại |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/configuration/` và bộ thử; `docs/phat-trien/sqlite/danh_muc_ma.toml`: **chỉ** thêm mục `[kit_new_story]` với `base = "mix"` (phiếu cho phép), và chỗ kiểm mục đó ở `kiem_tra.py`. Bộ thử của mô-đun khác: chỉ sửa ca đang **dựa vào việc mọi thứ tắt sẵn**, bằng cách tắt rõ ràng ở phần dựng, không đổi điều ca đó kiểm. TL thử tạm 25/12: 904 ca mô-đun không đỏ ca nào; đỏ sáu ca của `configuration/tests` (`library_without_defaults_enables_only_core_features`, `inherits_per_key_and_preserves_received_story_defaults`, bốn ca `kits::review_c02_*`) và `restores_two_stories_and_their_shared_draft`. Ca đầu kiểm đúng quy tắc cũ nên được đổi kỳ vọng; `restores_two_stories…` đếm dòng, kỳ vọng 42 thành 50. Bốn ca `review_c02_*` đỏ vì bản thử đặt mặc định trong `apply_scope`, làm Truyện cũ nhận nhầm Kết hợp: đặt đúng chỗ ở Hợp đồng thì chúng phải xanh nguyên, **không** được sửa. Chưa thử bộ Tauri và giao diện.

## Hợp đồng

- **Chỗ đặt mặc định:** ở nhánh đọc Thư viện khi hỏi trực tiếp Thư viện (`path.story` trống trong `selections_at`), không trong `apply_scope`. Có lớp mặc định này thì bỏ qua dòng `pinned = 0` ở Thư viện, như khi đang áp một bộ thật.
- `[kit_new_story]` có đúng một khóa `base`, `kiem_tra.py` kiểm nó thuộc `[kit_base]`. Bản chụp vào Truyện mới không ghi thêm mức mô-đun: bốn mô-đun suy ra từ tính năng như hiện nay.
- Không đổi Req, Res, mã lỗi, bảng. `ScopeSource` của giá trị lấy từ mặc định này là `Catalog`.
- Mức kiểm tra đi theo bộ (`kiem_tra` của Kết hợp là `record`), như khi áp bộ đó: có quy tắc từ `warn` xuống `record`, có quy tắc từ `off` lên `record`.
- `cfg.defaults_version` không tăng vì mặc định này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05.
- Ngoài miền: đổi cấu hình của Truyện đã có; bật mô-đun nào theo thể loại.

## Tiến độ

- [x] Kế hoạch: bất biến → ca đỏ, danh sách ca cũ phải sửa phần dựng
- [x] Ca đỏ theo Bảng ca
- [x] Mặc định từ danh mục
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Chín ca của Bảng ca đạt; ca 1–5, 7, 9 đỏ trước khi sửa, ca 6 là hồi quy.
- [x] Ca cũ phải sửa phần dựng được liệt kê ở PR, mỗi ca một dòng lý do.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #866, duyệt Đạt; CI xanh sau khi chạy lại một lần nhóm b17, gộp `793dd04` 25/12)
- [ ] **Người kiểm:** trên app Windows, tạo kho mới và một Truyện, tạo được một cảnh hay một Timeline khi màn đã nối.

## Không làm

Màn Bộ công cụ ([P-E04](P-E04-noi-bo-cong-cu.md)); đổi từng công cụ ([P-C25](P-C25-doi-cong-cu-xem-truoc-hoan-tac.md)).

## Bàn giao

- **Đã đọc:** 10/10. Đọc thêm phần còn lại của `configuration/` (sửa chính nó), `n2_library/story.rs` và `empty_items.rs` (đường tạo Truyện), ca `restores_two_stories…`.
- **Đã xong:** kho mới đọc Thư viện như đang áp Kết hợp, nguồn `Catalog`, không ghi dòng nào. Truyện mới chụp 8 thiết lập, 13 quy tắc, 4 tính năng. Mặc định đặt ở `Selections::apply_library`, chỉ chạy khi hỏi trực tiếp Thư viện; Truyện cũ chưa có bản chụp vẫn qua `apply_scope`. Mã bộ đọc từ `[kit_new_story]`.
- **Kiểm:** xem PR #866. Ca 1–5, 7, 8, 9 đỏ trên mã cũ; ca 6 là hồi quy, xanh trên mã cũ. Bốn ca `review_c02_*` xanh, không sửa.
- **Ca cũ đã sửa:** `library_without_defaults_enables_only_core_features` đổi kỳ vọng và tên thành `library_without_defaults_reads_catalog_kit`; `inherits_per_key_and_preserves_received_story_defaults` thêm bộ `none` ở phần dựng; `restores_two_stories_and_their_shared_draft` 42 thành 50; `c07_loads_wiki_while_disabled` (`tests/import_package/wiki.rs`, ngoài danh sách TL thử) ghim dòng tắt Wiki ở phần dựng.
- **Còn mở:** ô Người kiểm trên Windows.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho chủ dự án:**

1. Kho có sẵn một Truyện còn trống tạo trước phiếu này: «Tạo Truyện» mở lại Truyện trống đó (P-A29), nên nó giữ bản chụp cũ và mọi mô-đun vẫn tắt. Tương tự khi tác giả đổi bộ ở Thư viện lúc còn Truyện trống. Đã giữ nguyên theo Bất biến 4. Có cần chụp lại mặc định khi mở lại Truyện trống không?
