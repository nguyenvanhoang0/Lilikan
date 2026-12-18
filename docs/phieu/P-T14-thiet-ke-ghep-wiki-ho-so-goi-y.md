# P-T14 · Thiết kế trên canvas: Ghép Wiki: hồ sơ và gợi ý

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N4 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 3) · **Cỡ** L · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0 (Codex) (tài khoản nào cũng nhận và vẽ mẫu HTML tĩnh ở `docs/thiet-ke/mau/`; không cần canvas; Claude 1 chỉnh hợp một lượt cuối ở P-T21)
- **Cần có trước** [P-T08](P-T08-thiet-ke-chot-muc-mac-dinh-a0.md), [P-T11](P-T11-thiet-ke-ghep-a10-bo-cong-cu.md); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 5.700 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T14`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 159–183 | 159–183 | 1.705 |

## Mục tiêu

Ghép các bảng Wiki đã có (A9 hồ sơ, A15 tạo, A4 biểu tượng, A18 quan hệ, A6 gợi ý, A7 duyệt) vào A0. Hồ sơ mở ở khung Tài liệu hoặc trang Chi tiết Wiki; không vẽ lại bảng nào.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Bảng T đã chốt (18/12, bản sao PR #356): `vb/T11-Cong-cu-theo-pham-vi.md`: bảng T11 đã chốt (bộ công cụ, hàng mô-đun theo phạm vi): lối vào Wiki theo đó
- Soạn hồ sơ: `vb/A15-Soan-Wiki.md`; hồ sơ chi tiết: `vb/A9-Ho-so-Wiki.md`; biểu tượng: `vb/A4-Bo-icon.md` dòng 99–122
- Quan hệ: `vb/A18-Quan-he-Wiki.md`; gợi ý: `vb/A6-Mo-phong-goi-y.md`; duyệt sau Chương: `vb/A7-Duyet-Wiki-sau-chuong.md`
- Form Wiki: `vb/A3-Form-thiet-ke-lai.md` F05 dòng 221–244, F06 245–265, F14 414–435, F17 464–484
- Cửa sổ lớn chọn hồ sơ: `vb/A11-Cac-dang-cua-so.md` dòng 78–99
- Chức năng: `16` dòng 155–169; `09` M2 dòng 705–784, M3 dòng 785–819

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Hồ sơ chi tiết (Một phần; A0 · A9): mở ở khung Tài liệu (L3 §4) và trang Chi tiết Wiki; ghi khi nào mở chỗ nào.
2. **[Luồng]** Tạo hồ sơ (Bảng riêng; A15, A3 F05, F06): từ vùng chọn, từ cửa sổ chọn hồ sơ («+ Tạo hồ sơ ‘…’»), từ trang Wiki.
3. **[Luồng]** Biểu tượng hồ sơ, Quan hệ, gia phả, nơi chốn (Bảng riêng; A4 · **F27** bảng chọn biểu tượng (đổi số từ F24 ngày 17/12; F24 là Xóa và hoàn tác của A3), A18; lối vào Quan hệ theo A1.2 #83).
4. **[Luồng]** Trang Wiki đầy đủ (Một phần): khuôn danh sách của Thư viện (B1) với hồ sơ; chỉ ghi khác biệt.
5. **[Luồng]** Gợi ý từ bản văn (A6), Duyệt Wiki sau Chương (A7) (Bảng riêng): lối vào từ cột công cụ và cuối Chương.
6. **[Luồng]** Hồ sơ tạo, sửa; trường thêm, sửa, xóa; liên kết Wiki đổi đích, bỏ gán (Bảng riêng, F3; A9, A15, A3 F17, A1.2 hàng 9, 11, 12, 20).
7. **[Sửa nhỏ]** A15 và A7 về mức Dày trở xuống, 0 đích nhỏ (F4).
8. Chờ: Duyệt ý tưởng thành hồ sơ (WIKI-05) cần trang Ý tưởng của P-T18; chỉ để chỗ nối.
9. **[Sửa nhỏ]** Chữ theo quyết định 18 mục (P-T04): A15 «Thứ tự mục», A9 §3 «8 nhóm khi đọc», A7 theo A9 (F5 17/12).
10. **[Sửa nhỏ]** A18 thêm họ 17 «Khác» vào bảng họ và bộ lọc, ghi «không suy luận» (F5 17/12).
11. **[Sửa nhỏ]** A9 đổi «Xóa trường» thành «Ẩn trường» (quyết định 12/12, P-T04) (F5 17/12).
12. **[Sửa nhỏ]** A15, A9: Chủ sở hữu, Người đứng đầu, Thành viên hiện từ Quan hệ (chỉ đọc, bấm mở A18), thêm mục Thành viên cho Tổ chức (17 §6.9) (F5 17/12).
13. **[Sửa nhỏ, Đặc tả]** Ứng viên và neo đã xác nhận trong vùng viết: ứng viên gạch chấm, đã xác nhận gạch liền (A9 §5); số xuất hiện chỉ tính neo đã xác nhận; cột Wiki theo thẻ chỉ giữ hồ sơ đã xác nhận (17 §6.9) (F5 17/12).
14. **[Vẽ mới nhỏ]** Quan hệ «Không xác định» giữa hai hồ sơ ở A18 (chọn cặp › Đánh dấu chưa xác định, mặc định ẩn; 17 §6.9) (F5 17/12).
15. **[Vẽ mới nhỏ]** Bước rà cặp đồng hiện cuối A7: mỗi cặp Thêm quan hệ (mở A18) · Chưa xác định · Bỏ qua (17 §6.9) (F5 17/12).
16. **[Vẽ mới nhỏ]** Bộ chọn hồ sơ khi một tên khớp nhiều hồ sơ (Alex #1, Alex #2): danh sách ứng viên kèm số #n, loại, cảnh gần nhất; theo cửa sổ A11 (17 §6.9) (F5 17/12).
17. **[Luồng]** Tách mục thành hồ sơ riêng, Trích dẫn từ hồ sơ khác, Bỏ mục, báo trùng tên (Bảng riêng; A15) (F5 17/12).
18. **[Sửa nhỏ]** Icon ở kiểu xem Chữ T, Lưới; Sắp xếp theo ở danh sách hồ sơ (A1.2 hàng 9, 14; A4) (F5 17/12).

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Chọn hồ sơ dùng cửa sổ lớn của A11 (hàng trăm hồ sơ): ô tìm, phạm vi Cảnh này, Chương này, Cả Truyện, Dùng chung; không kết quả thì «+ Tạo hồ sơ ‘…’».
- Ctrl+K là Liên kết trong vùng viết (A1.2 #83); ghi rõ chỗ tạo hồ sơ từ vùng chọn.
- Thanh công cụ hồ sơ dính trên cùng khi cuộn (A1.2 #44).
- Duyệt sau Chương: mỗi thay đổi một thẻ (F4: A7 68 điều khiển/màn): gom thao tác thẻ để về mức Dày trở xuống.

## Chỉ số đích

Tạo hồ sơ từ vùng viết ≤ 3 thao tác. A15 (F4: 62 điều khiển, 2.242 ký tự, 23 đích nhỏ) và A7 (68, 2.134) về mức Dày trở xuống, 0 đích nhỏ. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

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
  - §11.4.1: Mục 13 của mẫu ghi nội dung cập nhật F1, F2, F4, F5 theo neo; TL áp lên canvas khi ghép và đổi nhãn F5 theo trạng thái ghép thực tế.
  - §11.4.3: Số sau đo trên lát cắt HTML. Đo lại A15/A7 toàn bảng cùng bộ dữ liệu F4 khi áp các neo, vì số trước là phép quy đổi khung cũ và không có mẫu thử toàn bảng có cùng phạm vi.
  - §11.4.5: Không phát sinh phím mới. Đối chiếu §A6, A9 và A11, giữ hành vi Telex/VNI trong ô nhập.

- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Wiki × Timeline (đã có ở A0, N7); Mệnh đề (P-T15). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước và 2/2 mục phiếu. Tra tra-cuu §A1–A7, §B2, §C1, §D và PR #363/#365. `vb/`: A1.1 7–32; A1.2 #44, #83, §4; A1.0 12–16; T11 134–162; T16 61–72, 99–111; L3 45–94; B1 9–25; A3 221–265, 414–435, 464–484; A4 99–122; A6 10–22; A7 17–46, 56–80; A9 19–58, 73–130; A11 78–99; A15 9–160; A18 60–128; Trang-thai 7–30; F1 17–34, 68–83; F2 16–29; F4 17–47. A10 xem style khuôn, header và đầu mục 1. Đặc tả 16 155–169, 09 705–764/785–819, 17 523–541, 30/11 50–68/390–391, P-T04 128–140; DDL Wiki 0001 28–150, 0002 1–47, Quan hệ 0001 235–255; `wiki.v1.toml` 6–36, `loi.toml` 19–38. Dùng bảng rời cho các lối ghép.
- **Mẫu** [HTML ghép Wiki](../thiet-ke/mau/P-T14/ghep-wiki.html). Mục 13 ghi chỗ cập nhật F1/F2/F4/F5. WIKI-05 chỉ chừa điểm nối.
- **Số đo** A15 62/2.157/10 → 10/499/0; A7 68/2.126/0 → 6/376/0 (điều khiển/ký tự/đích nhỏ). Hai vế khác phạm vi: mốc toàn khung F4 và lát cắt HTML 1440 × 900. Cùng ba thẻ A7, đích thường trực 12 → 6. Tạo từ chữ chọn 2–3 thao tác. Kiểm Chromium 1440 × 900, 1100 px, 300 hồ sơ và forced-colors.
- **Thành phần mới** Ba hàng §D qua PR #369 trước khi vẽ: hàng rà cặp, hàng chọn tên trùng, dấu gạch Wiki. **Phím mới** Không.
- **Cần chốt** Dấu chưa xác định và giao dịch/Hoàn tác A7–M3, số #n ổn định, cảnh gần nhất, truy vấn mục dẫn xuất và hợp đồng ghi căn cứ F05.
- **Câu hỏi cho chủ dự án** Xác nhận từ F05/F06 dùng dữ liệu điền sẵn và mở thẳng tab A15? Mẫu để Thành viên trong Cơ cấu và chức vụ để giữ 18 mục lưu.
- **Tiêu hao** % hạn mức 5 giờ trước → sau và ngữ cảnh đỉnh: Codex không có số đo hiển thị. 1 phiên.
