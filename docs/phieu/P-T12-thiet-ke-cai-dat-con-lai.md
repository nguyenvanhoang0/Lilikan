# P-T12 · Thiết kế trên canvas: Cài đặt còn lại

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N9 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** Nam349256 (tài khoản nào cũng vẽ mẫu; Claude 1 tổng hợp ở P-T21)
- **Cần có trước** —; **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.100 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T12`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.984 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 122–134 | 122–134 | 102 |

## Mục tiêu

Bổ sung các dòng còn thiếu vào danh mục Cài đặt đã có (P10b, dòng thiết lập A1.1) và nối A14; vẽ mới chỉ trang Trợ giúp, giấy phép.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Danh mục cài đặt: `vb/P10b-Danh-muc-cai-dat.md`; Bộ định dạng vai trò: `vb/A14-Bo-dinh-dang-vai-tro.md`
- Dòng thiết lập trong Cài đặt: `vb/A1-1-Nen-tang-chung.md` dòng 82–124
- Chủ đề, ngôn ngữ, phím: `vb/L3-Quy-tac-bo-cuc.md` dòng 95–147
- Chức năng Cài đặt: `16` dòng 183–201; `09` N6 dòng 559–577; thiết lập và giá trị hiệu lực: `17` dòng 124–159
- Mã thiết lập: `docs/phat-trien/sqlite/danh_muc_ma.toml` (tìm `ui.`)

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Sửa nhỏ]** Danh mục cài đặt đầy đủ (Một phần; P10b): thêm các dòng còn thiếu, gồm Giao diện › Chung › Thanh cuộn (Gọn, Hiện khi rê, Ẩn; `ui.scrollbar`, P-B38); ghi kiểu thanh đi theo chủ đề (A1.2 #87, P-B40), không có dòng chọn.
2. **[Luồng]** Bộ định dạng vai trò, Thành phần văn bản (Bảng riêng, Một phần; A14, A1.2 hàng 18): lối vào Cài đặt › Soạn thảo và từ vùng viết.
3. **[Sửa nhỏ]** Sửa danh sách thẻ Wiki, loại cảnh mặc định (Toast): danh sách sửa được trong trang Cài đặt bằng mẫu gắn thẻ A3 F16 (dòng 452–463).
4. **[Sửa nhỏ]** Rút mô tả Cài đặt › Thư viện, › Soạn thảo, › Thanh (Sửa lại, F4).
5. **[Luồng]** Xuất nhật ký cá nhân; lịch sử hoạt động ở chế độ đọc (Toast): hộp xuất và thẻ việc nền của B4.
6. **[Sửa nhỏ]** Phím tắt: danh sách đủ theo tra cứu §A6 trong trang Cài đặt › Phím tắt đã có.
7. **[Vẽ mới]** Trợ giúp ngoại tuyến, danh sách giấy phép (Chưa có): một trang trong Cài đặt, dùng dòng thiết lập và khối thu gọn A1.1.

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Ctrl+, mở Cài đặt › Giao diện (L3 §10). Ô tìm trong Cài đặt nhận focus khi mở bằng phím.
- Đổi thiết lập áp ngay, không có nút Lưu; thiết lập khó đảo ngược mới cần xác nhận.

## Chỉ số đích

Mỗi trang Cài đặt ≤ 1.200 ký tự trên màn 1440 × 900; mọi thiết lập tìm được bằng ô tìm Cài đặt trong ≤ 2 thao tác. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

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
  - Ô 1, 3 tại A0 và F1/F2/F4/F5 gốc: mẫu tĩnh có thay đổi theo neo ở mục 14. TL áp neo và P-T21 đo màn đủ khi ghép A0.
  - Ô 5: không áp dụng kiểm xung đột phím mới vì dùng phím đã có.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Cài đặt › Dữ liệu (B4, P-B26). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke`, 2/2 mục P-T12. Tra phiếu 19–84, tra cứu §A, §B2 Cài đặt, §C1–2 và §D trên main/PR #303. Dùng bảng rời theo §A7.
- **Đoạn đã tra** P10b 8–68, P10 6–31 và HTML 255–300, A1.1 7–41, 82–137, L3 95–147, A14 35–54, A1.2 162, 170–204, A3 452–463, B4 88–125, 204–275, F9 58–75, T2 22–50, T3 8–35, T4 35–45, Trang-thai 7–30, He-thiet-ke 9–24, A10 style/header/mục 1. F1 58–67, F2 16–39 và hàng k7/w11, F4 49–56 và số nhóm Cài đặt. 16 183–201, 09 360–362, 559–577, 17 124–159. Danh mục mã 163–171, 235–270. Đối chiếu bảng thẻ, loại cảnh, gán phím và nhật ký; `loi.toml` 20–37; thông báo giấy phép phông đi cùng app.
- **Mẫu** [Cài đặt còn lại](../thiet-ke/mau/P-T12/cai-dat.html), khuôn A. Neo F1/F2/F4/F5 tại mục 14.
- **Số đo** F4 Trợ giúp hiện có 21 điều khiển/972 ký tự → mẫu Trợ giúp 10/414 lúc vào, tối đa 11/959 trong các ca đo. Phần mẫu nhỏ nhất 30 px, tối đa 4 cỡ chữ. Chromium 1440 × 900 và 1100 px, năm chủ đề và mô phỏng tương phản. Còn đo màn đủ và Telex/VNI trên Windows lúc ghép/dựng.
- **Thành phần mới** Trang Trợ giúp và giấy phép, dùng lại hàng và khối gập A1.1. Đăng ký trước ở #309.
- **Phím mới** Không thêm. Ctrl+, focus ô tìm. Tìm thấy trong 2 thao tác.
- **Cần chốt** Bảng đối chiếu ở mục 15. Các điểm chính gồm mặc định A14, danh sách Wiki/cảnh cho Truyện mới, hợp đồng nhật ký, danh mục giấy phép bản cài và sai khác số mục/trang.
- **Tiêu hao** % hạn mức 5 giờ trước → sau chưa có số từ Codex. 1 phiên.
- **Câu hỏi cho chủ dự án** Giữ 24 mục/trang theo danh mục mã và dùng tên «Kiểm tra» theo A14 khi ghép? Bản đầu sẽ kèm những bài trợ giúp nào và xuất nhật ký theo định dạng nào?
