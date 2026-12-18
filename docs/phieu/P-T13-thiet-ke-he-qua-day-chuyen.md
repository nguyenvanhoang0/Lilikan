# P-T13 · Thiết kế trên canvas: Hệ quả dây chuyền và định danh

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N14 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0 (tài khoản nào cũng nhận và vẽ mẫu HTML tĩnh ở `docs/thiet-ke/mau/`; không cần canvas; Claude 1 chỉnh hợp một lượt cuối ở P-T21)
- **Cần có trước** [P-T08](P-T08-thiet-ke-chot-muc-mac-dinh-a0.md), [P-T09](P-T09-thiet-ke-xoa-luu-tru-khoi-phuc.md); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.700 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T13`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 144–156 | 144–156 | 685 |

## Mục tiêu

Đặc tả điều xảy ra với những thứ trỏ vào một mục bị xóa, gộp, dời hay mất, bằng Xem trước tác động (A11) và các ca đã vẽ ở F7, F8. Không có màn mới ngoài lát cắt nội dung.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Bảng T đã chốt (18/12, bản sao PR #356): `vb/T09-Xoa-luu-tru-khoi-phuc.md`: bảng T09 đã chốt (hộp Xóa và hoàn tác, Xóa vĩnh viễn, trang Lưu trữ): dùng lại, không vẽ lại
- Ca dữ liệu chưa thiết kế: `vb/F6-Du-lieu-chua-thiet-ke.md` dòng 17–26
- Xóa Chương, gỡ quan hệ, bỏ lịch: `vb/F8-Ca-du-lieu-con-lai.md` dòng 18–76
- Gộp hồ sơ: `vb/F7-Xoa-Quyen-gop-ho-so.md` dòng 88–152
- Neo văn bản: `17` dòng 303–328; hoàn tác cấu trúc: `17` dòng 289–298
- Xem trước tác động: `vb/A11-Cac-dang-cua-so.md` dòng 78–90; dải chấm xem trước: `vb/A3-Form-thiet-ke-lai.md` dòng 77–121
- Màn sự cố đã dựng: `vb/A19-Khung-cua-so-va-su-co.md`

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Xóa Chương, cảnh kéo theo lượt mệnh đề, bản ghi theo mốc, ghi chú gắn đoạn; Gộp hai hồ sơ trùng; Gỡ quan hệ hai chiều, bỏ lịch (Bảng riêng; `vb/F8-Ca-du-lieu-con-lai.md` 18–76, `vb/F7-Xoa-Quyen-gop-ho-so.md` 88–152).
2. **[Đặc tả + hộp trên mẫu F24]** Xóa hồ sơ Wiki đang được dùng (Chưa có, F6; quy tắc P-T04 #4, KT-03): hộp theo A3 F24 đếm chỗ đang dùng theo loại (liên kết trong chữ, mệnh đề, quan hệ, bản ghi theo mốc) và ghi «n việc sẽ vào Cần xử lý»; Lưu trữ là lựa chọn đầu, Xóa vĩnh viễn chỉ từ trang Lưu trữ (F5 17/12).
3. **[Vẽ mới nhỏ]** Hộp Đổi tên hồ sơ (Chưa có, F6; 17 §6.9): tên mới; ô «Giữ tên cũ làm bí danh»; danh sách n vị trí sẽ thay (chỉ neo đã xác nhận của đúng hồ sơ, hồ sơ trùng tên không bị đụng); hai cách «Sửa tên» (hồi tố) và «Đổi tên từ mốc…»; Hoàn tác trả đúng n vị trí (F5 17/12).
4. **[Luồng]** Neo lệch và đoạn có neo bị xóa (Chưa có, F6): mục trong trang Cần xử lý (P-T18), gắn lại bằng bộ chọn A12.
5. **[Vẽ mới trên khung A19]** Mở lại sau khi tắt đột ngột (Chưa có, F6): A19 (`vb/A19-Khung-cua-so-va-su-co.md`) chỉ có khung sự cố, chưa có khôi phục phiên; vẽ màn khôi phục phiên (tab, vị trí, phần chưa lưu) trên khung đó (F5 17/12).
6. **[Đặc tả, có thể thêm màn]** Hoàn tác thao tác cấu trúc: bao xa, qua phiên (Chưa có, F6): chốt phạm vi theo 17 dòng 289–298; A11 §2 đã ghi «hoàn tác được trong 30 ngày ở Lịch sử cấu trúc» mà trang đó chưa có: nếu giữ hoàn tác qua phiên thì vẽ trang Lịch sử cấu trúc, nếu không thì sửa chữ A11 (F5 17/12).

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

- [x] Cổng `--gate bat-dau`, đọc mục lục bước `thiet-ke` và phiếu; liệt kê thành phần tái dùng; đăng ký thành phần mới ở tra cứu §D
- [x] Vẽ màn và trạng thái
- [x] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [x] Cập nhật F1, F2, F4, F5; Bàn giao

## Nghiệm thu

- [x] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Ô 1, F5 trên canvas gốc: §11 của mẫu có đủ tám hàng N14 để P-T21 ghi nhãn khi ghép. F1/F2 ở §1, §4, §9; F4 ở §11.
  - Ô 5, phím mới: không áp dụng vì dùng phím đã có trong §A6.
  - Ô 3, số đo cả màn F7/F8 và Cần xử lý: các màn đích do bảng nguồn và P-T18 đảm nhiệm. Đã đo phần mới; §11 ghi số đo và ca đo lại khi ghép.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Trang Cần xử lý đầy đủ (P-T18); quy tắc dữ liệu mới (theo 17). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước thiết kế, 2/2 mục phiếu. Tra tra cứu §A–C và §D, PR mở; vb/ F6 17–48, F7 88–152, F8 18–76, T09 112–134/179–202/222–247, A3 77–121/556–583, A11 33–57/78–99, A12 65–74, A19 9–24/64–118/159–165/173–188, A15 9–31/49–67, A16 22–41/47–62, A18 22–51/60–86, B3 25–37, T4 28–34, A1.1 7–41, F1 17–67, F2 16–29, F4 15–48; A10 khối kiểu, đầu trang, mục 1. Tra 17 §3/§5.2/§5.5/§6.1/§6.9, 16 dòng 38–54/88–94, P-T04 KT-03, P-T18 dòng 38/53/57, hợp đồng lỗi và điểm Viết tiếp, tham số giữ lịch sử. Không cần đọc A0.
- **Mẫu** [Hệ quả dây chuyền và định danh](../thiet-ke/mau/P-T13/he-qua-day-chuyen-va-dinh-danh.html). Các hàng F1, F2, F4, F5 và neo sửa chữ A11 nằm trong mẫu để ghép. Dùng lại T09/F24, F7/F8, A11/A12, A19 và điều khiển §A.
- **Số đo trước → sau** tại 1440 × 900: chưa có hộp đúng loại → xóa 10 điều khiển/592 ký tự, đổi tên 11/552 với 30 mục mở nhóm; A19 2d có 1 nút → mở lại tối đa 4/437 ở hai ca đo. Đích ≥ 32 px. Lối mở mới 1–3 thao tác theo mốc ở bảng; các bước chọn theo ngữ cảnh ghi riêng. Đã thử 1100 px, năm chủ đề và mô phỏng Tương phản cao bằng Chromium.
- **Thành phần mới** Hộp Đổi tên hồ sơ và Khối khôi phục phiên, §D [PR #361](https://github.com/nguyenvanhoang0/Lilikan/pull/361). **Phím mới** 0.
- **Cần chốt** Biên nhận tác động và việc theo lượt, hợp đồng thay chữ/hiệu lực bí danh theo mốc, danh sách tab và bộ đệm cứu. Neo mất đoạn chờ tác giả chọn lại, giữ mốc gốc.
- **Tiêu hao** Hạn mức 5 giờ trước → sau không có số đo trong phiên; 1 phiên, ngữ cảnh đỉnh không có số đo.
- **Câu hỏi cho chủ dự án** Hoàn tác cấu trúc một lượt trong phiên và dùng câu thay ở A11 như mẫu, hay cần Lịch sử cấu trúc qua phiên? Gộp độ khớp thấp có cần bước xác nhận riêng ngoài F7?
