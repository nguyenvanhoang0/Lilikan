# P-T21 · Thiết kế trên canvas: Chỉnh hợp các bảng sau mỗi lô

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (một lượt cuối, sau Lô 4) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho · **Nhận** Claude 1 (tài khoản mở được canvas gốc; **chỉ Claude 1 nhận**, tài khoản khác không mở PR cho phiếu này)
- **Cần có trước** [P-T13](P-T13-thiet-ke-he-qua-day-chuyen.md), [P-T14](P-T14-thiet-ke-ghep-wiki-ho-so-goi-y.md), [P-T17](P-T17-thiet-ke-timeline-va-thoi-gian.md), [P-T18](P-T18-thiet-ke-cac-trang-con-trong.md), [P-T19](P-T19-thiet-ke-trang-mo-dun-chua-co-bang.md) (cùng P-T08…P-T12, P-T15, P-T16, P-T20 đã xong; quyết định chủ dự án 18/12 08:15: dời xuống cuối vì Claude 1 sắp hết hạn mức); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**1 mục · khoảng 4.000 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T21`. Chỉ một mục bắt đọc: quy tắc chung (phiếu không thuộc nhóm F5 nào). Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |

## Mục tiêu

Một lượt chỉnh hợp cuối, sau khi mọi phiếu thiết kế của F5 (Lô 2, 3, 4) đã xong: rà chéo mọi bảng T và mẫu HTML tĩnh để một việc một tên, một thành phần một hình, một phím một lệnh; ghép các màn đã chốt vào A0; đo lại F1, F2, F4, F5. Làm một lượt, ghi vào Bàn giao rồi đóng phiếu.

**Quyết định 18/12 (chủ dự án):** Claude 1 sắp hết hạn mức nên không chỉnh hợp sau từng lô nữa. Các phiếu T13, T14, T17, T18, T19 do tài khoản khác vẽ mẫu HTML tĩnh; Claude 1 không vẽ lại từng mẫu thành bảng mà làm một lượt cuối này. Việc còn lại từ Lô 2 đã biết (bảng «Đối chiếu 7 phiếu T», `vb/P-kiem-tra-7-phieu.md`): ghép T10, T11, T12, T15, T16, T20 vào A0; F1, F2, F4, F5 còn trạng thái cũ; A11 và A3 F19 còn dùng `#` cho Chương; phím Delete (T09) và ← → (T20) chưa vào danh mục phím của T12; điều khiển chọn mặc định của trình duyệt trong bảy bảng.

**Đóng Lô 3–4 (18/12 09:33, chủ dự án):** P-T13, T14, T17, T18, T19 đã xong, PR mẫu đã đóng như Lô 2. Nguồn cho lượt này là mẫu HTML trên năm nhánh `lam/P-T13-he-qua-day-chuyen`, `lam/P-T14-ghep-wiki`, `lam/P-T17-timeline-va-thoi-gian`, `lam/P-T18-cac-trang-con-trong`, `lam/P-T19-trang-mo-dun` (đọc bằng `git show origin/<nhánh>:docs/thiet-ke/mau/<mã>/…`); mỗi mẫu có mục hàng cập nhật F1, F2, F4, F5. Câu hỏi còn mở của người làm ghi ở đoạn đóng của từng phiếu. Phiếu hết phụ thuộc; TL chuyển sẵn sàng khi Claude 1 có hạn mức.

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
7. Sửa chữ theo lượt kiểm 14:30 18/12 (TL đã đối chiếu mã và DDL): B5 «Mẫu số là số Chương trong phạm vi sau điều kiện» → «số Chương chưa Lưu trữ trong phạm vi»; khi chỉ lọc Nháp thì không hiện «trên X Chương» (theo P-C18). A12 thêm mẫu Picker vào §3 và ghi đúng ngưỡng của `app/src/lib/ui/overlay/choice.ts` vào §4: từ 4 lựa chọn dùng dropdown, từ 8 có ô lọc, Picker khi có nhóm hoặc chọn nhiều từ 9 mục; §5 sửa các ô Gắn với, Người nói, Chủ thể ở A8, A0, A15 theo đó. A1.2 hàng 18 ghi rằng dữ liệu cho A14 còn thiếu: `format_role_rules` chỉ có `role_code`, `marker`, `style` (chưa có Bật, Nhận diện khi, thang điểm, vai trò tự đặt, nhãn gán tay); TL chốt mô hình trước khi mở phiếu màn A14.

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

- **Đã đọc** (điền khi làm)
