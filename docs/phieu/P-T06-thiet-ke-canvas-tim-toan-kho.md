# P-T06 · Thiết kế trên canvas: Tìm toàn kho

- **Tạo lúc** 2026-12-14 09:00 (UTC+07:00)
- **Ảnh hưởng đến** [docs/thiet-ke](../thiet-ke/README.md) (bảng M06 mới, A0, F5), P-B27 và P-B29 (phiếu dựng và nối màn tìm, còn là dự kiến), `app/src/lib/i18n/vi.json`.
- **Bản sửa của** Không có. Tách từ nhóm 5 của bản đầu [P-T05](P-T05-thiet-ke-canvas-sao-luu-nhap-xuat.md) ngày 14/12.

- **Làn** TL · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** san_sang · **Nhận** Claude 1 (tài khoản mở được canvas gốc)
- **Cần có trước** [P-C12](P-C12-tim-co-dau-khong-dau-dung-unicode.md) (hợp đồng kết quả và vùng khớp phải chốt); **Mở khóa** viết và giao P-B27, P-B29

## Mục lục đọc

**3 mục · khoảng 500 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T06`.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-C15-mo-dung-ban-va-doan-tu-ket-qua-tim.md` | Mục tiêu | 17–20 | 70 |
| 2 | `docs/thiet-ke/van-ban/M06-Tim-kiem.md` | dòng 1–27 | 1–27 | 265 |
| 3 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 198–208 | 198–208 | 132 |

## Mục tiêu

Vẽ lại màn Tìm toàn kho trên canvas gốc, thay bản M06 02/12 đã gỡ khỏi A0 (F5 ghi «Chưa có»), để P-B27 dựng đúng thiết kế. Làm sau khi P-C12 gộp, khi hợp đồng kết quả (vùng khớp, trạng thái chỉ mục) đã ổn định. Kiểm bằng: bảng M06 mới ghép vào A0 có các trạng thái dưới đây.

## Việc cần vẽ

- **Màn tìm**: ô truy vấn, «Trong» (Truyện), Khớp có dấu hoặc Không dấu, nhóm kết quả Wiki và Bản thảo, đoạn trích có tô vùng khớp. Vùng khớp là vùng tô sáng đầu tiên theo thứ tự trong đoạn; hai lượt khớp chồng nhau thì tô vùng gộp (đã chốt ở #209).
- **Trạng thái chỉ mục**: đã cập nhật (kèm giờ), đang cập nhật (`search_status.updating`), đang dựng lại sau khi phục hồi, trống.
- **Xem nhanh chỉ đọc** và «Mở ở đoạn này»; «Trở lại vùng viết» giữ truy vấn (đã có ở M06 02/12).
- **Trạng thái đích** theo P-C15: `khop`, `da_doi` (mở gần đoạn cũ), `bi_xoa` (Doc đã xóa hoặc ở Lưu trữ), `ban_cu_da_don` (bản cũ đã bị dọn). Mỗi trạng thái một câu và một việc làm tiếp. Mã `trang_thai` do P-C15 chốt; nếu khác thì theo P-C15.
- **Một bảng đối chiếu dữ liệu**: chữ hay số ↔ trường của `search_query`, `search_status`. Chỗ chưa đủ ghi dòng **Cần chốt**, không dừng chờ.

## Phạm vi sửa

Canvas gốc (bảng M06 mới, ghép vào A0, `canvas.json`). Chép về `docs/thiet-ke/`, F5 và `vi.json` là việc của TL. Không chạm mã.

## Hợp đồng

Không đổi lệnh, mã lỗi hay schema.

## Tiến độ

- [ ] Màn tìm và trạng thái chỉ mục
- [ ] Xem nhanh, trạng thái đích, bảng đối chiếu, Bàn giao

## Nghiệm thu

- [ ] M06 mới có đủ các trạng thái ở trên, ghép vào A0.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa. AI không tự tick ô này.

## Không làm

Mã giao diện và nối lệnh (P-B27, P-B29); đổi hợp đồng; Ý tưởng, Duyệt nhanh và các trang còn trống khác ở F5; thay thế hay tìm trong Wiki linh hoạt.

## Bàn giao

- Phiên bản canvas trước và sau:
- Đã vẽ:
- Dòng Cần chốt:
- Chữ cần chép vào `vi.json`:
