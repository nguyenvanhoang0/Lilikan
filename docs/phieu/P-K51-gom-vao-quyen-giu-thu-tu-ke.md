# P-K51 · «Gom vào Quyển…» giữ nguyên thứ tự kể

- **Tạo lúc** 2027-01-02 10:12 (UTC+07:00)
- **Ảnh hưởng đến** Hộp Gom Chương vào Quyển.
- **Bản sửa của** Không có. Chủ dự án chốt 2/1 10:07, câu 61 ở [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). Thay chốt 23/12 của [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md) (luôn đứng sau Chương cuối). TL sửa 2/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1030.md).

- **Làn** B · **Bước** Đợt 5 (trước beta) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K51`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/structure/renumber.ts` | dòng 1–159 | 1–159 | 743 |
| 2 | `app/src/lib/features/structure/GatherDialog.svelte` | dòng 28–75 | 28–75 | 174 |

## Mục tiêu

Viết 8 Chương ngoài Quyển, tạo Quyển 1, viết Chương 9 trong đó, rồi gom tám Chương đầu: thứ tự vẫn 1 đến 9. Nay Chương 9 thành Chương 1, tám Chương đầu thành 2 đến 9.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | không Chương nào đổi số; xem trước nói «Không đổi thứ tự» |
| 2 | Chương đứng sau Quyển | vào cuối Quyển |
| 3 | Vừa có Chương trước, vừa có Chương sau Quyển | trước vào đầu, sau vào cuối, mỗi nhóm giữ thứ tự |
| 4 | Chương ngoài Quyển xen giữa các Chương của Quyển | giữ đúng chỗ |
| 5 | Giữa Chương được chọn và Quyển đích có Quyển khác | vẫn vào đầu hoặc cuối theo phía; xem trước nêu đủ Chương nào đổi số |
| 6 | Quyển chọn sẵn | Quyển làm **ít Chương đổi số nhất**; bằng nhau thì Quyển đứng sau |
| 6b | Ba Chương đứng trước Quyển 1, năm Chương đứng sau Quyển 3, tất cả được đánh dấu sẵn | không chọn Quyển bắt ba Chương đầu nhảy qua Quyển 1 và 2 nếu có Quyển khác đổi ít số hơn |
| 6c | Bỏ, thêm dấu một Chương; tác giả đã tự chọn Quyển rồi mới đổi dấu | tính lại; Quyển đã tự chọn giữ nguyên |
| 7 | Gom vào Quyển mới, Quyển trống | như nay |
| 8 | Hoàn tác; danh sách đổi khi hộp đang mở; mất phản hồi | như nay |
| 9 | «Dời…» (hộp khác) | không đổi |

## Phạm vi sửa

`app/src/lib/features/structure/` (`renumber.ts`, `GatherDialog.svelte`, `labels.ts`, `vi.json`), `app/src/lib/bridge/` (lệnh mẫu nếu cần), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust: lõi nhận chỗ đứng của từng Chương.

## Hợp đồng

- Chỗ đứng tính ở `renumber.ts`, kèm ca thử cho từng hàng 1 đến 6.
- Lõi từ chối một cách đặt nào đó thì dừng, ghi Bàn giao, không đổi lõi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; chuột, bàn phím; 3.000 Chương.
- **Ngoài miền:** gom bản thảo chưa thành Chương.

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
