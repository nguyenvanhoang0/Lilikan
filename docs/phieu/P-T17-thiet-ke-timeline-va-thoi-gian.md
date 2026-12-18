# P-T17 · Thiết kế trên canvas: Timeline và thời gian

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N6 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 4) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** xong · **Nhận** Nam349256 (mẫu HTML tĩnh); Claude 1 chỉnh hợp ở P-T21
- **Cần có trước** [P-T11](P-T11-thiet-ke-ghep-a10-bo-cong-cu.md); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.700 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T17`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 209–228 | 209–228 | 707 |

## Mục tiêu

Gắn các bảng thời gian đã có (A16 lịch hư cấu, A17 thời gian đặc biệt, form Timeline, Cảnh, Arc của A3) vào menu ⋯ của Timeline trong A0. Vẽ mới chỉ phần du hành thời gian (TL-09).

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Bảng T đã chốt (18/12, bản sao PR #356): `vb/T11-Cong-cu-theo-pham-vi.md`: bảng T11 đã chốt: lối vào Timeline và menu ⋯ theo đó
- Lịch hư cấu: `vb/A16-Lich-hu-cau.md`; thời gian đặc biệt: `vb/A17-Thoi-gian-dac-biet.md`; Wiki × Timeline: `vb/A5-Wiki-x-Timeline.md`
- Form Timeline, Cảnh, Arc: `vb/A3-Form-thiet-ke-lai.md` F07 dòng 266–294, F08 295–312, F09 313–330, F15 436–451
- Bỏ lịch đang dùng: `vb/F8-Ca-du-lieu-con-lai.md` dòng 60–76
- Chức năng: `16` dòng 170–182; `09` M4 dòng 820–923, M5 dòng 924–986, M7 dòng 1015–1078
- Neo và ba trục tự sự: `17` dòng 303–328

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Lịch hư cấu, Sự kiện lặp, sinh nhật, ngày giỗ (Bảng riêng; `vb/A16-Lich-hu-cau.md` 22–290), Thời gian đặc biệt (Bảng riêng; A17), Bỏ một lịch đang dùng (Bảng riêng; F8 mục 4).
2. **[Luồng + Sửa nhỏ]** Tạo Timeline ngoài Truyện (F3): nút + Timeline ở nhóm Timeline của Thư viện mở A3 F07 (dòng 266–294); F07 hiện bắt buộc chọn Truyện, thêm lựa chọn «Độc lập» (F5 17/12).
3. **[Vẽ mới nhỏ]** Tạo, sửa, xóa Arc (Chưa có, F3): F09 (dòng 313–330) chỉ để tạo; vẽ chỗ liệt kê Arc (menu ⋯ của Timeline hoặc lớp Arc trên trục), Sửa mở F09, Xóa mở F24 (F5 17/12).
4. **[Luồng]** Sửa, xóa cảnh (Bảng riêng; A11), Thêm cảnh dự kiến, tạo cảnh từ vùng chọn (Toast; A3 F08 dòng 295–312, F15).
5. **[Luồng]** Sửa, gỡ bản ghi theo mốc (Một phần; A5 Wiki × Timeline).
6. **[Luồng]** Cảnh thiếu giờ vào Việc cần làm (Chưa có, F6): một loại mục trong Cần xử lý (P-T18).
7. **[Vẽ mới]** Nhánh, vòng lặp, tầng thực tại, điểm đi, đến khi du hành (Chưa có, TL-09): đặc tả + lát cắt trên trục đã có, không vẽ lại trục.
8. **[Sửa nhỏ]** Tab Timeline thu bản đồ Chương mặc định (Sửa lại, F4); A16 Bộ lịch về mức Dày, 0 đích nhỏ.
9. **[Luồng]** Đổi lịch giữa chừng: chọn lịch khác ở trang Truyện mở bước ánh xạ của A16 (Bảng riêng, F6) (F5 17/12).
10. **[Sửa nhỏ]** Tab Wiki × Timeline: 66 chấm là 66 nút (F4 17/12: 115 điều khiển); bấm theo hàng hoặc ô Chương, giữ chấm làm hình (F5 17/12).
11. **[Sửa nhỏ]** A16 §3 Gắn thời gian vào cảnh: 2.565 ký tự, chuyển giải thích ra ngoài khung hoặc vào chú thích (F4 17/12) (F5 17/12).

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Trục kéo được hai chiều (AGENTS.md: vùng dạng canvas); ghi bánh xe, Ctrl+bánh xe, kéo nền, và đường bàn phím tương đương.
- Chấm, cảnh trên trục ≥ 24 px vùng bấm; chấm sát nhau gộp (theo N12). Rê hiện tên cảnh, mốc.
- Tạo cảnh từ vùng chọn: ghi phím và mục menu chuột phải trong vùng viết.

## Chỉ số đích

A16 Bộ lịch (F4: 83 điều khiển/màn, 48 đích nhỏ) về mức Dày trở xuống, 0 đích nhỏ. Mở Lịch hư cấu từ Timeline ≤ 2 thao tác. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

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
  - Hàng cập nhật F1, F2, F4, F5 nằm trong mẫu, ghép ở P-T21. Bàn giao đầy đủ của người làm ở nhánh mẫu; TL ghi đoạn đóng 18/12.

## Nghiệm thu

- [ ] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Người làm đã tự đo theo §3 (ghi ở Bàn giao trên nhánh mẫu); đo lại khi ghép vào A0 ở P-T21.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.
  - Chủ dự án chốt hoàn thành ngày 18/12 lúc 09:33 và chọn đóng PR mẫu như Lô 2. Ô này để chủ dự án tick.

## Không làm

Tìm theo mốc (P-T07). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
- **Đóng 18/12 (TL, theo lệnh chủ dự án):** mẫu ở nhánh `lam/P-T17-timeline-va-thoi-gian`, tệp `docs/thiet-ke/mau/P-T17/timeline-va-thoi-gian.html (kèm docs/thiet-ke/dac-ta/P-T17-truc-thoi-gian.md)`; PR #364, #365 đã đóng, mẫu chưa vào main. Claude 1 dùng mẫu này khi chỉnh hợp và ghép A0 ở P-T21. Thành phần mới đăng ký ở `tra-cuu-thiet-ke.md` §D, trỏ nhánh mẫu.
  - Còn lại (Cần chốt và câu hỏi của người làm): Hợp đồng mốc và lịch, quan hệ TL-09, gỡ và sửa bản ghi, bậc và vòng đời Arc, đầu vào Cảnh thiếu giờ. Câu hỏi: mức của sự kiện lặp khi Wiki bật; gỡ bản ghi giữa khoảng thì nối lại hay giữ trống; Arc có mở cho Timeline Độc lập.
