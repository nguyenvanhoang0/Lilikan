# P-C02 · Giá trị hiệu lực theo Thư viện → Truyện → Quyển và bật tắt mô-đun

- **Làn** C · **Bước** S3 · **Cỡ** M · **Trạng thái** cho · **Nhận** —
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
- **Cần chốt trước `san_sang`:** bên khác (bộ ghi phiên P-C03, chẩn đoán P-C05) nhận giá trị hiệu lực thế nào; đề xuất: bên nối tín hiệu đọc giá trị hiệu lực qua P-C02 rồi truyền vào ([Xử lý duyệt đợt 2](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md) C03-Q2).

## Tiến độ

- [ ] `cfg_scope_get` và kế thừa Thư viện → Truyện → Quyển
- [ ] `cfg_module_set` và sự kiện `scope.level_changed`
- [ ] `cfg_kit_apply` và hoàn tác
- [ ] `cfg_local_get`, `cfg_local_set`, kiểm kiểu giá trị

## Nghiệm thu

- [ ] KT-01: 500 lệnh bật tắt ngẫu nhiên không đổi dữ liệu mô-đun
- [ ] Quyển ghi đè một khóa, khóa khác vẫn theo Truyện
- [ ] Áp bộ công cụ rồi hoàn tác trả đúng trạng thái trước
- [ ] Giá trị thiết lập sai kiểu bị từ chối `input.invalid`
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm giao diện Cài đặt.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
