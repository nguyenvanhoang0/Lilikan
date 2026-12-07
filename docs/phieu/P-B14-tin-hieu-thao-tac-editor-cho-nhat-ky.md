# P-B14 · Tín hiệu thao tác editor cho nhật ký

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B12](P-B12-noi-bo-ghi-phien-va-trang-thai-khung.md) · **Mở khóa** —

> **Cần chốt thiết kế trước khi sẵn sàng.** Chủ dự án chốt hợp đồng tín hiệu thao tác (mục Hợp đồng) qua PR TL rồi mới chuyển `san_sang`.

## Mục tiêu

Nhật ký (17 §6.6) xác định phiên viết, đo viết tích cực, cụm gõ và số đếm từ **từng thao tác đã chốt** của editor (gõ, xóa, dán, hoàn tác), không suy từ sự kiện lưu. Tách từ P-B12 ngày 07/12 sau duyệt vòng 1 PR #86: C1 (gõ nhiều lần trong một nhịp lưu thì 0 quãng) và câu hỏi B12-Q2/Q3 (số đếm, phạm vi khi chưa có bộ đếm); phiên viết thêm vào sau duyệt vòng 2 (B12-Q7), vì N6 gắn việc mở phiên viết với ghi dòng đếm.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.6; [05](../hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md) §2.1 TG-06, TG-10
- P-C03 Bàn giao (C03-6: phạm vi dòng đếm), P-B12 Bàn giao, duyệt vòng 1 PR #86 (C1, B12-Q2/Q3)
- `tham_so_mac_dinh.toml` `[phien]` (`cap_thao_tac_tich_cuc`, `cum_go`)

## Hợp đồng (chờ chốt)

Hướng dự kiến: editor gom các thao tác đã chốt (sau IME) thành danh sách ngắn kèm loại thao tác và mốc (UTC, đơn điệu), gửi cùng lượt lưu hoặc qua một lệnh riêng; adapter chuyển cho bộ ghi N6. Cần chốt: kênh gửi, mã loại thao tác (qua `danh_muc_ma.toml`), cách biểu diễn "chưa đo" cho số đếm, phạm vi mặc định của dòng đếm.

## Phạm vi sửa

(chốt cùng hợp đồng)

## Nghiệm thu (dự kiến)

- [ ] Gõ ở hai Doc với M8 tắt: có phiên viết đúng
- [ ] Gõ hai lượt trong một nhịp lưu ở mỗi Doc: mỗi Doc có quãng đúng theo `cap_thao_tac_tich_cuc`
- [ ] Dán và hoàn tác không tính là gõ
- [ ] Số đếm theo phạm vi đã chọn lúc thao tác; chưa đo thì không ghi `0`

## Không làm

Không đổi vòng đời phiên, khoảng chưa đo, ranh giới đồng hồ (P-B12).

## Bàn giao

(chưa có)
