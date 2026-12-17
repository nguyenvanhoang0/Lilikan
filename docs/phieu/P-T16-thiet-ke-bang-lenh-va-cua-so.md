# P-T16 · Thiết kế trên canvas: Bảng lệnh và cửa sổ

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N8 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 3) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** Nam349256 (Codex)
- **Cần có trước** — (F5 ghi «Cần trước: N0 (Ctrl+K)», nhưng Ctrl+K đã chốt 02/12 ở A1.2 #83; bản F5 trên canvas cần bỏ vế này); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.600 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T16`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 195–206 | 195–206 | 593 |

## Mục tiêu

Ghép Bảng lệnh và các dạng cửa sổ đã có của A11 vào A0, và liệt kê các lệnh Bảng lệnh nhận thay menu Thêm (N7). Không vẽ lại A11.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Dạng cửa sổ, Bảng lệnh: `vb/A11-Cac-dang-cua-so.md` dòng 9–22, 78–99
- Form Mở nhanh, Bảng lệnh: `vb/A3-Form-thiet-ke-lai.md` dòng 492–510
- Phím đã có: `vb/L3-Quy-tac-bo-cuc.md` dòng 135–147; `vb/A1-2-Quyet-dinh-va-lo-trinh.md` hàng #83
- Lệnh đã bớt khỏi menu Thêm: `vb/F5-Nhom-viec.md` dòng 54–67
- Quy tắc mở và quay lại: `16` dòng 83–95

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Bảng lệnh (Bảng riêng; A11, A1.2 hàng 15, Ctrl+Shift+P): chỗ mở, tiền tố `>`, `@`, `#`, lối ra về con trỏ. **Chốt 17/12 (chủ dự án):** `#` là **tìm thẻ**; chỗ A11 và A3 F19 đang dùng `#` cho Chương phải đổi theo; nếu cần tiền tố riêng cho Chương thì đề xuất trong mẫu và ghi Cần chốt, không tự dùng lại `#`.
2. **[Đặc tả]** Danh sách lệnh: mọi lệnh có trong menu, gồm lệnh bớt khỏi menu Thêm ở N7 (`vb/F5-Nhom-viec.md` 54–67), mỗi lệnh ghi phím nếu có; một bảng.
3. **[Luồng]** Cửa sổ lớn, tách cửa sổ (Bảng riêng; A11 dòng 78–99): việc nào ở A0 mở bằng dạng nào.
4. **[Luồng]** Thay cửa sổ chọn cũ bằng cửa sổ lớn A11 §5: chọn chủ thể ở A0 và A5, Gắn với ở A8, «Xem tất cả» ở Tài liệu › Wiki (A1.2 hàng 15) (F5 17/12).
5. **[Sửa nhỏ]** Áp A12 vào A0, A5: ma trận Cấu hình, ô màu Chủ đề, nút đoạn có icon, lớp Timeline có mắt (A1.2 hàng 16) (F5 17/12).
6. **[Luồng]** Đặt tên tab: bấm đúp tên tab hoặc ⋯ của tab › Đổi tên (Một phần, F3) (F5 17/12).
7. **[Đặc tả]** Lệnh «Thư viện chức năng» trong danh mục lệnh (nhóm Trợ giúp) và liên kết cuối hộp Công cụ nâng cao (F9 §1) (F5 17/12).
8. **[Sửa nhỏ]** Menu Thêm (78 điều khiển) và ⋯ tài liệu (76) còn Ngợp với cột Tài liệu mở (F4 17/12): dời lệnh ít dùng sang Bảng lệnh (F5 17/12).

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Mở là focus ô gõ; ↑↓ chọn, Enter chạy, Esc đóng và trả focus về vùng viết ở đúng con trỏ.
- Kết quả gần đây lên đầu; mỗi hàng hiện phím tắt ở bên phải để người viết học phím.
- Phân biệt rõ Ctrl+P (Mở nhanh) và Ctrl+Shift+P (Bảng lệnh): cùng khung hay hai khung, ghi trong Đặc tả màn.

## Chỉ số đích

Mọi lệnh tới được trong ≤ 2 thao tác từ vùng viết (phím rồi Enter, hoặc phím, gõ, Enter). Bảng lệnh mở ở mức Thoáng. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

## Phạm vi sửa

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.1.

## Hợp đồng

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.2.

## Miền hỗ trợ

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.3 (Trong miền và **Ngoài miền:** ghi ở đó).

## Tiến độ

- [x] Cổng `--gate bat-dau`, đọc mục lục bước `thiet-ke` và phiếu; liệt kê thành phần tái dùng; đăng ký thành phần mới ở tra cứu §D
- [x] Vẽ màn và trạng thái
- [x] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [x] Soạn hàng cập nhật F1, F2, F4, F5 trong đặc tả để ghép canvas; Bàn giao

## Nghiệm thu

- [x] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Ô 4 không áp dụng: tái dùng thành phần §A; đã tra §D và PR mở, không có thành phần mới để đăng ký.
  - Ô 5 không phát sinh phím mới; phím dùng lại đã đối chiếu §A6 và ghi ca Telex/VNI khi dựng.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Lệnh của mô-đun chưa ghép. Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước thiết kế, 2/2 mục phiếu. Tra cứu §A–D; bản chữ A1.1 7–41, A1.2 89–95/151–166, A3 387–413/492–510, A5 8–46/62–70/100–139, A8 84–121, A11 9–22/78–113, A12 14–35/49–56/65–93, A19 9–30/41–58, L2 1–22, L3 45–80/135–147, P10b 57–62, T1 9–26, T2 8–89, T4 8–45, T16 67–142, mẫu cũ P-T16 237–274/298–326, Trang-thai 15–23.
- **Tra thêm** F1 §2–3, F2 §2 và dữ liệu k5/k6/r6/s6, F3 §2–3, F4 §2–3 và hàng write/doc/tbmore, F5 N7, F9 §1; 09 ST-01–04/TK/KHUNG; 16 83–95/133–154; 17 211–218/289–298/329–349; hợp đồng lệnh đọc/lỗi liên quan. A10 HTML chỉ style cần dùng, header và §1. A0 bản chữ 1–10/70–146/265–271 để kiểm neo Thêm, ⋯, Chủ thể và footer Công cụ nâng cao vì bảng rời thiếu cách ghép; không sửa A0.
- **Mẫu** [HTML tự chứa](../thiet-ke/mau/P-T16/bang-lenh-va-cua-so.html) và [đặc tả, hàng F1/F2/F4/F5](../thiet-ke/dac-ta/P-T16-bang-lenh-va-cua-so.md). Đối chiếu bản chép 17/12 và quyết định #334.
- **Số đo** Thêm 78/1.637 → ≤70/1.339, ⋯ tài liệu 76/1.802 → ≤70/1.325 (dự kiến toàn màn). Lát cắt đo 5 đích/menu, nhỏ nhất 34 px. Bảng lệnh chưa ghép → đích ≤14/1.200, 2 kích hoạt + gõ nếu cần. Chromium qua 1440/1100, năm chủ đề, Tương phản cao, focus và mẫu 500/300. Đo lại A0 sau ghép.
- **Thành phần mới / Phím mới** Không có. # tìm thẻ; Ctrl+P và Ctrl+Shift+P mở hai chế độ của cùng khung A11.
- **Cần chốt** Danh mục/ghim lệnh động, lịch sử Gần đây, đích lọc thẻ và số đếm, lưu tên tab, lỗi/khôi phục cửa sổ. **Câu hỏi** Cần giữ lịch sử lệnh và khung Phụ tách qua lần mở lại app không?
- **Tiêu hao** 1 phiên Codex. Không có số đo % hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất trong phiên.
