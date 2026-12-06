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

Bật tắt chỉ ghi một lựa chọn ở `module_preferences` hoặc `feature_overrides` và một sự kiện `scope.level_changed` (LT-02). Giá trị `inherit` xóa dòng lựa chọn tại đích.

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

### Câu hỏi cho chủ dự án

- **C02-Q3 · Phần hợp đồng lưu kết quả kit.** 17 §4.1 đã chốt lưu phiên bản danh mục và kết quả đã áp theo khóa. `kit_applies` v0 chứa một cột JSON theo `bo_cong_cu.schema.json`, giới hạn ở `base/packs/man/pol`. Danh mục hiện chưa định danh phiên bản kit. Cần chỉ định thay đổi hợp đồng lưu và nguồn phiên bản trong TL. Bản sửa vòng này đọc/hoàn tác kit theo cấu hình mã đã lưu và danh mục hiện hành.
- **C02-Q4 · Nguồn lưu bộ đếm.** 17 §4.1 đã chốt bộ đếm số lần đổi mặc định Thư viện. DDL hiện chỉ có `defaults_version` ở bản chụp của Truyện. P-A03 nhận trách nhiệm truyền bộ đếm vào N6 khi tạo Truyện. Cần chốt nơi giữ bộ đếm của Thư viện qua các lần đổi, gồm cả sau khi cắt sự kiện.

**Đã tra** 17 §4.1/6.6, MHT-06, quyết định PR #48/#52, DDL N6 `0007`/`0008`, danh mục mã, hợp đồng v0 và `bo_cong_cu.schema.json`.
