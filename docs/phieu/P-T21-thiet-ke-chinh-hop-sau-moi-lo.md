# P-T21 · Thiết kế trên canvas: Chỉnh hợp các bảng sau mỗi lô

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Sửa 22/12 15:45: phần chỉnh hợp chính đã xong ở #560; phiếu còn năm việc nhỏ và hai màn thiếu. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (một lượt cuối, sau Lô 4) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** dang_lam · **Nhận** Claude 1 (đang làm mục 1, 2 từ 22/12 17:10; tài khoản mở được canvas gốc; **chỉ Claude 1 nhận**, tài khoản khác không mở PR cho phiếu này)
- **Cần có trước** [P-T13](P-T13-thiet-ke-he-qua-day-chuyen.md), [P-T14](P-T14-thiet-ke-ghep-wiki-ho-so-goi-y.md), [P-T17](P-T17-thiet-ke-timeline-va-thoi-gian.md), [P-T18](P-T18-thiet-ke-cac-trang-con-trong.md), [P-T19](P-T19-thiet-ke-trang-mo-dun-chua-co-bang.md) (cùng P-T08…P-T12, P-T15, P-T16, P-T20 đã xong; quyết định chủ dự án 18/12 08:15: dời xuống cuối vì Claude 1 sắp hết hạn mức); **Mở khóa** P-B49, P-B50 (dự kiến; chờ hai màn ở «Việc còn lại» mục 1, 2). Phiếu dựng khác trỏ thẳng A20–A26, không chờ phiếu này

## Mục lục đọc

**1 mục · khoảng 4.000 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T21`. Chỉ một mục bắt đọc: quy tắc chung (phiếu không thuộc nhóm F5 nào). Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.970 |

## Mục tiêu

Khép lượt chỉnh hợp thiết kế: vẽ hai màn mà lõi đã có nhưng canvas chưa có (Mục tiêu theo kỳ, Thuật ngữ bản dịch), rồi làm nốt năm việc còn lại sau #560. Xong thì ghi Bàn giao và đóng phiếu.

**Đã xong 22/12** ([#560](https://github.com/nguyenvanhoang0/Lilikan/pull/560), canvas `1797928071-7cbb`):

- Bảy bảng T và năm mẫu của P-T13, T14, T17, T18, T19 gộp thành A20–A26; nguồn cho phiếu dựng là các bảng này, không đọc nhánh mẫu nữa.
- A0 có Liền khung, tab Tìm kiếm và Cài đặt, ray không còn ô Mệnh đề; phím mới vào danh mục phím.
- A1.2 thêm #92–#108; F1–F6, F9, A11 trỏ sang A20–A26; tra cứu §D cập nhật.
- Sửa chữ B5 (mẫu số Chương), A12 (Picker và ngưỡng), A1.2 hàng 18 theo lượt kiểm 18/12.

**Quyết định 22/12 (chủ dự án): mục tiêu viết ở bản đầu không có lựa chọn «Chương này».** A1.2 #104 và A26 cho đặt mục tiêu riêng một Chương, nhưng `journey_goals.scope_kind` chỉ nhận `all`, `story`, `volume` và P-M29 dựng theo đó. Bản đầu giữ mặc định cả Truyện; phần còn lại của #104 (tính theo thời điểm gõ, qua nửa đêm, múi giờ máy) giữ nguyên. Không đổi DDL. Cho tới khi canvas sửa, phiếu dựng theo quyết định này.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Sơ đồ điều hướng: `vb/F1-So-do-dieu-huong.md`; số thao tác: `vb/F2-Luong-thao-tac.md` dòng 16–29; mật độ: `vb/F4-Mat-do-man-hinh.md` dòng 15–48
- Phím đã có: `vb/L3-Quy-tac-bo-cuc.md` dòng 135–147
- Toàn bộ bảng tra: [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md)

## Việc còn lại

1. **Đã vẽ 22/12 ở A27.** **Vẽ màn Mục tiêu theo kỳ** (Hành trình viết, A26 §2 và phần đặc tả Hành trình viết). Hợp đồng ở [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md), mục Hợp đồng. Màn phải có:
   - tạo mục tiêu: đo theo chữ, phút, phiên hoặc Chương; kỳ ngày, tuần, tháng; phạm vi mọi Truyện, một Truyện hoặc một Quyển (Quyển chỉ đo được theo Chương); không có kỳ tùy chọn;
   - đổi chỉ tiêu: hiệu lực từ đầu kỳ kế tiếp (mặc định) hoặc từ ngày chọn; chỉ một lần đổi đang chờ;
   - Tạm dừng, Tiếp tục; các trạng thái ngày «Tạm dừng», «Tạm dừng do tắt theo dõi», «Một phần chưa đo», «Chưa có dữ liệu»: không trạng thái nào vẽ như trượt;
   - hai mục tiêu khác kỳ hoặc khác đơn vị hiện tách nhau, luôn ghi kỳ và đơn vị (09 M8 §5).
2. **Đã vẽ 22/12 ở A28.** **Vẽ màn Thuật ngữ bản dịch** (Đối chiếu bản dịch, A26 §2). Hợp đồng ở [P-M30](P-M30-doi-chieu-thuat-ngu-va-goi-ngu-canh.md), mục Hợp đồng. Màn phải có:
   - danh sách thuật ngữ theo cặp ngôn ngữ, lọc theo ba trạng thái: đề xuất, đã duyệt, từ chối; mục mới luôn là đề xuất;
   - thêm, sửa, duyệt, từ chối; gắn hồ sơ Wiki;
   - tên duyệt lệch tên trên Wiki thì hiện cả hai; thiếu tên đích thì hiện tên gốc kèm «chưa có tên đích»; không chép ngược về Wiki.
3. **Đã làm 22/12** (canvas `1797929531-adb1`). Ghép A22 vào A0 (F5 N3) bằng các lần sửa nhỏ theo neo chữ (`edit_version`), không mở hay gửi lại cả A0.
4. Thêm vào B4 các thiết lập mới của #96, #98, #99.
5. Đo mật độ (F4) cho A20–A26 và hai màn mới; F1, F2 thêm hàng cho hai màn mới; F3, F6 thêm các ô ghi ở `vb/P-doi-chieu-F-1812.md`, trừ ô đã có.
6. A8 (dòng 14 và 74 bản chép) và F27 còn ghi ô Mệnh đề ở cột công cụ: đổi theo quyết định 18/12 (＋ tab › Mệnh đề; cảnh báo ở tab Mệnh đề và Cần xử lý, đổi 24/12 theo A1.2 #118).
7. Xem canvas bằng mắt một lượt cho A0 và A20–A26 (#560 chưa làm); sửa thẻ HTML lệch cân ở A1.2.
8. **Đã làm 24/12** (canvas `1798123671-83e7`, A1.2 #118). Bỏ lựa chọn «Chương này» của Mục tiêu viết ở A26, A0 (thanh trạng thái, nếu có) và A1.2 #104 theo quyết định 22/12 ở trên.

Làm mục 1, 2 trước vì chỉ hai mục này chặn phiếu khác. Hai mục có thể đi hai PR riêng; phiếu đóng khi đủ tám mục.

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Chỉ hai màn ở mục 1, 2 là màn mới, và chỉ vẽ điều lõi đã có. Phần khác chỉ sửa cho khớp. Lệch với quyết định đã chốt thì ghi hàng mới ở A1.2.

## Chỉ số đích

0 lối vào cụt mới ở F2; không màn Ngợp mới ở F4. Mục tiêu theo kỳ và Thuật ngữ bản dịch mở được từ Soạn thảo trong tối đa 3 thao tác. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

## Phạm vi sửa

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.1. Riêng phiếu này **được sửa A0**: ghép A22 bằng sửa nhỏ theo neo chữ (§8.3).

## Hợp đồng

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.2.

## Miền hỗ trợ

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.3 (Trong miền và **Ngoài miền:** ghi ở đó).

## Tiến độ

- [x] Chỉnh hợp bảng T và năm mẫu thành A20–A26, chép về repo (#560)
- [x] Cổng `--gate bat-dau`, đọc mục lục bước `thiet-ke` và phiếu; đăng ký hai màn mới ở tra cứu §D (#576)
- [x] Màn Mục tiêu theo kỳ (A27, #571)
- [x] Màn Thuật ngữ bản dịch (A28, #571)
- [ ] Mục 3–8 của Việc còn lại (mục 3 đã làm ở canvas `1797929531-adb1`, xem Bàn giao)
- [ ] Cập nhật F1, F2, F4, F5; chép về repo; Bàn giao

## Nghiệm thu

- [ ] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Mục 1, 2, 4 của §11.4 chỉ áp cho hai màn mới; mục 3–8 của Việc còn lại ghi kết quả từng mục trong Bàn giao.
- [ ] Mỗi trạng thái và lựa chọn liệt kê ở Việc còn lại mục 1, 2 có mặt trên màn hoặc có dòng ghi lý do.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Màn mới ngoài hai màn ở Việc còn lại. Phạm vi mục tiêu theo Chương, đổi DDL. Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** `thiet-ke-man.md` 9–204; P-M29, P-M30 mục Mục tiêu và Hợp đồng; 09 M8 (1081–1213), M10 §4; DDL `m08_journey/0001`, `m10_tr/0001` (`tr_terms`); `lenh_nen_v0.toml` (không có lệnh mục tiêu, thuật ngữ); `vb/A26` mục 2 và §4.
- **Đã xong** #560 (22/12, bản `1797928071-7cbb`). Mục 1, 2 (#571, bản `1797934975-45c6`): A27 Mục tiêu theo kỳ, A28 Thuật ngữ bản dịch theo khuôn bảng A, mỗi bảng có bản thử, Đặc tả màn chín phần, bảng dữ liệu, Nguyên tắc, Lối vào và Luồng ghép vào A0, Bảng tương tác, số đo, ca kiểm. Mục 3 (bản `1797929531-adb1`): ghép A22 vào A0, nhưng **gửi lại cả tệp A0** thay vì sửa theo neo (§8.3); canvas khớp bản giữ trước khi gửi nên không ghi đè sửa đổi nào. A1.2 #109, #110; A1.0 thêm A27, A28; F5 lượt 15. Theo yêu cầu 22/12 tối (bản `1797939879-0320`): mục con Cài đặt (A0, sửa theo neo), Tiến độ và Hành trình viết (A26, A27) thành hàng tab lớn, A1.1 §4 nối ngoại lệ 08/12, A1.2 #111; A1.2 #112 kiểm kê 17 vùng cần thu nhỏ, chưa áp.
- **Lượt 23/12** (bản `1798042426-8033`, theo yêu cầu trực tiếp của chủ dự án, ngoài mục Việc còn lại): A29 Logo Lilikan, logo chính thức thay chữ L ở A0 (sửa theo neo) và 18 bảng; A1.2 #112 phân loại, #113 logo, #114 logo là nút vào Thư viện.
- **Lượt 24/12** (bản `1798123671-83e7`, theo yêu cầu trực tiếp của chủ dự án, cùng mục 8): Kiểm tra trong lúc viết ở A0 (A1.2 #115), quy tắc hai khung phụ (#116, chưa áp A0), bớt 6 bản thử lặp ở A20–A28 (#117), bốn chỗ hai cách làm (#118).
- **Lượt 25/12** (bản `1798169362-92ee`, theo yêu cầu trực tiếp của chủ dự án): hai ô chọn ở hộp Xóa Quyển và Lưu trữ cả Quyển (A20 §1, F7 §1, A1.2 #118); chép A25.
- **Lượt 29/12** (bản `1798520565-0dc5`, theo yêu cầu trực tiếp của chủ dự án): A20–A28 đầy màn hình, bớt trang riêng, Cài đặt của Truyện thành hộp ở A0 (sửa theo neo) (A1.2 #119); hạn chế đổ bóng (A1.2 #120, A1.1); chép A22.
- **Thành phần mới** (§D, #576): thẻ mục tiêu theo kỳ và ô ngày; bảng thuật ngữ theo cặp ngôn ngữ.
- **Phím mới** Không có.
- **Số đo** Mục tiêu 24 điều khiển · ~1.150 ký tự; Thuật ngữ 22 · ~760; các hộp ≤ 9 điều khiển; đều Thoáng (ước trên bản thử).
- **Đã chốt 25/12** (chủ dự án đồng ý 09:36): tạo mục tiêu giữa tuần hay tháng thì kỳ đầu tính theo tỷ lệ số ngày còn lại, như lõi P-M29. Lượt sửa canvas tới bỏ dòng «Cần chốt» này ở A27 mục 7.
- **Cần chốt** Tên lệnh của mục tiêu và thuật ngữ; `done`; bỏ lịch hẹn; sửa thuật ngữ đã duyệt; đưa Từ chối về Đề xuất; trùng tên gốc; nguồn cặp ngôn ngữ (mục 7 của A27, A28).
- **Còn mở** Mục 4–7; hộp hỏi của #116 ở A0; Cần xử lý ở A0 chưa lọc theo Chương; ngưỡng của #115; #112 chờ chốt phạm vi; F9, A10 có hàng nhóm chưa đổi sang tab; F1, F2, F4, F5 cho A27, A28; ghép A27, A28 vào A0; chưa xem canvas bằng mắt.
