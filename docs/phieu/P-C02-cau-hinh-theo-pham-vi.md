# P-C02 · Giá trị hiệu lực theo Thư viện → Truyện → Quyển và bật tắt mô-đun

- **Làn** C · **Bước** S3 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md) · **Mở khóa** —

## Mục tiêu

Ca dùng N6 cho `cfg_scope_get`, `cfg_module_set`, `cfg_kit_apply`, `cfg_local_get`, `cfg_local_set`.

## Đọc

- [09 · N6](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#nen-khung)
- [17 · Thiết lập theo phạm vi](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#thiet-lap-theo-pham-vi)
- `docs/phat-trien/sqlite/workspace/nen/0007_n6_cau_hinh.sql`
- `docs/phat-trien/sqlite/danh_muc_ma.toml` [feature], [setting.*], [kit_*], [rule]

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/`

## Hợp đồng

Bật tắt chỉ ghi `module_preferences`/`feature_overrides` và một sự kiện `scope.level_changed` (LT-02).

## Dữ liệu

Thiếu dòng là kế thừa; Truyện giữ bộ mặc định đã nhận.

## Miền hỗ trợ
- Trong miền: giá trị và kiểu theo `danh_muc_ma.toml`; chuỗi kế thừa Thư viện → Truyện → Quyển; bật tắt mô-đun không đổi dữ liệu (LT-01–12).
- Ngoài miền: khóa không có trong danh mục hoặc giá trị sai kiểu trả `input.invalid`, không ghi.
- Đã chốt 05/12 (17 §6.6): bên nối tín hiệu đọc giá trị hiệu lực qua P-C02 rồi truyền cho bộ ghi phiên, chẩn đoán; hai bộ ghi không đọc cấu hình.

## Tiến độ

- [x] `cfg_scope_get` và kế thừa Thư viện → Truyện → Quyển
- [x] `cfg_module_set` và sự kiện `scope.level_changed`
- [x] `cfg_kit_apply` và hoàn tác
- [x] `cfg_local_get`, `cfg_local_set`, kiểm kiểu giá trị

## Nghiệm thu

- [x] KT-01: 500 lệnh bật tắt ngẫu nhiên không đổi dữ liệu mô-đun
- [x] Quyển ghi đè một khóa, khóa khác vẫn theo Truyện
- [x] Áp bộ công cụ rồi hoàn tác trả đúng trạng thái trước
- [x] Giá trị thiết lập sai kiểu bị từ chối `input.invalid`
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm giao diện Cài đặt.

## Bàn giao

- Commit triển khai `b630f23`.
- Rust toàn workspace đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q`. Có 125 ca đạt, gồm 7 ca mới của P-C02. Bộ ghi phiên có 1 ca chờ P-C03 đã được đánh dấu bỏ qua từ trước.
- `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1.860 mục. `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 211 mục. Cả `tools/check_boundaries.py` và `tools/check_generated_ts.py` đều đạt.
- Giao diện đạt `pnpm run check`, `pnpm run lint` và `pnpm run format:check`.
- Phiếu kế theo sơ đồ phụ thuộc —. P-A03 là nơi nối `receive_story_defaults` vào giao dịch tạo Truyện. Bên nối tín hiệu đọc `journal.enabled` qua N6 và truyền cho bộ ghi phiên.

### Câu hỏi cho chủ dự án

- **P-C02 · Ghi nhận trên máy.** 17 §6.6 giao bên nối tín hiệu đọc `journal.enabled` hiệu lực, còn danh mục chỉ khai khóa này ở `[setting.local]` và chưa khai khóa bật/tắt chẩn đoán. Hiện dùng `cfg_local_get` cho `journal.enabled`. Có cần ghi đè theo Truyện/Quyển hoặc bổ sung khóa chẩn đoán vào danh mục không?
- **P-C02 · Bộ mặc định đã nhận.** 17 §4.1 yêu cầu chụp mặc định khi tạo Truyện, DDL chỉ định cột `setting_key` và `defaults_version`. N6 lưu theo mã danh mục hiện có, gồm mức mô-đun, lựa chọn tính năng, thiết lập và mức/phiên bản policy. Truyện chưa có bộ đã nhận đọc mặc định Thư viện. Khi đã có bộ, khóa vắng dùng mặc định danh mục. P-A03 nên lấy phiên bản bộ mặc định từ đâu khi gọi `receive_story_defaults`?
- **P-C02 · Chọn lại kế thừa và cập nhật kit.** A10 có thao tác “Theo Truyện”, còn LT-02 yêu cầu lệnh bật/tắt ghi một dòng và một sự kiện. `cfg_module_set` ghim lựa chọn. Kit giữ các dòng ghim, tra cách viết/gói theo danh mục hiện hành và hoàn tác lượt áp đang có hiệu lực. API nào nên bỏ ghim để kế thừa lại, và có cần giữ kết quả của kit qua phiên bản danh mục mới không?
- **P-C02 · Gửi lại mutation.** Lệnh đổi mức nhận diện lượt qua `op_id` khi sự kiện còn giữ. Lệnh máy ghi lại cùng giá trị giữ nguyên thời điểm ghi. Cần lưu biên nhận ở đâu nếu phải nhận diện lượt cũ sau khi sự kiện bị cắt hoặc sau khi một lượt khác đã đổi cùng khóa máy?

**Đã tra** 09 · N6, 17 §4.1 và §6.6, A10, LT-01–12, ERD §2.2, DDL N6, danh mục mã và tham số, hợp đồng lệnh/lỗi và schema bộ công cụ.
