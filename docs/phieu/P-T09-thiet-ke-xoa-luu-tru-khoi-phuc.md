# P-T09 · Thiết kế trên canvas: Xóa, Lưu trữ và Khôi phục cho mọi loại

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N1 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 1) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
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
- [x] Ghi phần cập nhật F1, F2, F4, F5 ở mục 12 của mẫu. Hoàn tất Bàn giao.

## Nghiệm thu

- [x] Đạt §11.4 của [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).
  - Ô 1: nhãn F5 và các cập nhật F1, F2, F4 của nhóm ghi tại mục 12 để TL ghép canvas.
  - Ô 3: ca hiếm phải xem tác động hoặc chọn lại vị trí có thêm một thao tác. Mục 9 ghi lối Delete hoặc Bảng lệnh.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Hệ quả dây chuyền khi xóa hồ sơ đang dùng, đổi tên hồ sơ (P-T13). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke` và 2/2 mục phiếu. Đã tra phiếu 23–85, Tra cứu §§A, B1–B3, C1, D; 16:100–130, 09:202–245, 17:52–119, 289–298. Bảng chữ: B1:10–25; B2:30–40; B3:25–37; A1.1:7–41; A3:387–413, 556–583; A5:117–125; A11:78–99; A12:36–64; A14:31–34; F1:68–83; F2:16–29; F3:21–35; F4:15–34; F7:9–87; F8:18–38; T3:30–40. HTML: A10 style, đầu trang và mục 1; B1:145–192; dữ liệu F2:999, F3:1020 và F4:1026 chỉ hàng liên quan. Hợp đồng đã tra: ContextMenu:46–66, `0001_n1_kho.sql`:45–86, `danh_muc_ma.toml`:30–70, `lenh_nen_v0.toml`:23–53 và `ver_restore`, bảng lỗi và hai câu kho bận/chỉ đọc trong `vi.json`. Không cần tra đoạn A0 vì bảng rời và F3 đủ xác định lối vào.
- **Mẫu** [Xóa, Lưu trữ và Khôi phục](../thiet-ke/mau/P-T09/xoa-luu-tru-khoi-phuc.html). Bảng F1/F2/F4/F5 có nội dung cập nhật ở mục 12. Mẫu giữ F13, F24, F7 làm đích cho các lát cắt.
- **Số đo trước → sau** F4, khuôn danh sách gần nhất, 35 điều khiển / 816 ký tự / 6 cỡ chữ → 24 / 724 / 3, đích bấm ≥32 px với 50 mục. Mẫu 1100 px không tràn. Lối khôi phục trước đây chưa hoàn chỉnh → 3 thao tác từ thanh điều hướng. Xóa thường ≤2. Đường xem trước hoặc chọn lại vị trí ghi tại mục 9.
- **Thành phần mới** Trang Lưu trữ dùng chung, tái dùng B1, A12 và điều khiển §A. Đăng ký ở [PR #344](https://github.com/nguyenvanhoang0/Lilikan/pull/344).
- **Phím mới** Delete trên hàng đang chọn và có focus, ngoài vùng viết/nhập/ghép chữ. Đã so §A6. Ctrl+Z và Shift+F10 dùng phạm vi có sẵn.
- **Cần chốt** Hợp đồng đọc Lưu trữ và vị trí cũ, xem trước/xóa vĩnh viễn, khả năng khôi phục Phiên bản và Thẻ Wiki, vòng đời Timeline và bốn loại mới ở mục 3.
- **Tiêu hao** Hạn mức 5 giờ trước → sau: không có số hiển thị. 1 phiên.
- **Câu hỏi cho chủ dự án** Khi cha đã mất vĩnh viễn, chốt đích hẹp ở mục 7 hay giữ mục trong Lưu trữ tới khi có một luồng chuyển phạm vi? Thẻ Wiki có khôi phục ngoài Ctrl+Z không?
