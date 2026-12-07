# P-B05 · Luồng viết thật: Thư viện → viết → lưu → đóng → Viết tiếp

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** [P-A03](P-A03-cau-truc-thu-vien.md), [P-A04](P-A04-vong-ghi-ban-van.md), [P-A07](P-A07-hang-ghi-va-kiem-migration.md), [P-A09](P-A09-mo-kho-va-viet-tiep.md), [P-C05](P-C05-bo-ghi-chan-doan.md), [P-C01](P-C01-sinh-ts-lenh-va-ma.md), [P-B03](P-B03-vo-app-thu-vien.md), [P-B04](P-B04-editor-toi-thieu.md), [P-A10](P-A10-tach-kho-theo-may.md), [P-A12](P-A12-chuong-co-doc-trong.md), [P-C06](P-C06-sqlite-va-kiem-trong-ci.md) · **Mở khóa** —

## Mục tiêu

Nối adapter thật cho Thư viện và Studio; tự lưu theo nhịp `tham_so [luu]`; điểm Viết tiếp.

## Đọc

- [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §4 dòng bước 4
- [05](../hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md) §2.2 dòng SD-02, §2.5 dòng HP-01; [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.5 hai dòng tương ứng
- `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` mục `[luu]`
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2

## Phạm vi sửa

`app/src/lib/bridge/`, `app/src/lib/workspace/`, `app/src/lib/features/library/`, `src-tauri/`

## Hợp đồng

Dùng lệnh `vault_*`, `lib_*`, `ed_*`, `cfg_diag_mark` đã có; không thêm lệnh. Hộp chọn thư mục kho ở adapter Tauri.

## Dữ liệu

Kho thật trong thư mục tác giả chọn.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06. Theo MHT-06, adapter gửi lại cùng `op_id` chỉ khi lượt đầu chưa trả kết quả, và gửi lại trước mọi mutation khác lên cùng đích (giữ hàng đợi theo đích). Cờ ghi nhật ký truyền cho bộ ghi là giá trị hiệu lực theo từng đích do N6 trả (17 §6.6, quyết định 06/12).
- Ngoài miền: như các phiếu lõi phụ thuộc.

## Tiến độ

- [ ] Adapter thật cho Thư viện (`lib_*`)
- [ ] Mở kho, Studio mở Doc, tự lưu theo `[luu]`
- [ ] Viết tiếp (`ed_resume_get`, `ed_resume_set`)
- [ ] Báo mốc đo qua `cfg_diag_mark`

## Nghiệm thu

- [ ] Bộ thử tích hợp (adapter thật, kho tạm): tạo Truyện, Chương, lưu, mở lại Viết tiếp đúng Doc và vị trí
- [ ] **Người kiểm:** trên Windows tạo Truyện, Chương, gõ, đóng app, mở lại vào đúng chỗ
- [ ] **Người kiểm:** tắt tiến trình bằng Task Manager giữa lúc gõ, mở lại chỉ mất phần chưa qua nhịp lưu
- [ ] SD-02, HP-01 có dòng đúng trong `diagnostics.sqlite3` sau một vòng mở, viết, đóng, mở lại
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không sao lưu, tìm kiếm.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
