# Kế hoạch chia lại 11–14/12: G1 hết hạn

- **Tạo lúc** 2026-12-11 08:20 (UTC+07:00)
- **Ảnh hưởng đến** [Trạng thái điều phối](Lilikan-Trang-thai-dieu-phoi.md) (thêm dòng 11/12); [Kế hoạch 10–14/12](Lilikan-Ke-hoach-10-14-12.md) (mục Phân việc đến thứ Hai và Quy tắc TL nháp, mục 1 và 4); [P-B30](../phieu/P-B30-sua-ca-3-and-5-chap-chon-khi-gui-lai-den-cham.md) (phiếu mới). Cập nhật 11/12 10:30: [Nhóm ca biên](Lilikan-Nhom-ca-bien-2026-12-08.md) (bảng hạ tầng thử, ghi chú N7, N8, N9); hai phiếu hạ tầng mới P-A21, P-D05.
- **Bản sửa của** [Kế hoạch 10–14/12, mục Phân việc đến thứ Hai](Lilikan-Ke-hoach-10-14-12.md#phân-việc-đến-thứ-hai)

Mọi phần của kế hoạch 10–14/12 không nêu ở đây giữ nguyên: quyết định mặc định, lời mở cho phiên TL nháp, quy tắc TL nháp (trừ mục 1 và 4 bên dưới).

## Tình hình 11/12

- **G1 (x1) hết hạn.** Còn GPT G2–G5 (x2, tối đa 8 phiên cùng lúc), Claude C1 (còn 20% đến thứ Hai, chỉ chốt và gộp), Claude C2 (100%).
- **Việc mất theo G1:** P-B17 (#127, nháp, dừng ở ca 4) và phiếu sửa bộ thử P-B19.
- **CI `main` đỏ** ở job Giao diện (windows-latest), commit `3481e73`. Đã đọc log: ca `P-B19 3 and 5` đỏ vì `nodeClock.advance` chỉ nhường một lượt `setImmediate`, lượt gửi lại chưa tới lúc đọc nhật ký (`test-sample-ipc.js:133`). Là lỗi bộ thử; phiếu sửa là [P-B30](../phieu/P-B30-sua-ca-3-and-5-chap-chon-khi-gui-lai-den-cham.md).
- **Chưa có** nhánh `lam/TL-nhap-*` nào; phiếu lõi đợt 2 vẫn chưa viết.

- **Chỉ còn một tài khoản Claude hoạt động** (chủ dự án báo 11/12 09:00). Việc sửa và duyệt UI ăn vào hạn mức của tài khoản đó nên chuyển sang chế độ khung tạm, mục dưới.

## Nguyên tắc chia lại

1. **Người làm khác người duyệt** trên mọi PR; người viết nháp không tự làm phiếu mình viết.
2. **Việc chặn nhiều việc khác đi trước:** P-B30 (hết nhiễu CI) và PR tệp dùng chung của G3 (mọi nhóm cần mã, khoảng số migration).
3. **Phiếu nháp ra theo đợt nhỏ** (thay mục 1 của Quy tắc TL nháp): đợt 1 chỉ gồm phiếu trên đường găng (A15, C11, D03) cùng bất biến, bảng ca, dòng MHT của chúng, để gộp và giao sớm; phần còn lại theo đợt 2. Mỗi PR nháp vẫn giữ nhánh `lam/TL-nhap-<chuỗi>`, trạng thái `cho`.
4. **Hai người duyệt PR nháp** (thay mục 4): G2 duyệt chuỗi của G3 và G5; G3 duyệt chuỗi của G4. Không ai duyệt PR nháp của chính mình, và G2 không thành nút một người.

## Phân việc

| Tài khoản | Phiên 1 | Phiên 2 |
|---|---|---|
| **G2** (x2) | Duyệt mã P-B20 (#116) và P-B23 (#128) sau khi G4, G5 sửa xong (phần hình vào [nợ hình](Lilikan-No-hinh.md)), rồi duyệt mã P-B17 (#127) khi G5 chuyển `cho_duyet` | **Làm P-B31** (phông chữ Việt, thay P-B30 đã gộp 11/12; duyệt mã G3 hoặc G5, ai rảnh trước); sau đó duyệt PR nháp của G3, G5 |
| **G3** (x2) | **PR tệp dùng chung tuần 1** (mã, tham số, lệnh, khóa chữ, khoảng số migration cho từng mô-đun): làm trước, đẩy trong 11/12 | Bất biến, bảng ca, dòng MHT cho N1, N4; phiếu A15, D03 (đợt 1), rồi A16, A17 (đợt 2). Duyệt PR nháp của G4 |
| **G4** (x2) | **Sửa #116 (P-B20) theo khung tạm** (một phiên, đầu phiên); bất biến N3; phiếu C11 (đợt 1), rồi C12, C13 | Phiếu D04, A19. Khi A15 `san_sang`: **nhận làm A15** |
| **G5** (x2) | **Làm tiếp P-B17** (#127) theo mặc định ca 4 (thay G1) | **Sửa #128 (P-B23) theo khung tạm** (một phiên, đầu phiên); phiếu khung M01, M03, M04 (số migration ghi dòng **Cần chốt** chờ PR chung của G3); M05–M10 sau khi PR chung gộp |
| **C2** (Claude 100%) | Chốt dữ liệu Wiki linh hoạt thành bảng trường (trước hết 12/12, cho G5); **không làm việc UI**, duyệt [nợ hình](Lilikan-No-hinh.md) theo lô khi còn hạn mức | Duyệt mã P-B30 (L3, nhỏ); thiết kế sao lưu, nhập, xuất, phục hồi (ghi rõ phần đổi dữ liệu cho G3); thiết kế tìm kiếm M06 |
| **C1** (Claude 20%) | Gộp PR khi được bảo gộp, trả lời câu chặn; không viết phiếu | Thứ Hai 14/12: nhận lại điều phối, viết phiếu Wiki 7B, cập nhật trang phiếu |

## Khung tạm cho việc UI (quyết định 11/12 09:17, chủ dự án)

Quy tắc ở [phien-code.md](../quy-trinh/phien-code.md) §1 và [duyet-pr.md](../quy-trinh/duyet-pr.md) §5; sổ [nợ hình](Lilikan-No-hinh.md).

- **#116 (P-B20)**: G4 sửa C3 (`box-sizing: border-box` ở `.card`) và C2 (cắt dòng tên bìa Quyển, giữ tỉ lệ 2:3), mỗi lỗi một ca Playwright đo chạy đỏ trước. Giữ ghim A0 `0773`.
- **#128 (P-B23)**: G5 sửa vị trí nút ở màn chưa vào vỏ (`.frame:not(.aligned) .bar { flex: 1 }`) kèm ca đo vị trí nút Đóng; mã chờ G2 duyệt.
- Hàng nút Chương kiểu Cột lệch canvas (Nên sửa) dồn vào phiếu dọn dẹp, không sửa ở đây.
- Phần việc UI của C2 trong kế hoạch này (sửa B20, B23) bỏ; C2 chỉ giữ việc cần canvas và duyệt nợ hình.
- **Bám cấu trúc thiết kế** (chủ dự án, 11/12 14:40): mọi AI nhận việc UI theo khung tạm, kể cả G4 sửa #116 và G5 sửa #128, dựng cấu trúc giống bản sao thiết kế nhất có thể; quy tắc ở [phien-code.md](../quy-trinh/phien-code.md) §1.
- Phiếu UI/UX mới (B21, B22, và sau đó): có dòng "Khung tạm" thì tài khoản GPT nhận; việc nào cần canvas hiện hành mới giữ cho Claude.

Phiếu nháp gộp và `san_sang` thì tài khoản rảnh nhận ngay, không chờ cuối tuần: A15 do G4 làm, C11 do G3 làm (hai người viết nháp làm phiếu của nhau), duyệt mã chéo tương ứng (G2 duyệt A15, C2 hoặc G5 duyệt C11 theo hạn mức).

## Việc tiên quyết trước phiếu đợt 2 (quyết định 11/12 10:27, chủ dự án)

Chưa có nhánh `lam/TL-nhap-*` hay PR tệp dùng chung nào lúc 10:22, trong khi mọi phiếu đợt 2 cần các việc dưới đây. Làm theo thứ tự bảng; phiếu nào chưa có đủ thì chỉ viết khung và ghi dòng **Cần chốt**, không tự đặt mã, số, tên.

### Chặn trực tiếp

| Việc | Người | Hạn | Điều kiện xong |
|---|---|---|---|
| **PR tệp dùng chung** ([P-T01](../phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md)) | G3 | đẩy 11/12, gộp 12/12 | Mã loại, sự kiện, thiết lập của chuỗi sao lưu, tìm, xuất (`danh_muc_ma.toml`); tham số (`tham_so_mac_dinh.toml`); mã lỗi (`loi.toml`); lệnh (`lenh_nen_v0.toml`); khóa chữ (`vi.json`); khoảng số migration cho từng mô-đun. `kiem_tra.py`, `kiem_hop_dong.py` và `cargo test` (sinh lại kiểu TS) đạt. Từ đó phiếu nháp không thêm mã nào ngoài PR này |
| **Bất biến, bảng ca, dòng MHT cho N1 và N4** ([P-T02](../phieu/P-T02-bat-bien-ca-n1-va-n4.md)) | G3 | PR nháp 12/12, N1 trước | Đặt ở tài liệu sở hữu hành vi (17), mỗi dòng kèm ví dụ số ([Nhóm ca biên](Lilikan-Nhom-ca-bien-2026-12-08.md) mục Việc làm trước) |
| **Bất biến, bảng ca, dòng MHT cho N3** ([P-T03](../phieu/P-T03-bat-bien-ca-n3-unicode-viet.md)) | G4 | PR nháp 12/12 | Bảng ca có cột "đang soạn IME" và một hàng hiển thị dấu chồng (ấ ầ ắ ằ ế ề ố ồ, NFC và NFD) nối với ca đo của P-B31 (phiếu phông chữ Việt, mở 11/12). Câu hỏi cho chủ dự án: có đổi sang NFC khi dán không (hiện giữ nguyên byte theo P-A04) |
| **[P-A21](../phieu/P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md) · Hệ tệp giả lập lỗi** (phiếu hạ tầng mới, làn A, hạng Cơ chế N1, N4) | G3, đợt 1 cùng A15, D03 | PR nháp 12/12 | Khóa, đầy, chậm, chỉ đọc, đường dẫn dài, chỉ cho bộ thử. **Cần có trước** của A16, A17, C13; A15 chỉ cần khi bảng ca N1, N4 có ô dùng nó (G3 quyết khi viết). **Đã chốt 11/12 chiều:** một lớp bọc thao tác tệp chỉ có khi `cfg(test)`, không mở rộng điểm ngắt của [P-A14](../phieu/P-A14-dong-ho-va-diem-ngat-cho-bo-thu-rust.md); phiếu `san_sang` |
| **[P-D05](../phieu/P-D05-bo-chuoi-unicode-mau.md) · Bộ chuỗi Unicode mẫu** (phiếu hạ tầng mới, làn D) | G4, đợt 2, trước C12 | PR nháp 14/12 | NFC/NFD, dấu chồng, ZWJ, khoảng trắng không ngắt, vị trí UTF-16; theo mẫu `bo_dau_mau.json`. **Cần có trước** của C12 và D04 |

Mã phiếu mới là P-A21 và P-D05; không dùng lại P-A20. Hai phiếu thêm vào đợt, không thay phiếu nào. Ba việc tài liệu còn lại là phiếu Hạng TL tiền tố `P-T` (P-T01, P-T02, P-T03, viết 11/12), để G3 và G4 nhận như phiếu thường và có chỗ ghi Bàn giao.

### N7, N8, N9: dòng MHT thay bảng bất biến đầy đủ

Đợt 2 không viết bảng bất biến cho N7, N8, N9. Mỗi nhóm chỉ cần một dòng trong **Miền hỗ trợ** của phiếu chạm tới nó, ghi rõ trong và ngoài miền ở v0, và hành vi khi gặp ngoài miền (báo lỗi, không hỏng dữ liệu). Bảng bất biến đầy đủ của N7 (hiệu năng) làm ở đợt 5. Nội dung dưới đây là đề xuất; người viết phiếu đối chiếu với đặc tả 09, 15, 17 và ghi **Cần chốt** nếu khác.

| Nhóm | Phiếu chạm | Người ghi | Đề xuất dòng MHT |
|---|---|---|---|
| N7 hiệu năng | C11, C13 | G4 | Trong miền: kho cỡ tiểu thuyết theo con số của đặc tả (không tự đặt số). Ngoài miền: kho lớn hơn mức đó và việc đo hiệu năng (đợt 5) |
| N8 nâng phiên bản | A17 | G3 | Trong miền: dựng lại SQLite trống từ bộ tệp cùng phiên bản schema. Ngoài miền: bộ tệp phiên bản cũ hơn hoặc mới hơn; báo không đọc được, không ghi gì |
| N9 nhập tệp ngoài | A18 | G3 | Trong miền: nhập bộ tệp Lilikan đã xuất, có xem trước, nhập lặp không nhân đôi. Ngoài miền: TCVN3, VNI-Windows (phát hiện và báo "tệp dùng bảng mã cũ", không chuyển, theo quyết định mặc định 11/12) và các định dạng nhập khác chưa chốt ở đặc tả |

## Lịch

| Ngày | Việc | Điều kiện để sang bước sau |
|---|---|---|
| Thứ Sáu 11/12 | Gộp PR TL này. G2 làm P-B30; G3 đẩy PR tệp dùng chung; G5 làm P-B17; G2 duyệt #116, #128; C2 chốt dữ liệu Wiki | CI `main` hết đỏ khi P-B30 gộp |
| Thứ Bảy 12/12 | C2 duyệt P-B30 và gộp; gộp PR tệp dùng chung; G3, G4 đẩy PR nháp đợt 1 (A15, C11, D03); C2 giao bảng trường Wiki cho G5 | PR chung gộp |
| Chủ nhật 13/12 | Gộp PR nháp đợt 1, chốt dòng **Cần chốt**; A15 (G4) và C11 (G3) bắt đầu | Phiếu `san_sang` |
| Thứ Hai 14/12 | PR nháp đợt 2 (A16, A17, C12, C13, D04, A19, khung M01, M03, M04); C1 nhận lại điều phối | |
| Thứ Ba 15/12 | **Điểm quyết định:** giữ hay lùi mốc 16/12 theo bảng bên dưới | |

Cuối tuần giả định chủ dự án gộp được; không gộp được thì mỗi bước trượt đúng số ngày không gộp.

## Mốc đợt 2 (đề xuất, chờ chủ dự án xác nhận)

Giữ mốc 16/12 cho nấc 1 và chia phần còn lại của đợt 2 thành hai nấc. Mốc 23/12 và 28/12 giữ nguyên, đánh giá lại ở điểm quyết định 15/12; khung 7A, 7B và bảng trường Wiki chạy song song từ khi PR chung gộp, không chờ nấc 2.

| Nấc | Gồm | Mốc |
|---|---|---|
| 1 | P-B17, P-B20, P-B23, P-B30 gộp; A15, C11 gộp; phiếu 2b, 2c đã `san_sang` | 16/12 |
| 2 | A16, A17, C12, D03, A19, C13 xong (chặng 2b, một phần 2c) | 19/12 |
| 3 | Phần còn lại của 2c, 2d (A18, B24, A20, C14, B25, C15, D04, màn sao lưu và tìm) và nghiệm thu ứng viên beta | 21–22/12 |

Nếu phải cắt, bỏ theo thứ tự: B25 (hoàn thiện editor), D04, 7F, bước 9.

## Đề nghị chủ dự án

1. Gộp PR này trước; sau đó theo thứ tự: PR P-B30, PR tệp dùng chung của G3, PR nháp đợt 1.
2. Cho phép **gộp theo lô** một lần: "gộp mọi PR đã Đạt và CI 5/5 trong danh sách TL gửi". Mỗi lô vẫn chỉ gồm các PR có trong danh sách và gộp bằng `sha` đã duyệt.
3. Sửa quyền ứng dụng Claude trên repo cho tài khoản điều phối (403 khi tạo, gộp PR và bình luận); đóng PR lạc #117.
4. Giữ hoặc đổi 7 quyết định mặc định (có hiệu lực từ 11/12 nếu không đổi).
5. Người kiểm Windows P-B16 và P-B17 (tắt WebView2 Manager giữa lúc gõ, Alt+F4 khi treo, hộp sự cố thật).

## Phiếu ổn định CI (11/12 14:40)

CI `main` đỏ 3 trên 4 lần chạy sau khi P-B30 gộp. Ba phiếu mới, đều `san_sang`, hạng Thường, bằng chứng trước, sửa sau; chưa phân cho tài khoản nào (chủ dự án chọn).

| Phiếu | Ca | Ghi chú |
|---|---|---|
| [P-B32](../phieu/P-B32-on-dinh-ca-3-and-5-lan-hai.md) | `P-B19 3 and 5` đỏ trên Ubuntu | Ưu tiên: chặn mọi PR chạm job Giao diện |
| [P-B33](../phieu/P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md) | `b16_native_close_…saturated` đỏ trên Windows | Nghi chờ 100 ms cố định thay cho điều kiện |
| [P-C16](../phieu/P-C16-on-dinh-ca-tien-trinh-con-c10-tren-windows.md) | Các ca tiến trình con của P-C10 đỏ trên Windows (bốn ca, hai kiểu lỗi) | Nghi trần 10 giây quá hẹp |

Ba phiếu độc lập nhau, làm song song được; không chen vào PR đang mở của P-B17, P-B20, P-B23.
