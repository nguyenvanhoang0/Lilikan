# P-K52 · «Đưa vào Truyện…»: chép cảnh ở Timeline độc lập vào một Truyện

- **Tạo lúc** 2027-01-02 10:12 (UTC+07:00)
- **Ảnh hưởng đến** Timeline độc lập, Chưa phân bổ.
- **Bản sửa của** Không có. Chủ dự án chốt 2/1 10:07, câu 63 ở [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md): làm sau beta, trước bản bán đầu.

- **Làn** D · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N6), Hợp đồng, UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md), [P-G68](P-G68-timeline-doc-lap-doi-ten-cat-xoa.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K52`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 1–80 | 1–80 | 264 |
| 2 | `docs/phieu/P-G68-timeline-doc-lap-doi-ten-cat-xoa.md` | dòng 25–80 | 25–80 | 1.205 |

## Mục tiêu

Lập 30 cảnh ở Timeline độc lập trước khi có Truyện. Tạo Truyện xong, ⋯ › «Đưa vào Truyện…», chọn Truyện: 30 cảnh nằm ở «Chưa phân bổ», đúng thứ tự, kèm tóm tắt, loại và Arc. Nay phải gõ lại từng cảnh.

## Bất biến

1. Bản gốc ở Timeline độc lập không đổi.
2. Một lượt ghi, một Hoàn tác; bị ngắt thì có đủ hoặc không có gì.
3. Không cảnh nào có sẵn trong Truyện bị đổi.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu; Hoàn tác | giữa lượt ghi | như Mục tiêu; chỉ bỏ các cảnh vừa chép |
| 2 | Chọn một phần cảnh | — | chỉ chép phần chọn |
| 3 | Arc đã có trong Truyện; Arc của Thư viện | — | hộp cho chọn dùng Arc trùng tên hoặc tạo mới; cảnh vào đúng Arc |
| 4 | Cảnh có giờ, truyện đích cùng hay khác lịch | — | giữ giờ khi quy đổi được; không thì để trống và nêu số cảnh |
| 5 | Ý, hồ sơ Dùng chung nối với cảnh | — | nối theo; nối tới mục không dùng được trong Truyện thì bỏ, có nêu |
| 6 | Chép lần hai vào cùng Truyện | — | báo «đã chép 30 cảnh lúc…», vẫn cho chép |
| 7 | Hoàn tác khi một cảnh đã được sửa hay gắn bản văn | — | từ chối, nêu cảnh nào |
| 8 | Timeline của Truyện đang tắt; kho chỉ đọc; gửi lại cùng `op_id` | — | mờ kèm nút bật; mờ kèm lý do; một kết quả |
| 9 | 500 cảnh | — | một lượt, ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` và bộ thử; điểm nối chép ở M1, M2, M5 qua `contracts/`; `src-tauri/src/timeline.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`, `docs/phat-trien/sqlite/danh_muc_ma.toml` (phiếu cho phép); `app/src/lib/features/timeline/`, `scene-forms/`, `app/src/lib/bridge/`, `app/src/lib/i18n/`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- Dùng lại đường chép cảnh của Sao chép Truyện (`m04_tl/exchange/`), không viết phép chép thứ hai.
- TL kiểm lại tên lệnh và số dòng khi P-G68 gộp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** dời thay vì chép; đồng bộ hai bên về sau; chiều ngược lại.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Việc ngoài các ca trên.

## Bàn giao

Điền trước khi mở PR.
