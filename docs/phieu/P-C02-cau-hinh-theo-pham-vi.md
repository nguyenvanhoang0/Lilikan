# P-C02 · Giá trị hiệu lực theo Thư viện → Truyện → Quyển và bật tắt mô-đun

- **Làn** C · **Bước** S3 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md) · **Mở khóa** —

## Mục tiêu

Ca dùng N6 cho `cfg_scope_get`, `cfg_module_set`, `cfg_kit_apply`, `cfg_local_get`, `cfg_local_set`.

## Đọc

- [09 · N6](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#nen-khung)
- [17 · Thiết lập theo phạm vi](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#thiet-lap-theo-pham-vi)
- `docs/phat-trien/sqlite/workspace/nen/0007_n6_cau_hinh.sql` và `0008_n6_cau_hinh_cuc_bo_theo_pham_vi.sql`
- `docs/phat-trien/sqlite/danh_muc_ma.toml` [feature], [setting.*], [kit_*], [rule]

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/`

## Hợp đồng

Bật tắt chỉ ghi một lựa chọn ở `module_preferences` hoặc `feature_overrides` và một sự kiện `scope.level_changed` (LT-02). Giá trị `inherit` xóa dòng lựa chọn tại đích. Khi thay đổi mặc định Thư viện, N6 tăng thêm bộ đếm nội bộ `cfg.defaults_version` cùng giao dịch theo 17 §4.1.

## Dữ liệu

Thiếu dòng là kế thừa; Truyện giữ bộ mặc định đã nhận.

## Miền hỗ trợ
- Trong miền: giá trị và kiểu theo `danh_muc_ma.toml`; chuỗi kế thừa Thư viện → Truyện → Quyển; bật tắt mô-đun không đổi dữ liệu (LT-01–12).
- Ngoài miền: khóa không có trong danh mục hoặc giá trị sai kiểu trả `input.invalid`, không ghi.
- MHT-06: bên nối gửi lại cùng `op_id` trước mutation tiếp theo lên cùng đích. P-B05 giữ thứ tự theo đích.
- Đã chốt 05/12 (17 §6.6): bên nối tín hiệu đọc giá trị hiệu lực qua P-C02 rồi truyền cho bộ ghi phiên, chẩn đoán; hai bộ ghi không đọc cấu hình.

## Tiến độ

- [x] `cfg_scope_get` và kế thừa Thư viện → Truyện → Quyển
- [x] `cfg_module_set` và sự kiện `scope.level_changed`
- [x] `cfg_kit_apply` và hoàn tác
- [x] `cfg_local_get`, `cfg_local_set`, kiểm kiểu giá trị

## Nghiệm thu

- [x] LT-01/LT-02 · 500 lệnh bật tắt ngẫu nhiên giữ nguyên schema và dữ liệu mô-đun
- [x] Quyển ghi đè một khóa, khóa khác vẫn theo Truyện
- [x] Áp bộ công cụ rồi hoàn tác trả đúng trạng thái trước
- [x] Giá trị thiết lập sai kiểu bị từ chối `input.invalid`
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm giao diện Cài đặt.

## Bàn giao

### Sửa sau duyệt vòng 1

- Rebase lên `23a562d`, đã có PR #52 và migration N6 `0008`. Commit triển khai ban đầu sau rebase là `17067b9`, commit sửa là `9949f43`. Phiếu ở `cho_duyet`.
- **C02-2** · Tính năng ghim được giữ khi bỏ gói. Mức mô-đun ghim và phụ thuộc đang tắt vẫn giới hạn tính khả dụng. `inherit` xóa riêng dòng lựa chọn và ghi sự kiện.
- **C02-3** · Kit ở Quyển chỉ đặt khóa đã chọn, khóa khác tiếp tục kế thừa Truyện. Hoàn tác bỏ đúng lớp của Quyển. Đầu lịch sử dùng liên kết `prev_apply_id`.
- **C02-4** · Sáu bất biến theo 17 §6.6 có ca kiểm tương ứng. Một dòng mỗi khóa và đích, đúng giá trị và nguồn theo Quyển → Truyện → Thư viện → danh mục, khóa ngoài `journal.enabled` bị từ chối khi có đích, dòng đã xóa vĩnh viễn bị bỏ qua, ghi Truyện giữ thiết lập riêng của Quyển, bảng cục bộ có phân loại đóng gói `may`. `null` xóa lựa chọn ở cấp được chỉ định.
- **Đỏ trước sửa** · `cargo test -q -p lilikan-core review_c02` tại `29cec12` với ba ca tái hiện. C02-2 nhận `off` thay vì `basic`, C02-3 nhận `off` ở khóa kế thừa và C02-4 thiếu `journal.enabled` theo đích. Cả ba xanh sau sửa.
- **C02-1 / Q2** · Gửi lại sau một mutation mới cùng đích nằm ngoài MHT-06, kể cả ca đổi mức sau cắt sự kiện nêu trong review. Trong miền, ghi lại cùng giá trị cục bộ giữ một dòng và nguyên dấu thời gian. P-B05 giữ thứ tự mutation theo đích.
- **Kiểm cục bộ** · `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` đạt. Có 143 ca Rust đạt, gồm 19 ca cấu hình N6. Một ca P-C03 đã đánh dấu bỏ qua từ trước. `kiem_tra.py` đạt 1.864 mục, `kiem_hop_dong.py` đạt 211 mục và mọi `tools/check_*.py` đạt. `pnpm run check`, `pnpm run lint`, `pnpm run format:check` đạt trong `app/`.
- **Đầu mối kế** · P-A03 nối `receive_story_defaults` trong giao dịch tạo Truyện. Khi Thư viện chưa chọn mặc định, chỉ mức lõi và bộ đếm là 0 theo Q4. P-B05 đọc cờ hiệu lực từ N6 rồi chuyển cho P-C03. Điều khiển riêng của chẩn đoán thuộc luồng P-C05/P-B05 theo 17 §6.4/6.6. P-B05 cũng tiếp nhận ca tích hợp KT-01 Tối giản và việc nối lỗi theo trường `invalid` vào bản dịch.
- **Dọn dẹp theo review** · Để ở TL các mục mức đã chọn và nguồn của từng thành phần kit, kiểm schema của bản ghi kit, đo đúng một dòng cho từng lệnh trong chuỗi 500 lượt, dùng chung cận MHT-01 và thư mục tạm, tách thêm phần đọc/xếp lớp trong `scope.rs`.

### Sửa sau duyệt vòng 2

- Rebase lên `e65deab` có PR #54. Commit bản sửa cho vòng 3 là `912ef85`. Quyết định 06/12 ở 17 §4.1 thay phần hỏi Q3/Q4 của Bàn giao vòng 1.
- **C02-2/3/5 · Sáu bất biến.** Tính từng khóa theo ghim → kit → cấp trên → danh mục. Mức mô-đun lấy mức cao nhất từ ghim mức và các tính năng đã chọn. Mô-đun gốc có thể được nâng Cơ bản để phục vụ phụ thuộc. Ba đường nâng gián tiếp chỉ đổi mức, còn ghim mức trực tiếp chọn những tính năng phù hợp chưa có lựa chọn riêng ở đích. Ghim tắt chặn mô-đun và các mô-đun cần nó, giữ nguyên lựa chọn đã lưu. Quyển nhận giá trị hiệu lực từng khóa của Truyện trước khi áp nguồn của Quyển. Dòng mặc định cũ chưa ghim của đích được dùng khi chưa có kit ở đích.
- **Đỏ trước sửa** · `cargo test -q -p lilikan-core review_c02` trên `78d5f56` với ca tái hiện. Ca kit Quyển nhận `tl.series=true`, ca ghim Wiki nhận `wiki.cite=true` sau khi bỏ `life`, ca enum `ui.theme` chấp nhận `null`. Cả ba xanh ở `912ef85`. Bộ thử thêm nguồn theo đích, ghim mức, nâng phụ thuộc, ghim tắt và mở lại ở Quyển.
- **C02-4 và enum máy.** Giữ sáu bất biến 17 §6.6. Chỉ `journal.enabled` nhận `null` để kế thừa. Giá trị enum sai kiểu trả `input.invalid` và giữ dữ liệu trước đó.
- **Q3 · Kit v0.** Đọc lại từ `base/packs/man/pol` và danh mục hiện hành theo #54. Đổi danh mục sang bản 2 thuộc phiếu TL khi có bản mới.
- **Q4 · Mặc định Thư viện.** Đếm từ 0 bằng `scope_settings.cfg.defaults_version`. Thay đổi ghim, áp kit hoặc hoàn tác làm đổi mặc định cập nhật bộ đếm trong cùng giao dịch. Xem trước, gửi lại và đặt lại cùng lựa chọn giữ nguyên số đếm. `receive_story_defaults(tx, story, now)` lấy số hiện hành trong giao dịch của bên gọi, giữ nguyên bản đã nhận khi thử lại và bỏ khóa nội bộ khỏi kết quả cấu hình.
- **Kiểm cục bộ** · `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` đều đạt. Có 233 ca Rust đạt, gồm 29 ca cấu hình N6. `kiem_tra.py` đạt 1.865 mục, `kiem_hop_dong.py` đạt 211 mục, mọi `tools/check_*.py` và ba lệnh `pnpm run check`, `lint`, `format:check` đều đạt.

### Sửa sau duyệt vòng 3

**Bất biến bộ giải cấu hình (17 §4.1, PR #54 và #55)**

1. Từng khóa tính năng lấy ghim tại đích, kit tại đích, cấp trên rồi mặc định lõi (`review_c02_feature_sources_resolve_in_order_at_each_scope`).
2. Mức hiệu lực lấy mức cao nhất từ lựa chọn mô-đun và tính năng đang bật, cộng mức Cơ bản cho mô-đun gốc khi cần (`review_c02_required_module_raises_level_without_selecting_its_features`).
3. Nâng mức gián tiếp không bật khóa bên cạnh (`review_c02_5_pinned_feature_does_not_enable_its_sibling_after_pack_removal`).
4. Ghim mức chọn các tính năng phù hợp chưa có ghim riêng tại đích (`review_c02_module_pin_selects_tiers_without_overriding_an_individual_choice`).
5. Ghim Tắt chặn tính năng và mô-đun phụ thuộc nhưng giữ dòng ghim tính năng (`review_c02_6_module_choice_matrix`).
6. Kit Quyển chỉ đổi các khóa nó chọn và để nguyên nguồn cấp trên của khóa còn lại (`review_c02_5_volume_pack_does_not_enable_unselected_features`).
7. Dòng `pinned = 0` là giá trị gợi ý. Mức mô-đun chỉ là sàn. `inherit` xóa dòng tại đích và tính lại từ các nguồn còn hiệu lực (`review_c02_6_module_choice_matrix`).

- Rebase lên `16e5db0` có PR #55. Commit sửa vòng 4 là `91e3143`. `resolve_scope` dùng chung cho đọc theo đích, xem trước kit và chụp mặc định. Lớp gợi ý lấy khóa từ kit đang áp hoặc các dòng mặc định cũ khi đích chưa có kit.
- **Đỏ trước sửa** · `cargo test -q -p lilikan-core review_c02` tại `65b0550` với hai ca mới, 18 đạt và 2 đỏ. C02-6 trả Timeline và Lịch ở mức Tắt dù đã ghim `tl.cal`; ca đảo thứ tự gói cho bộ đếm `1 → 2 → 3`. `cargo test -q` toàn workspace cũng đỏ đúng hai ca này. Formatter, Clippy và các bộ kiểm Python đạt trước khi sửa.

| Ca | Đích | Không ghim tính năng | Khi ghim hoặc đổi lựa chọn |
|---|---|---|---|
| `pinned = 0`, mức Tắt | Truyện, Quyển | Timeline và Lịch tắt | Ghim `tl.cal` nâng hai mô-đun lên Cơ bản và giữ `tl.lin` tắt. Ghim thêm `tl.lin` bật riêng khóa đó. |
| `pinned = 0`, mức Cơ bản | Truyện, Quyển | Timeline Cơ bản, `tl.lin` tắt | Giữ mức sàn và chỉ bật các khóa đã ghim. |
| Ghim Tắt | Truyện, Quyển | Timeline và Lịch tắt | Hai mô-đun vẫn tắt khi ghim `tl.cal` và `tl.lin`; Lịch báo thiếu Timeline. |
| Ghim Tắt rồi chọn `inherit` | Truyện, Quyển | Khi còn ghim Tắt, Timeline và Lịch tắt | Bỏ ghim Tắt xóa đúng dòng mô-đun, giữ hai ghim tính năng và cho chúng hiệu lực lại. |
| C02-5 · kit `free + pov` | Quyển | `tl.series` và `tl.cal` theo Truyện | `tl.multi` bật, Timeline Nâng cao. Hai khóa ngoài gói vẫn theo Truyện. |
| C02-5 · ghim `wiki.prof`, bỏ `life` | Truyện | Kit chọn các khóa theo danh mục | Wiki Cơ bản, `wiki.prof` bật còn `wiki.cite` tắt. |

- **Lý do cập nhật ca kế thừa cũ** · Bất biến 7 làm rõ mức Cơ bản chưa ghim của Quyển chỉ là sàn. Ca kiểm bản đã nhận giờ xác nhận Timeline Cơ bản và `tl.lin` tắt cho dữ liệu mẫu đó.
- **Nên sửa · Bộ đếm** · So mã gói theo tập hợp ở cả áp và hoàn tác. Ca đảo `pov, life` thành `life, pov` và hoàn tác giữ bộ đếm `1 → 1 → 1`.
- **Kiểm sau sửa** · 31 ca cấu hình N6 đạt. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` đạt (235 ca Rust). `kiem_tra.py` đạt 1.865 mục, `kiem_hop_dong.py` đạt 211 mục và mọi `tools/check_*.py` đạt. `pnpm run check`, `pnpm run lint`, `pnpm run format:check` trong `app/` đều đạt.
- **Phiếu kế** · [P-A12](P-A12-chuong-co-doc-trong.md) gọi `receive_story_defaults(tx, story, now)` trong giao dịch `lib_story_create`, rồi P-B05 dùng cấu hình khi nối luồng viết. P-A12 đã có P-C02 trong danh sách phụ thuộc theo #55.

### Câu hỏi cho chủ dự án

Không có câu hỏi mới. Điểm nối N2 đã chốt cho P-A12, thay đầu mối P-A03 ghi ở vòng trước. [Quyết định sau duyệt vòng 3](https://github.com/nguyenvanhoang0/Lilikan/pull/48#issuecomment-7455275844)
