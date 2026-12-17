# P-T11 · Thiết kế trên canvas: Ghép A10: Bộ công cụ, Công cụ và kiểm tra

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N3 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** xong · **Nhận** nguyenvanhoang0 (vẽ mẫu); Claude 1 vẽ lại thành bảng T11 trên canvas
- **Cần có trước** —; **Mở khóa** [P-T14](P-T14-thiet-ke-ghep-wiki-ho-so-goi-y.md), [P-T17](P-T17-thiet-ke-timeline-va-thoi-gian.md), [P-T18](P-T18-thiet-ke-cac-trang-con-trong.md), [P-T19](P-T19-thiet-ke-trang-mo-dun-chua-co-bang.md); phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 5.200 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T11`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 107–127 | 107–127 | 1.176 |

## Mục tiêu

Ghép trang A10 đã có (Công cụ và kiểm tra, ba phạm vi Tạo Truyện, Truyện, Quyển kế thừa) vào A0: thay ba lối vào đang ra toast, rút đường đổi mức. Không vẽ lại A10.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Bộ công cụ: `vb/A10-Bo-cong-cu.md`; quy tắc: `vb/T2-Quy-tac-bo-cong-cu.md`; cột công cụ: `vb/T4-Quy-tac-cot-cong-cu.md`
- Ma trận mô-đun, tổ hợp, đổi mức an toàn: `17` dòng 160–218
- Danh mục mô-đun, tính năng kết hợp: `09` dòng 69–124
- Công cụ nâng cao trong A0: `vb/A0-Trang-tong.md` dòng 286–292
- Công tắc có mô tả: `vb/A12-Mau-bo-chon.md` dòng 34–35; Xem trước tác động: `vb/A11-Cac-dang-cua-so.md` dòng 78–90
- Lối cụt hiện tại: `vb/F1-So-do-dieu-huong.md` dòng 68 trở đi

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Công cụ và kiểm tra của Quyển, Bộ công cụ của Quyển (Toast, Sửa đường; A10 §1 phạm vi «Quyển kế thừa Truyện», §4 lối vào): nối ba nơi đang trỏ tới.
2. **[Luồng]** Tinh chỉnh bộ công cụ, Ẩn hiện nút cột, Bộ công cụ của tôi (Bảng riêng; A10 §1 bước 3, §3).
3. **[Luồng]** Timeline Ngang, Làn (Nâng cao), Đổi mức Wiki × Timeline của Truyện (Sửa đường; A10): từ 4–5 thao tác qua Cài đặt về ≤ 3 thao tác từ chỗ đang đứng.
4. **[Luồng]** Công cụ nâng cao, Gắn đầu, cuối cảnh vào đoạn (Một phần; A0 dòng 265–271).
5. **[Sửa nhỏ]** Hộp Bộ công cụ ở trang Truyện chỉ hiện cách viết và gói đang bật (Sửa lại, F4: 51 điều khiển). Hộp Công cụ nâng cao mỗi thẻ một dòng đã xong 15/12 cùng N12, không làm lại (F5 17/12).
6. **[Đặc tả]** A0 đọc bộ công cụ của Truyện, ẩn lối vào khi mô-đun tắt (Chưa có): quy tắc ẩn hiện theo từng lối vào, một bảng.
7. **[Luồng]** Đổi mức Cơ bản, Nâng cao an toàn (Chưa có, F6): dùng «Áp có xem trước, hoàn tác» của A10 §3 và Xem trước tác động của A11.
8. **[Luồng]** Tắt gói, mô-đun: dữ liệu giữ, lối vào ẩn (Bảng riêng, F6, mới 17/12): tắt ở hộp Bộ công cụ của A0 mở bảng xem trước của A10.
9. **[Sửa nhỏ]** Mặc định cho Truyện mới: cách viết và gói thay ba bộ khởi đầu (F4 17/12: 42 điều khiển; A1.2 hàng 19); mỗi mô-đun một menu mức, mặc định thu gọn. Làm sau khi chốt P-T08.

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Bật, tắt mô-đun là công tắc; đổi mức có dữ liệu bị ẩn thì hiện Xem trước tác động, không hỏi khi hoàn tác được.
- Mỗi mô-đun một dòng: tên, một dòng mô tả, công tắc; mô tả dài vào chú thích khi rê hoặc focus.

## Chỉ số đích

Bật Timeline Nâng cao cho Truyện đang viết: từ 5 xuống ≤ 3 thao tác. Trang A10 (F4: 2,8 màn, 76 điều khiển, 5.779 ký tự) về mỗi màn cuộn ở mức Thoáng. Hộp Công cụ nâng cao: ≤ 4 cỡ chữ (đã gom ở N12), ≤ 1.200 ký tự. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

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
- [ ] Cập nhật F1, F2, F4, F5; Bàn giao
  - F1, F2, F4, F5 trên canvas chưa cập nhật theo bảng mới; chuyển sang P-T21 (chỉnh hợp). Bàn giao do TL ghi khi đóng 17/12.

## Nghiệm thu

- [ ] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Chưa đo đủ §11.4 trên bảng mới; số đo trước → sau và F4 làm cùng P-T21 khi ghép vào A0.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.
  - Chủ dự án chốt hoàn thành ngày 17/12 lúc 22:34 qua trò chuyện với TL. Ô này để chủ dự án tick.

## Không làm

Nội dung từng mô-đun (Wiki P-T14, Timeline P-T17). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
- **Đóng 17/12 (TL, theo lệnh chủ dự án):** Thiết kế nằm ở bảng `T11-Cong-cu-theo-pham-vi` trên canvas (bản `1797521026-cef4`), bản sao `docs/thiet-ke/bang/T11-Cong-cu-theo-pham-vi.dc.html` gộp ở PR TL #356. Độ phủ F5 theo bảng «Đối chiếu 7 phiếu T»: N3, đủ 16/16 dòng việc. Chưa ghép vào A0; chờ chủ dự án duyệt ghép (P-T21).
  - Còn lại: Chưa chốt khóa điều khiển «Gắn cảnh» và hợp đồng cho «Bộ của tôi».
  - PR mẫu #338, #343 đã đóng; thành phần mới đăng ký ở `tra-cuu-thiet-ke.md` §D.
