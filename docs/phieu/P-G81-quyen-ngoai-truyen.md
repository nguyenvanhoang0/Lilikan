# P-G81 · Đánh dấu cả một Quyển là ngoại truyện

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, số Quyển và số Chương.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 46 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). MD-303. Nối tiếp [P-F13](P-F13-ngoai-truyen-so-rieng.md).

- **Làn** B · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng, UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F13](P-F13-ngoai-truyen-so-rieng.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G81`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-F13-ngoai-truyen-so-rieng.md` | dòng 44–100 | 44–100 | 1.220 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 33–60 | 33–60 | 176 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 60–160 | 60–160 | 389 |
| 4 | `app/src/lib/features/structure/labels.ts` | dòng 15–99 | 15–99 | 356 |

## Mục tiêu

Truyện có Quyển 1, Quyển 2, rồi một tập truyện phụ. Ở ⋯ của tập đó chọn «Đánh dấu là Quyển ngoại truyện»: tên nó thôi mang số, Quyển kế tiếp là Quyển 3, mười Chương bên trong thành Ngoại truyện 1 đến 10 và Chương chính phía sau không nhảy số.

## Bất biến

1. Đánh dấu không đổi thứ tự kể, chỗ đứng, ID hay nội dung.
2. Hoàn tác trả đúng loại cũ của **từng** Chương, kể cả Chương vốn đã là ngoại truyện hay không số.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; Hoàn tác | như Mục tiêu; trả đúng loại cũ từng Chương |
| 2 | Trong Quyển có Chương không số («Lời tựa») | giữ không số |
| 3 | Tạo Chương mới, tạo từ bản thảo trong Quyển đó, kể cả khi Quyển trống | là ngoại truyện; ca 6b, 6c của P-F13 nhường chỗ cho luật này |
| 4 | Dời một Chương vào, dời ra | giữ loại của Chương; thông báo có nút «Đánh dấu là ngoại truyện» hoặc «Đổi lại thành Chương thường» |
| 5 | «Đổi lại thành Quyển thường» | hộp nêu số Chương đổi; các Chương ngoại truyện trong Quyển thành Chương thường, Chương không số giữ nguyên |
| 6 | Mọi nơi ghi «Quyển N» | bỏ qua Quyển ngoại truyện khi đếm; Quyển đó ghi «Ngoại truyện · <tên>», chưa đặt tên thì «Quyển ngoại truyện» |
| 7 | Chương của Quyển đang ở Lưu trữ | đổi loại theo, để khi lấy lại vẫn đúng |
| 8 | Gửi lại cùng `op_id`; kho chỉ đọc | không ghi lần hai; mục mờ kèm lý do |
| 9 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; gói cũ | dấu của Quyển đi theo; gói cũ là Quyển thường |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`, `n1_vault/package/`, `n1_vault/import/` (chỉ trường mới của Quyển) và bộ thử; **một** migration nền của N2; `src-tauri/src/library.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh và trường mới, phiếu cho phép); `app/src/lib/text/`, `app/src/lib/features/structure/`, `library/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Cột mới ở `volumes`: `is_side`, 0 hoặc 1, mặc định 0. Lệnh `lib_volume_kind_set` { `op_id`, `story_id`, `volume_id`, `side` } và Hoàn tác theo mã lượt; lịch sử ghi loại cũ của từng Chương, cùng dạng P-F13 đang ghi.
- Số Quyển tính ở **một hàm** dùng chung (nay là `volumeNumber` ở `labels.ts`); tìm hết chỗ tự đếm, kể ở Bàn giao.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** nhiều cách đánh số khác nhau cho nhiều nhóm Quyển.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 5, 6 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật số của P-F13.

## Bàn giao

Điền trước khi mở PR.
