# P-B12 · Nối bộ ghi phiên và trạng thái khung qua adapter

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md) · **Mở khóa** —

## Mục tiêu

Bộ ghi phiên (nhật ký) nhận tín hiệu gõ và đổi Doc từ luồng viết thật, kể cả khi tắt Hành trình viết (M8); trạng thái khung (`local_panes`) được ghi để Viết tiếp cấp không gian có đường dự phòng đúng 09; SD-02 phân biệt được điểm lấy từ khung dự phòng. Tách từ P-B10 ngày 07/12 sau duyệt vòng 1 PR #81 (câu hỏi B10-Q1, B10-Q2 và phần dự phòng của B10-Q7), vì cần sửa `src-tauri/` và N3, ngoài làn giao diện của P-B10.

## Đọc

- P-B10 Bàn giao; P-C03 Nghiệm thu, Bàn giao; P-A09 Bàn giao (A09-Q2, A09-Q3)
- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.5 (SD-02), §6.6 (bộ ghi phiên)
- [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) "Mở tài liệu và Viết tiếp" (Viết tiếp ở cấp không gian, quyết định 06/12)
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2; DDL và sổ chủ sở hữu của `local_panes`

## Phạm vi sửa

`src-tauri/src/`, `crates/lilikan-core/src/foundation/n3_*/` (chỉ phần tín hiệu nguồn điểm của `ed_resume_get`), `app/src/lib/workspace/`, `app/src/app/`, `app/tests/`, kiểu TS sinh lại. Thêm hay đổi lệnh: qua `lenh_nen_v0.toml` trong cùng PR, ghi lý do.

## Tiến độ

- [ ] Nối bộ ghi phiên: tín hiệu gõ và đổi Doc; cờ ghi là giá trị hiệu lực theo từng đích do N6 trả; vòng đời theo mở, đóng kho; ca tắt M8 vẫn ghi (17 §6.6)
- [ ] Ghi trạng thái khung `local_panes` khi mở, đổi Doc ở khung chính (theo A09-Q2)
- [ ] `ed_resume_get(space)` trả tín hiệu nguồn của điểm (điểm đã lưu hay Doc dự phòng từ khung); giao diện dùng tín hiệu này cho cờ dự phòng của SD-02 thay `reason !== null`

## Nghiệm thu

- [ ] Gõ ở hai Doc rồi đóng kho: nhật ký có phiên và quãng đúng, kể cả khi M8 tắt
- [ ] Xóa điểm Viết tiếp cấp không gian, khởi động: mở Doc ở khung chính theo `local_panes`, SD-02 ghi lượt dự phòng
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không đổi bất biến kết phiên của P-B10, không thêm nút "Trở lại vùng viết" hay phép đo thủ công (B10-Q7).

## Bàn giao

(chưa có)
