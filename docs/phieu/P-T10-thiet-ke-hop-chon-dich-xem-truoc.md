# P-T10 · Thiết kế trên canvas: Hộp chọn đích, xem trước và xác nhận

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N2 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** xong · **Nhận** nguyenvanhoang0 (vẽ mẫu); Claude 1 vẽ lại thành bảng T10 trên canvas
- **Cần có trước** [P-T08](P-T08-thiet-ke-chot-muc-mac-dinh-a0.md); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 5.200 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T10`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 83–106 | 83–106 | 1.181 |

## Mục tiêu

Nối các hộp đã có (hộp Dời, Sao chép, Liên kết của Trang-thai §5; form A3; hộp nhiều bước B4) vào các nút đang ra toast ở trang Truyện, Quyển và A0. Không dựng khung hộp mới.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Hộp Dời, Sao chép, Liên kết trích dẫn: `vb/Trang-thai.md` dòng 41–52
- Hộp nhiều bước: `vb/B4-Cai-dat.md` dòng 88–125; Xem trước tác động: `vb/A11-Cac-dang-cua-so.md` dòng 78–90
- Ảnh và bìa: `vb/A3-Form-thiet-ke-lai.md` dòng 598–602; Nhập, Phục hồi: dòng 531–555
- Nhập .docx, .md: `vb/F8-Ca-du-lieu-con-lai.md` dòng 90–109; chuyển kho: `vb/F7-Xoa-Quyen-gop-ho-so.md` dòng 153–181
- Chức năng trang Truyện, Quyển: `16` dòng 116–132; tổ chức bản thảo: `09` dòng 223–245; vị trí Doc: `17` dòng 52–71
- Lối vào B4 cần nối: `vb/B4-Cai-dat.md` dòng 19–70

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Gom Chương vào Quyển, Nhãn trạng thái Chương (Sửa đường; A0): rút đường đang 4–5 thao tác về ≤ 3.
2. **[Luồng]** Tạo Chương từ bản thảo, Dời Chương hoặc bản thảo, Chuyển Chương sang Quyển khác (Toast, F3; hộp Dời `vb/Trang-thai.md` 41–52), kéo thả bản thảo sang phạm vi khác mở cùng hộp (Bảng riêng); nút «Gom vào Quyển…» ở đầu khối Chương ngoài Quyển (F5 17/12).
3. **[Luồng]** Đổi ảnh bìa, Ảnh bìa Truyện, Quyển (Toast, Bảng riêng; A3 F26 dòng 598–602).
4. **[Luồng]** Kho ảnh (Một phần; A0) và **[Sửa nhỏ]** Tải ảnh lên kho (Chưa có, F3): thêm nút tải lên và vùng kéo thả vào F26 và kho ảnh, báo lỗi từng tệp (định dạng, dung lượng; quy tắc A1.2 #84), thẻ việc nền B4 cho tệp đang nhập; thư mục Tài nguyên bản đồ trong nhóm Ảnh; không trang mới (F5 17/12).
5. **[Luồng]** Phục hồi toàn Thư viện, Nhập gói, Nhập tệp .docx/.md, Gói một Truyện, Chuyển kho (Bảng riêng; `vb/B4-Cai-dat.md`, F7 mục 4, F8 mục 6): chỉ lối vào từ A0 (Thư viện, menu ⋯ của Truyện, Bảng lệnh).
6. **[Đặc tả]** Đổi thứ tự Chương, cảnh có xem trước (Chưa có, F6): A0 **chưa có** kéo thả hay lệnh xếp lại (F5 17/12 sửa lại câu cũ «kéo đã có»); thêm kéo thả và lệnh Lên/Xuống ở Mục lục, trang Quyển, cột Timeline, mở Xem trước tác động của A11 §2 khi đổi số Chương; viết quy tắc bản ghi «từ mốc này» đi theo cảnh hay theo vị trí; một lát cắt.
7. **[Đặc tả]** Xuất Word, EPUB, PDF (Chưa có): chỉ chỗ trong hộp Xuất của B4 màn 6, ghi Cần chốt (17 §7.1 để sau Markdown).
8. **[Luồng]** Xuất cả Truyện hoặc Quyển để đăng, in (Toast, mới 17/12): ⋯ tài liệu › Xuất Markdown… và ⋯ của Truyện, Quyển mở hộp B4 màn 6, chọn sẵn phạm vi.
9. **[Sửa nhỏ]** Menu ⋯ của trang Truyện: dời Xuất, Phục hồi xuống nhóm cuối (F4 17/12: 49 điều khiển).

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Kéo Chương trong mục lục sang Quyển khác là lối nhanh của «Dời»; ghi đường không kéo (menu ⋯ › Dời…).
- Đổi thứ tự bằng kéo: ghi phím thay thế và cách xem trước khi thả.
- Hộp nhiều bước: Enter là bước kế, Esc đóng không ghi; bước cuối mới ghi dữ liệu.

## Chỉ số đích

Dời, Gom, Đổi nhãn: ≤ 3 thao tác từ vùng viết hoặc trang Quyển. Mỗi bước hộp ở mức Thoáng. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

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

Vẽ lại màn B4 (đã chốt, dựng ở P-B26); xuất Word, EPUB, PDF thật. Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
- **Đóng 17/12 (TL, theo lệnh chủ dự án):** Thiết kế nằm ở bảng `T10-Chon-dich-xem-truoc` trên canvas (bản `1797521026-cef4`), bản sao `docs/thiet-ke/bang/T10-Chon-dich-xem-truoc.dc.html` gộp ở PR TL #356. Độ phủ F5 theo bảng «Đối chiếu 7 phiếu T»: N2, đủ 19/19 dòng việc. Chưa ghép vào A0; chờ chủ dự án duyệt ghép (P-T21).
  - Còn lại: Xuất Word, EPUB, PDF mới có đặc tả vị trí, chờ đợt phát hành.
  - PR mẫu #341, #345 đã đóng; thành phần mới đăng ký ở `tra-cuu-thiet-ke.md` §D.
