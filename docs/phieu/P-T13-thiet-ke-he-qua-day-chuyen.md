# P-T13 · Thiết kế trên canvas: Hệ quả dây chuyền và định danh

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N14 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho · **Nhận** — (tài khoản nào cũng vẽ mẫu; Claude 1 tổng hợp ở P-T21)
- **Cần có trước** [P-T08](P-T08-thiet-ke-chot-muc-mac-dinh-a0.md), [P-T09](P-T09-thiet-ke-xoa-luu-tru-khoi-phuc.md); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 3.500 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T13`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–178 | 9–178 | 3.301 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 135–147 | 135–147 | 175 |

## Mục tiêu

Khi một thứ bị xóa, gộp, dời hay mất, những thứ trỏ vào nó đi đâu: vẽ Xem trước tác động và việc trong Cần xử lý cho từng ca, theo 17 §3, §5, §6.1.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Ca dữ liệu chưa thiết kế: `vb/F6-Du-lieu-chua-thiet-ke.md` dòng 17–26
- Xóa Chương, gỡ quan hệ, bỏ lịch: `vb/F8-Ca-du-lieu-con-lai.md` dòng 18–76
- Gộp hồ sơ: `vb/F7-Xoa-Quyen-gop-ho-so.md` dòng 88–152
- Neo văn bản: `17` dòng 303–328; hoàn tác cấu trúc: `17` dòng 289–298
- Xem trước tác động: `vb/A11-Cac-dang-cua-so.md` dòng 78–90; dải chấm xem trước: `vb/A3-Form-thiet-ke-lai.md` dòng 77–121
- Màn sự cố đã dựng: `vb/A19-Khung-cua-so-va-su-co.md`

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. **Xóa hồ sơ Wiki đang được dùng**: liên kết, mệnh đề, bản ghi theo mốc, quan hệ (Chưa có, F6).
2. **Xóa Chương, cảnh** kéo theo lượt mệnh đề, bản ghi theo mốc, ghi chú gắn đoạn (F8 mục 2) và **Gộp hai hồ sơ trùng** (F7 mục 3): ghép vào A0.
3. **Gỡ quan hệ hai chiều; bỏ lịch** (F8 mục 3, 4): ghép vào A0.
4. **Đổi tên hồ sơ**: tên cũ thành bí danh, chữ trong bản văn (Chưa có, F6).
5. **Neo lệch và đoạn có neo bị xóa**: danh sách, gắn lại (Chưa có).
6. **Mở lại sau khi tắt đột ngột** (Chưa có) — đối chiếu màn sự cố A19 đã dựng, chỉ vẽ phần còn thiếu.
7. **Hoàn tác thao tác cấu trúc**: bao xa, qua phiên (Chưa có, F6).

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Mọi ca có kéo theo dùng Xem trước tác động (chip có số, thiet-ke-man §5); việc còn phải xử lý sau đi vào Cần xử lý, có lối mở từ thông báo.
- Ghi rõ Ctrl+Z hoàn tác được tới đâu (một thao tác cấu trúc, cả lượt gộp) và chỗ hiện lịch sử hoàn tác nếu có.

## Chỉ số đích

Mỗi hộp Xem trước tác động ở mức Thoáng với 30 mục kéo theo; danh sách dài thu gọn theo nhóm. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

## Phạm vi sửa

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.1.

## Hợp đồng

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.2.

## Miền hỗ trợ

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.3 (Trong miền và **Ngoài miền:** ghi ở đó).

## Tiến độ

- [ ] Cổng `--gate bat-dau`, đọc mục lục bước `thiet-ke` và phiếu; liệt kê thành phần tái dùng; đăng ký thành phần mới ở tra cứu §D
- [ ] Vẽ màn và trạng thái
- [ ] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [ ] Cập nhật F1, F2, F4, F5; Bàn giao

## Nghiệm thu

- [ ] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Trang Cần xử lý đầy đủ (P-T18); quy tắc dữ liệu mới (theo 17). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
