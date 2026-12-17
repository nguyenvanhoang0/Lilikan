# P-T10 · Thiết kế trên canvas: Hộp chọn đích, xem trước và xác nhận

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N2 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0 (Codex)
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
- [x] Cập nhật F1, F2, F4, F5; Bàn giao

## Nghiệm thu

- [x] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Mục 1, áp dụng nhãn F5 trên canvas gốc: phần cập nhật F1, F2, F4, F5 nằm ở mục 16 của mẫu HTML để P-T21 ghép.
  - Mục 5, kiểm phím mới: phiếu dùng phím hiện có theo §A6.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Vẽ lại màn B4 (đã chốt, dựng ở P-B26); xuất Word, EPUB, PDF thật. Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke`, 2/2 mục phiếu. Đã tra `tra-cuu-thiet-ke.md` 13–115, 116–228 và §D trên main/PR mở; `vb/` Trang-thai 7–30, 41–52; A1.1 7–41; A1.2 #84; A3 598–602; A11 35–99; B1 10–25, B2 10–40, B3 10–37; B4 19–70, 88–125, 155–275; F1 17–83, F2 16–29 và dữ liệu dòng 999, F4 15–48 và dữ liệu dòng 1026, F6 17–26, 32–35, F7 153–181, F8 90–109; T4 28–45, P10b 57–62. A0 bản chữ 19–51, 178–212 để tìm neo Gom, Nhãn và lối Dời trong Tài liệu còn thiếu ở bảng rời. A10 xem kiểu, đầu trang và mục 1. Đặc tả 09 223–245, 824–850, 1029–1051, 1194; 16 116–154; 17 52–82, 289–298, 567–583, 644–661; danh mục lỗi/lệnh v0 tra các mã và lệnh trong bảng đối chiếu.
- **Mẫu** [Hộp chọn đích, xem trước và xác nhận](../thiet-ke/mau/P-T10/hop-chon-dich.html), đối chiếu bản sao tại `3b8410b`. Mục 16 có phần cập nhật F1, F2, F4, F5 để ghép.
- **Số đo** Dời/Gom mở trong ≤3 thao tác ở vùng viết hoặc Quyển; Nhãn đổi xong trong ≤3. Gom từ Thư viện 4 → 3, Nhãn mở 5 → 4. Bước chọn/xem trước tối đa 6 điều khiển, 283 ký tự; đích ≥24 px ở 1440 và 1100 px. Đo riêng việc dời nhóm cuối menu Truyện 49/1.283 → 49/1.283. Đã thử Chromium và giả lập Tương phản cao; Telex/VNI và Windows thật chờ kiểm khi dựng.
- **Thành phần mới** Dòng số Chương trước → sau, kết quả theo từng tệp trong vùng tải ảnh. Đăng ký riêng ở [#345](https://github.com/nguyenvanhoang0/Lilikan/pull/345); ưu tiên gộp đăng ký trước phiếu thiết kế.
- **Phím mới** Không có.
- **Cần chốt** Hợp đồng xem trước, đổi nhãn, giới hạn và biên nhận ảnh, nhập tệp rời, chuyển kho chủ động. Xem mục 17.
- **Tiêu hao** % hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không hiển thị cho phiên Codex này. 1 phiên.
- **Câu hỏi cho chủ dự án** Chốt tập nhãn và tác vụ chuyển sang Tiến độ, trường hợp mốc cũ chưa rõ kiểu neo, lựa chọn đích cho sao lưu Truyện, và bìa/mục lục/Wiki/ghi chú khi giao định dạng phát hành?
