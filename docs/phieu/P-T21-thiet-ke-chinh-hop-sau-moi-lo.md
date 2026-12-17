# P-T21 · Thiết kế trên canvas: Chỉnh hợp các bảng sau mỗi lô

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2–4) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** dang_lam · **Nhận** linhLan22
- **Cần có trước** [P-T08](P-T08-thiet-ke-chot-muc-mac-dinh-a0.md); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**1 mục · khoảng 4.000 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T21`. Chỉ một mục bắt đọc: quy tắc chung (phiếu không thuộc nhóm F5 nào). Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |

## Mục tiêu

Sau mỗi lô, rà chéo các bảng vừa đổi để một việc một tên, một thành phần một hình, một phím một lệnh; đo lại F1, F2, F4, F5. Nhận được sau P-T08; làm một lượt khi mỗi lô (2, 3, 4) có đủ phiếu xong, ghi từng lượt vào Bàn giao; phiếu đóng sau lượt lô 4.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Sơ đồ điều hướng: `vb/F1-So-do-dieu-huong.md`; số thao tác: `vb/F2-Luong-thao-tac.md` dòng 16–29; mật độ: `vb/F4-Mat-do-man-hinh.md` dòng 15–48
- Phím đã có: `vb/L3-Quy-tac-bo-cuc.md` dòng 135–147
- Toàn bộ bảng tra: [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md)

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. Rà tên việc, nhãn nút, câu chữ trùng nghĩa khác chữ giữa các bảng của lô.
2. Rà thành phần: cùng việc mà hai bảng vẽ hai hình thì chọn một, sửa bảng kia.
3. Rà phím: gom mọi bảng Phím mới vào Cài đặt › Phím tắt; không có hai lệnh một phím trong cùng nơi có hiệu lực.
4. Tổng hợp mẫu song song ở §D của tra cứu: so các mẫu cùng tên (hình, số thao tác, mật độ, tương tác), chọn hoặc ghép bản chuẩn, đổi trạng thái «đã chốt» và «tham khảo», sửa màn đang dùng mẫu khác; chủ dự án duyệt lựa chọn.
5. Ghép các màn đã chốt của lô vào A0 bằng các lần sửa nhỏ theo neo chữ (`edit_version`), không mở hay gửi lại cả A0.
6. Đo lại F2 (số thao tác), F4 (mật độ) cho màn đã đổi; cập nhật F1 và trạng thái nhóm ở F5.

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Không vẽ chức năng mới; chỉ sửa cho khớp. Lệch với quyết định đã chốt thì ghi hàng mới ở A1.2.

## Chỉ số đích

Sau mỗi lô: 0 lối vào cụt mới ở F2; không màn Ngợp mới ở F4. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

## Phạm vi sửa

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.1. Riêng phiếu này **được sửa A0**: ghép các màn đã chốt của lô bằng sửa nhỏ theo neo chữ (§8.3).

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
  - Không áp dụng mục 1, 2, 4 của §11.4 (phiếu chỉnh hợp, không vẽ chức năng mới): thay bằng ghi từng lượt rà trong Bàn giao.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Thiết kế màn mới. Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke`, 1/1 mục phiếu. Tra `van-ban/F5-Nhom-viec.md` dòng 20–28 để đối chiếu các lô, dòng 7 của các phiếu P-T10 đến P-T20 để kiểm trạng thái, `tra-cuu-thiet-ke.md` §D dòng 228–234 trên `main` và các PR đăng ký #343–#346. Dùng `main` tại `3b8410b` để kiểm.
- **Lô 2 · 0/4 phiếu xong.** P-T10, P-T11, P-T12 đang `san_sang`, P-T13 đang `cho` trên `main`.
- **Lô 3 · 0/3 phiếu xong.** P-T14 đang `cho`, P-T15 và P-T16 đang `san_sang` trên `main`.
- **Lô 4 · 0/4 phiếu xong.** P-T17, P-T18, P-T19 đang `cho`, P-T20 đang `san_sang` trên `main`.
- **Phần đang dở** Chờ đủ phiếu `xong` theo từng lô. Việc 1–3 (chữ, thành phần, phím) chờ bảng của lô. Việc 4 chờ mẫu đã vẽ ở §D. Việc 5 chờ màn đã chốt để xác định neo A0 cho Claude 1. Việc 6 đo và cập nhật F1/F2/F4/F5 sau lượt ghép.
- **Mẫu, số đo trước → sau** Chưa có lượt chỉnh hợp, nên chưa có mẫu, phiên bản canvas mới hay số đo thay đổi.
- **Thành phần mới, Phím mới, Cần chốt** Chưa phát sinh. P-T21 dùng các bảng nguồn đã có khi rà từng lô.
- **Tiêu hao** 1 phiên. Phiên này không có số liệu % hạn mức 5 giờ trước → sau hoặc số đo ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Chưa có. Lượt đầu bắt đầu khi Lô 2 đủ 4/4 phiếu `xong`.
