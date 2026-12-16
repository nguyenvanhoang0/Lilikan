# P-T19 · Thiết kế trên canvas: Trang của mô-đun chưa có bảng

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N15 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12; quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 4) · **Cỡ** L · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho · **Nhận** Claude 1 (tài khoản mở được canvas gốc)
- **Cần có trước** [P-T11](P-T11-thiet-ke-ghep-a10-bo-cong-cu.md); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**5 mục · khoảng 4.000 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T19`. Mục 1 là quy chuẩn chung: đọc một lần mỗi phiên, kèm các mục ở §1 của nó. Bảng nguồn còn lại mở trên canvas.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | toàn tệp | 1–112 | 1.756 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 216–226 | 216–226 | 120 |
| 3 | `docs/thiet-ke/van-ban/M07-Ngon-ngu-doi-chieu.md` | toàn tệp | 1–33 | 255 |
| 4 | `docs/thiet-ke/van-ban/M08-Hanh-trinh-viet.md` | toàn tệp | 1–51 | 267 |
| 5 | `docs/thiet-ke/van-ban/F9-Thu-vien-chuc-nang.md` | toàn tệp | 1–95 | 1.632 |

## Mục tiêu

Vẽ mới ba trang mô-đun có trong danh mục 09 nhưng bảng nguồn đã gỡ: Ý tưởng cạnh bản văn (M03), Hành trình viết (M08), Đối chiếu bản dịch (M07).

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. **Ý tưởng cạnh bản văn** (Chưa có): cột công cụ trong A0, dùng chung dữ liệu với trang Ý tưởng của P-T18.
2. **Hành trình viết** (Chưa có): phiên, cột mốc, tổng hợp tiến độ, sản lượng (HTV-01, 03, 04, LIB-09); «Chưa đo» khác với 0 (Trang-thai §6).
3. **Mục tiêu viết của Chương** (Toast).
4. **Đối chiếu bản dịch** (Chưa có): đánh dấu bản dịch, đối chiếu theo cảnh, gói ngữ cảnh (NDO-03, 05, 07).

Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Đối chiếu bản dịch dùng bố cục hai khung của L3 §7; ghi cuộn đồng bộ và phím chuyển khung (F6, Shift+F6).
- Mỗi trang ẩn khi mô-đun tắt (P-T11).

## Chỉ số đích

Mỗi trang ở mức Thoáng; mở từ vùng viết ≤ 2 thao tác khi mô-đun bật. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

## Phạm vi sửa

Canvas gốc: bảng của nhóm và A0, A1.2 (hàng quyết định mới), F1, F2, F4, F5. Không chạm mã. Chép về `docs/thiet-ke/`, `vi.json` và viết phiếu dựng là việc của TL.

## Hợp đồng

Không đổi lệnh, mã lỗi hay schema. Dữ liệu chưa có ghi dòng **Cần chốt** trong bảng đối chiếu (§7 quy chuẩn), không tự đặt mã, tên lệnh hay số.

## Miền hỗ trợ

- Trong miền: Windows 10 và 11, khung 1440 × 900 và 1100 px, năm chủ đề và Tương phản cao, chuột và bàn phím, bộ gõ Telex, VNI.
- **Ngoài miền:** cảm ứng, trình đọc màn hình ngoài thuộc tính ARIA ghi trong đặc tả, hệ điều hành khác, ngôn ngữ giao diện ngoài tiếng Việt.

## Tiến độ

- [ ] Đọc quy chuẩn và bảng nguồn; liệt kê thành phần tái dùng
- [ ] Vẽ màn và trạng thái
- [ ] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [ ] Cập nhật F1, F2, F4, F5; Bàn giao

## Nghiệm thu

- [ ] Mọi việc ở «Việc cần vẽ» có màn trên canvas hoặc dòng ghi lý do không vẽ; F5 đổi nhãn tương ứng.
- [ ] Mỗi màn có Đặc tả màn đủ chín phần (§8), Bảng tương tác không để trống cột nào.
- [ ] Chỉ số đích đạt, hoặc ghi lý do từng chỗ vượt; không còn lối vào cụt trong phạm vi nhóm.
- [ ] Phím mới không trùng bảng phím đã có (L3 §10, He-thiet-ke, A1.2 #11, #17, #83).
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Số liệu thật của Hành trình viết (dữ liệu theo 09). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
