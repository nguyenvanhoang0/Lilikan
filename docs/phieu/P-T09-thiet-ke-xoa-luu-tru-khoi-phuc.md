# P-T09 · Thiết kế trên canvas: Xóa, Lưu trữ và Khôi phục cho mọi loại

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N1 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 1) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** xong · **Nhận** nguyenvanhoang0 (vẽ mẫu); Claude 1 vẽ lại thành bảng T09 trên canvas
- **Cần có trước** [P-T08](P-T08-thiet-ke-chot-muc-mac-dinh-a0.md); **Mở khóa** [P-T13](P-T13-thiet-ke-he-qua-day-chuyen.md); phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.600 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T09`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 68–80 | 68–80 | 639 |

## Mục tiêu

Đưa xóa, lưu trữ, khôi phục của mọi loại vào A0 bằng mẫu đã có (A3 F24 «Xóa và hoàn tác», «Xóa vĩnh viễn», F7). Phần vẽ mới duy nhất là nội dung trang Lưu trữ trên khuôn danh sách của Thư viện.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Ca xóa Quyển, Lưu trữ cả Quyển: `vb/F7-Xoa-Quyen-gop-ho-so.md` dòng 9–87
- Ô CRUD thiếu: `vb/F3-Ma-tran-CRUD.md` dòng 21–35
- Mẫu Xóa và hoàn tác, Xóa vĩnh viễn: `vb/A3-Form-thiet-ke-lai.md` dòng 556–583
- Xóa, Lưu trữ, ranh giới: `17` dòng 83–119; hoàn tác cấu trúc: `17` dòng 289–298
- Hộp xác nhận: `vb/A11-Cac-dang-cua-so.md` dòng 78–90; menu chuột phải: `app/src/lib/ui/overlay/ContextMenu.svelte`
- Khuôn danh sách có lọc (trang Lưu trữ): `vb/B1-Thu-vien.md`; chip lọc: `vb/A12-Mau-bo-chon.md` dòng 36–64

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Khôi phục mục đã lưu trữ (Toast; A3 F24 dòng 556–583): từ toast Hoàn tác và từ trang Lưu trữ.
2. **[Vẽ mới trên khuôn B1]** Trang Lưu trữ (Chưa có): chỉ định cột, bộ lọc theo loại và Truyện (A12 F1–F8), hai thao tác Khôi phục, Xóa vĩnh viễn; bố cục lấy nguyên khuôn danh sách `vb/B1-Thu-vien.md`.
3. **[Luồng]** Xóa ghi chú, bản ghi theo mốc, Arc, vai trò văn bản (Chưa có, F3): đều dùng F24; chỉ ghi lối vào ở từng chỗ (menu ⋯, chuột phải, phím Delete khi hàng được chọn ngoài vùng viết).
4. **[Luồng]** Xóa có hoàn tác cho 7 loại đang là toast và Khôi phục 11 loại (F3): bảng một hàng mỗi loại, cùng F24 và trang Lưu trữ.
5. **[Luồng]** Ghi chú sửa được chữ (Một phần; A3 F13 Sửa tại chỗ dòng 387–413).
6. **[Luồng]** Xóa Quyển, Lưu trữ cả Quyển, Xóa vĩnh viễn từ Lưu trữ (Bảng riêng; `vb/F7-Xoa-Quyen-gop-ho-so.md` 9–87).

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Xóa hoàn tác được: không hỏi, toast có Hoàn tác và Ctrl+Z (thiet-ke-man §5). Xóa vĩnh viễn: hộp xác nhận, ghi số mục kéo theo.
- Ghi phím xóa trên hàng đang chọn (Delete hay không) và kiểm xung đột với vùng viết: Delete trong bản văn không được xóa đối tượng.
- Chuột phải trên hàng ở mục lục, danh sách Wiki, Timeline mở cùng mục với menu ⋯, có Xóa ở cuối, tách bằng đường kẻ.

## Chỉ số đích

Xóa một mục từ nơi đang thấy nó: ≤ 2 thao tác. Khôi phục từ trang Lưu trữ: ≤ 3 thao tác từ thanh điều hướng. Trang Lưu trữ ở mức Thoáng với 50 mục. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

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

Hệ quả dây chuyền khi xóa hồ sơ đang dùng, đổi tên hồ sơ (P-T13). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
- **Đóng 17/12 (TL, theo lệnh chủ dự án):** Thiết kế nằm ở bảng `T09-Xoa-luu-tru-khoi-phuc` trên canvas (bản `1797521026-cef4`), bản sao `docs/thiet-ke/bang/T09-Xoa-luu-tru-khoi-phuc.dc.html` gộp ở PR TL #356. Độ phủ F5 theo bảng «Đối chiếu 7 phiếu T»: N1, đủ 8/8 dòng việc. Đã ghép vào A0 (nhóm Lưu trữ trong Thư viện).
  - Còn lại: Bảng nơi khôi phục còn ô Cần chốt; lệnh và quyền Xóa vĩnh viễn chưa chốt. Phím Delete chưa vào danh mục phím của T12.
  - PR mẫu #339, #344 đã đóng; thành phần mới đăng ký ở `tra-cuu-thiet-ke.md` §D.
