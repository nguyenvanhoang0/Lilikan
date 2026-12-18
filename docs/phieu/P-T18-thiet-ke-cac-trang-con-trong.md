# P-T18 · Thiết kế trên canvas: Các trang còn trống: Cần xử lý, Ý tưởng, Tiến độ

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N10 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 4) · **Cỡ** L · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** linhLan22 (tài khoản nào cũng nhận và vẽ mẫu HTML tĩnh ở `docs/thiet-ke/mau/`; không cần canvas; Claude 1 chỉnh hợp một lượt cuối ở P-T21)
- **Cần có trước** [P-T11](P-T11-thiet-ke-ghep-a10-bo-cong-cu.md); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.700 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T18`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 229–244 | 229–244 | 669 |

## Mục tiêu

Bốn trang danh sách trên cùng khuôn của Thư viện: Cần xử lý, Ý tưởng, Duyệt nhanh Ý tưởng, Tiến độ và lần đăng. Ý tưởng và Duyệt nhanh vẽ lại từ bản sao cũ M03, M03b (bảng đã gỡ khỏi canvas nhưng còn bản chép trong repo) theo khuôn hiện tại.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Bảng T đã chốt (18/12, bản sao PR #356): `vb/T11-Cong-cu-theo-pham-vi.md`, `vb/T09-Xoa-luu-tru-khoi-phuc.md`: bảng T11 (lối vào mô-đun) và T09 (khuôn trang Lưu trữ có lọc, 24 mục mỗi trang) đã chốt
- Ý tưởng (bản cũ đã gỡ): `vb/M03-Y-tuong.md`, `vb/M03b-Duyet-nhanh.md`
- Khuôn danh sách có lọc: `vb/B1-Thu-vien.md`; chip lọc: `vb/A12-Mau-bo-chon.md` dòng 36–64
- Form Ghi ý nhanh: `vb/A3-Form-thiet-ke-lai.md` dòng 197–220
- Chức năng: `16` dòng 155–169; `09` M1 dòng 578–704, M9 dòng 1177–1211
- Trống, lỗi: `vb/Trang-thai.md` dòng 7–30

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Vẽ mới trên khuôn B1]** Trang Cần xử lý (Toast; khối Cần xử lý đã có ở trang Truyện): trang đầy đủ, nhận mục từ Kiểm tra, Wiki × Timeline, neo lệch (P-T13), cảnh thiếu giờ (P-T17).
2. **[Vẽ mới trên khuôn B1]** Trang Ý tưởng: tag, vòng đời, đích dùng, ưu tiên, hàng đợi (Chưa có, IDEA-03…09); xuất phát từ `vb/M03-Y-tuong.md`.
3. **[Vẽ mới]** Duyệt nhanh Ý tưởng (Chưa có); xuất phát từ `vb/M03b-Duyet-nhanh.md`.
4. **[Luồng]** Ghi ý nhanh cạnh con trỏ (Toast; A3 F04 dòng 197–220).
5. **[Vẽ mới trên khuôn B1]** Tiến độ và lần đăng (Toast; khối Tiến độ đã có ở trang Truyện, Quyển): kho Chương sẵn sàng, nhiều đích, lịch đăng, gỡ và đăng lại (TD-02, TD-03).
6. **[Luồng]** Ghi lần đăng (Toast): form trên mẫu A3, mở từ trang Tiến độ và từ Chương.
7. **[Luồng]** Tìm toàn kho (Một phần, F5 17/12 hạ từ Đã xong): ghép lượt rà chiều 15/12 của B5 vào trang Tìm kiếm của A0 rồi đổi nhãn sang Đã xong.
8. **[Đặc tả]** Gợi ý tên Wiki khi xem ý tưởng: tên đã có hồ sơ tô gạch chấm, bấm mở khung Tài liệu; tên chưa có thì «+ Tạo hồ sơ ‘…’»; không ghi neo (17 §6.9) (F5 17/12).

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Ghi ý nhanh: phím mở ô nổi cạnh con trỏ, Enter lưu, Esc bỏ; không rời vùng viết, không toast khi lưu (chỉ đổi số đếm). Phím mới ghi vào bảng Phím mới.
- Duyệt nhanh: một mục mỗi lần, phím cho Giữ, Bỏ, Để sau; ghi rõ phím và nút tương ứng.
- Mỗi mục Cần xử lý có một việc làm tiếp mở đúng chỗ (không chỉ chữ báo).

## Chỉ số đích

Ghi ý nhanh: 1 phím + gõ + Enter. Mở Cần xử lý ≤ 2 thao tác từ thanh điều hướng. Mỗi trang ở mức Thoáng với 100 mục. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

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
- [x] Chuẩn bị cập nhật F1, F2, F4, F5 trong bảng mẫu; Bàn giao

## Nghiệm thu

- [x] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Ô 1: mục 13 của mẫu ghi các hàng F5 cần đổi khi chỉnh hợp. Tìm toàn kho giữ «Một phần» tới khi lượt rà B5 được ghép vào A0.
  - Ô 3 và 5: đo trong Chromium; Tương phản cao được mô phỏng bằng `forced-colors`. Telex/VNI trên Windows còn để chủ dự án thử.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Trang mô-đun Ý tưởng cạnh bản văn (P-T19). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước thiết kế và 2/2 mục phiếu. Tra `tra-cuu-thiet-ke.md` 9–155, 173–241 và PR #361; `16` 120–125, 155–169, 219–223; `09` 578–695, 1177–1211; `17` §6.1, §6.9. Bảng nguồn (bản chữ): B1 10–25; T09 11–56, 222–249; T11 30–89, 136–173; M03 10–49; M03b 7–24; Main 59–73; A3 197–220; A5 111–137; A11 78–99; A12 36–64; A13 39–44; A16 §3 (lát thiếu giờ); L3 31–44; P10b 57–62; B5 162–182; Trang-thai 7–30; F6 30–43; F1 17–82; F2 16–29 và dòng dữ liệu 999; F4 10–48 và dòng dữ liệu/chủ đề 1026. A10 chỉ xem style cần dùng, header và đầu mục 1. Tra riêng trường trong `review_queue`, `work_progress`, `ideas`, `idea_uses`, `pub_*`, `wiki_suggestion_marks`, danh mục lệnh và chữ lỗi. Không cần đọc A0 vì các bảng rời đủ cho điểm ghép.
- **Mẫu** [Cần xử lý, Ý tưởng và Tiến độ](../thiet-ke/mau/P-T18/can-xu-ly-y-tuong-tien-do.html). Mục 13 chứa hàng cập nhật F1/F2/F4/F5 để ghép ở lượt chỉnh hợp.
- **Số đo trước → sau** (điều khiển/ký tự, 1440 × 900, ca 100 mục): Cần xử lý toast → 17/909; Ý tưởng 35/758 → 25/1.048; Duyệt nhanh chưa có lối A0 → 11/441; Tiến độ toast → 24/1.031. Cần xử lý mở trong 2 thao tác; ghi nhanh 1 phím + gõ + Enter. Đã kiểm ở 1100 px, đích bấm từ 24 px.
- **Thành phần mới** Hàng Cần xử lý có lối về nguồn, thẻ duyệt từng mục, hàng đối chiếu lần đăng với bản đã lưu (đăng ký §D qua PR #363). Tái dùng B1/T09, Button, SelectableList, Tabs, Dropdown, ContextMenu, A3/A11/A12 và trạng thái chuẩn.
- **Phím mới** Đề xuất Ctrl+Shift+I theo F04; trong lượt duyệt giữ G/S/→/A của M03b. Đã đối chiếu §A6 và mô phỏng IME trong Chromium.
- **Cần chốt** Hợp đồng mở/hoàn tác việc nguồn, vòng đời và bộ lọc lưu Ý tưởng, nhãn mặc định V-24, ghi và hoàn tác lần đăng, ứng viên tên Wiki chưa có hồ sơ.
- **Tiêu hao** % hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không có số đo trong phiên Codex này. 1 phiên.
- **Câu hỏi cho chủ dự án** Chủ dự án chốt Ctrl+Shift+I cho Ghi ý nhanh sau khi thử Telex/VNI trên Windows và dùng quy tắc nào cho nhãn gốc bị ẩn khi không có nhãn bật trước trong cùng trục (V-24)?
