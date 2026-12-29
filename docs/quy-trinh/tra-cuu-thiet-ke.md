# Lilikan · Tra cứu thiết kế: thành phần dùng chung và đặc tả theo màn

- **Tạo lúc** 2026-12-16 16:20 (UTC+07:00)
- **Ảnh hưởng đến** [thiet-ke-man.md](thiet-ke-man.md) §1 (thay danh sách đọc chung bằng tra cứu khi cần), §5 (bảng phím §A6), §8.3 (bảng rời của mục đã ghép A0, §A7); phiếu thiết kế [P-T08](../phieu/P-T08-thiet-ke-chot-muc-mac-dinh-a0.md) đến [P-T21](../phieu/P-T21-thiet-ke-chinh-hop-sau-moi-lo.md) (mục «Tra khi cần»); phiếu dựng làn B về sau dùng cùng bảng.
- **Bản sửa của** Không có.

**Cách dùng:** không đọc trước. Tới bước cần một thứ thì tra đúng dòng ở đây rồi mới đọc đoạn đó. Ví dụ: cần một nút → đọc `He-thiet-ke.md` dòng 25–28 và xem `Button.svelte`; cần hộp chọn hồ sơ → đọc `A11` dòng 78–90 (hàng Cửa sổ lớn). In một đoạn: `sed -n 'a,bp' <tệp>`. Bản chữ bảng ở `docs/thiet-ke/van-ban/` (gọi tắt `vb/`), đặc tả ở `docs/hien-hanh/`. Số dòng theo bản chép 17/12; TL cập nhật khi chép lại canvas.

## A. Thành phần dùng chung

Cột «App» là thành phần đã dựng trong `app/src/lib/ui/` (dùng lại, không vẽ khác). «—» là chưa dựng.

### A1. Nền

| Thứ cần | Bảng · dòng | App |
|---|---|---|
| Khuôn trình bày bảng A (đầu trang, mục đánh số, hộp bản thử) | `bang/A10-Bo-cong-cu.dc.html` (khối `<style>` trong `<helmet>`, `<header>` và mục 1), quy tắc ở [thiet-ke-man.md](thiet-ke-man.md) §8.5 | — |
| Năm nguyên tắc | `vb/He-thiet-ke.md` 8–11 (bản chữ chỉ có tiêu đề: đọc `bang/He-thiet-ke.dc.html`, tìm «Năm nguyên tắc») | — |
| Token màu theo chủ đề | `vb/A1-1-Nen-tang-chung.md` 7–41 | `token/tokens.css` |
| Màu thanh, dải tiêu đề, toast theo chủ đề | `vb/A1-2-Quyet-dinh-va-lo-trinh.md` 209–243 | — (chờ P-B40 gộp: `--color-toast`, `--color-rail-*` mới) |
| Chữ giao diện và vùng viết, cỡ chữ | `vb/He-thiet-ke.md` 14–23 | `token/tokens.css`, `token/fonts.css` |
| Bộ icon và quy tắc icon | `vb/A4-Bo-icon.md` 9–16, 123–163; `vb/A3-Form-thiet-ke-lai.md` 31–76; bảng chọn biểu tượng F27 ở A4 (`vb/A4-Bo-icon.md` 99–122; đổi số từ F24 ngày 17/12, F24 là Xóa và hoàn tác của A3) | — |
| Thanh cuộn | `vb/A0-Trang-tong.md` (tìm «thanh cuộn») | `token/scrollbars.css` (P-B38) |
| Navbar điều hướng | `vb/A1-1-Nen-tang-chung.md` 42–64; `vb/L3-Quy-tac-bo-cuc.md` 8–30 | `app/src/app/Navbar.svelte` |
| Thanh trạng thái | `vb/A1-1-Nen-tang-chung.md` 65–81; `vb/L3-Quy-tac-bo-cuc.md` 31–44 | — |
| Ngưỡng bề rộng, bốn chế độ viết | `vb/He-thiet-ke.md` 50–54 | — |
| Vai trò khung, tab, bố cục trong tab | `vb/L3-Quy-tac-bo-cuc.md` 45–94 | — |
| Phím tắt đã có | §A6 dưới đây (bảng gom) | — |

### A2. Điều khiển

| Thứ cần | Bảng · dòng | App |
|---|---|---|
| Nút | `vb/He-thiet-ke.md` 25–28 | `basic/Button.svelte` |
| Trạng thái lưu (chữ + biểu tượng + màu) | `vb/He-thiet-ke.md` 29–33 | — |
| Thẻ nhỏ mức khả dụng | `vb/He-thiet-ke.md` 34–36 | — |
| Hàng danh sách, điểm mở trực tiếp | `vb/He-thiet-ke.md` 37–40 | `basic/SelectableList.svelte` |
| Trường nhập | `vb/He-thiet-ke.md` 41–44 | `basic/TextField.svelte` |
| Cảnh báo cần quyết định | `vb/He-thiet-ke.md` 45–49 | — |
| Công tắc, hộp kiểm | `vb/A12-Mau-bo-chon.md` 34–35 (P11) | `basic/Switch.svelte`, `basic/Checkbox.svelte` |
| Tab | `vb/L3-Quy-tac-bo-cuc.md` 73–80 | `basic/Tabs.svelte` |
| Điều khiển trong Cài đặt (dòng thiết lập) | `vb/A1-1-Nen-tang-chung.md` 82–124 | — |
| Khối, thẻ thu gọn | `vb/A1-1-Nen-tang-chung.md` 125–138 | — |
| Trống, đang tải, lỗi | `vb/Trang-thai.md` 7–30 | `basic/EmptyState`, `LoadingState`, `ErrorState`, `Spinner` |

### A3. Bộ chọn (A12)

| Thứ cần | Bảng · dòng | App |
|---|---|---|
| Chọn mẫu bằng bốn câu hỏi | `vb/A12-Mau-bo-chon.md` 8–11 | — |
| Chọn một, 2–3 lựa chọn (P1–P5: nút đoạn, thẻ lựa chọn) | `vb/A12-Mau-bo-chon.md` 14–23 | — |
| Chọn một từ 4 lựa chọn trở lên (P6 «Nhãn: giá trị ▾») | `vb/A12-Mau-bo-chon.md` 24–25 | `overlay/Dropdown.svelte` |
| Thanh trượt nấc, ma trận, ô màu, bậc thang phạm vi (P7–P10) | `vb/A12-Mau-bo-chon.md` 26–33 | — |
| Chọn nhiều, bộ lọc (F1–F8: chip đếm, câu lọc, ô tìm có token, bộ lọc đã lưu) | `vb/A12-Mau-bo-chon.md` 36–64 | `overlay/Dropdown.svelte` (chọn nhiều, P-B39) |
| Quy tắc chung bộ chọn | `vb/A12-Mau-bo-chon.md` 65–74 | — |

### A4. Cửa sổ và phản hồi (A11, B4)

| Thứ cần | Bảng · dòng | App |
|---|---|---|
| Chọn dạng cửa sổ theo số mục | `vb/A11-Cac-dang-cua-so.md` 9–22 | — |
| Đặc tả từng dạng: menu, popover có ô lọc, cửa sổ vừa, cửa sổ lớn, Bảng lệnh, hộp xác nhận, xem trước tác động, khung trượt | `vb/A11-Cac-dang-cua-so.md` 78–90 | `overlay/MenuButton`, `MenuList`, `ContextMenu`, `Picker`, `Dialog`, `Floating` |
| Quy tắc chung cửa sổ (focus, Esc, khay đã chọn, màn nhỏ) | `vb/A11-Cac-dang-cua-so.md` 91–99 | `overlay/keyboard.ts` |
| Hộp nhiều bước (chọn, xem lại, kết quả) | `vb/B4-Cai-dat.md` 88–125; `vb/Trang-thai.md` 41–52 | `overlay/Dialog.svelte` |
| Xem trước nhập, quyết định mục trùng | `vb/B4-Cai-dat.md` 161–203 | — |
| Thẻ việc nền (tiến độ, Hủy) | `vb/B4-Cai-dat.md` 231–254 | — |
| Thẻ trạng thái bốn trạng thái | `vb/B4-Cai-dat.md` 71–87 | — |
| Bảng lỗi (mã → câu, việc làm tiếp) | `vb/B4-Cai-dat.md` 255–275 | — |
| Xóa và hoàn tác, Xóa vĩnh viễn | `vb/A3-Form-thiet-ke-lai.md` 556–583 (F24) | — |

### A5. Form (A3)

| Thứ cần | Bảng · dòng |
|---|---|
| Ba tầng của form | `vb/A3-Form-thiet-ke-lai.md` 9–30 |
| Chín mảnh ghép: ô tiêu đề, dòng ngữ cảnh, chip thuộc tính, thẻ icon, dòng «+ Thêm», gõ một dòng, hàng thuộc tính, dải chấm xem trước | `vb/A3-Form-thiet-ke-lai.md` 77–121 |
| Quy tắc nhập liệu | `vb/A3-Form-thiet-ke-lai.md` 603–612 |
| Form mẫu theo việc | F01 Tạo Truyện 140–163 · F02 Thêm Quyển/Chương 164–179 · F03 Tạo nháp 180–196 · F04 Ghi ý nhanh 197–220 · F05 Wiki từ chữ chọn 221–244 · F06 Mục Wiki mới 245–265 · F07 Timeline mới 266–294 · F08 Thêm Cảnh 295–312 · F09 Arc mới 313–330 · F10 Bản dịch mới 331–349 · F11 Ghi chú gắn đoạn 350–366 · F12 Lưu phiên bản 367–386 · F13 Sửa tại chỗ 387–413 · F14 Hồ sơ Wiki 414–435 · F15 Chi tiết Cảnh 436–451 · F16 Gắn thẻ 452–463 · F17 Liên kết khi đang viết 464–484 · F18 Sửa hàng loạt 485–505 · F19 Mở nhanh, Bảng lệnh 506–510 · F23 Nhập, Phục hồi 531–555 · F25 Mục tiêu viết 584–597 · F26 Ảnh và bìa 598–602 · F27 Bảng chọn biểu tượng nằm ở A4, không ở A3 (`vb/A4-Bo-icon.md` 99–122) |

### A6. Phím đã dùng (gom 16/12)

Phím mới không được trùng hàng nào dưới đây trong cùng nơi có hiệu lực. Nguồn: L3 §10 (`vb/L3-Quy-tac-bo-cuc.md` 135–147), T4 §4 (`vb/T4-Quy-tac-cot-cong-cu.md` 35–45), P10b §3 (`vb/P10b-Danh-muc-cai-dat.md` 57–62), He-thiet-ke 55–56, A11 (`vb/A11-Cac-dang-cua-so.md` 77, 89), A1.2 #11, #17, #83 và phím ghi trong `bang/A0-Trang-tong.dc.html`.

| Nhóm | Phím |
|---|---|
| Tab và khung | Ctrl+T, Ctrl+W, Ctrl+Tab, Ctrl+1…9, Ctrl+\, Ctrl+Shift+M, Ctrl+Shift+E, F6, Shift+F6, Ctrl+] (khung trượt, A11) |
| Mở, tìm, lệnh | Ctrl+P (Mở nhanh), Ctrl+Shift+P (Bảng lệnh), Ctrl+F (tìm trong Chương), Ctrl+H (tìm và thay), Ctrl+Shift+F (tìm toàn kho), Ctrl+, (Cài đặt) |
| Viết, định dạng | Ctrl+B, Ctrl+I, Ctrl+U, Ctrl+K (Liên kết), Ctrl+S, Ctrl+Z, Ctrl+Y, Ctrl+X, Ctrl+Shift+7, Ctrl+Shift+8, Ctrl+Shift+K, Ctrl+Shift+O, F11 (chế độ viết) |
| Tạo | Ctrl+N, Ctrl+Shift+N (A0). Ctrl+Alt+N **đã bỏ** (chủ dự án chốt 17/12: trùng AltGr theo P10b §3); không dùng lại cho lệnh khác |
| Bảng công cụ | Ctrl+Shift+L (thu, giãn), ↑↓ trên ray, Enter, Esc |
| Truy cập menu (A0) | Alt+C, Alt+F, Alt+I, Alt+W, Alt+← |
| Không gán | Esc, Enter, mũi tên khi bộ gõ đang ghép chữ; Ctrl+Space, Alt+Shift (đổi bộ gõ); Ctrl+Alt+… (AltGr) |

Ý nghĩa từng phím trong A0 tra bằng `grep -n "Ctrl+H" docs/thiet-ke/bang/A0-Trang-tong.dc.html`. Phím mới đã chốt ở một phiếu thì TL thêm vào bảng này khi chép canvas.

### A7. Mục đã ghép vào A0 → bảng rời đọc trước

Đọc bảng rời trước; chỉ đọc A0 (theo dòng ở §C1) khi cột «Khi nào phải đọc A0» đúng ([thiet-ke-man.md](thiet-ke-man.md) §8.3). Nguồn: A1.2 §4 «Thứ tự ghép» (`vb/A1-2-Quyet-dinh-va-lo-trinh.md` 173–208).

| Mục trong A0 | Bảng rời đọc trước | Khi nào phải đọc A0 |
|---|---|---|
| Khung, navbar, thanh trạng thái, Cài đặt | `vb/A1-1-Nen-tang-chung.md`, `vb/L1-Vo-tuy-chinh.md`, `vb/P10-Cai-dat.md`, `vb/P10b-Danh-muc-cai-dat.md`, `vb/Main.md`; dải cửa sổ `vb/A19-Khung-cua-so-va-su-co.md` | Màu thanh theo chủ đề mới (A1.2 #87) chỉ áp ở A0 |
| Thư viện | `vb/B1-Thu-vien.md` | Logic bấm thử (B1 là trang tĩnh tách từ A0) |
| Trang Truyện, trang Quyển | `vb/B2-Chi-tiet-truyen.md`, `vb/B3-Chi-tiet-quyen.md` | Logic bấm thử, các toast còn lại |
| Soạn thảo: thanh định dạng, Thêm, thanh nổi, Tìm–thay, ray | `vb/T1-Bo-cong-cu.md`, `vb/T2-Quy-tac-bo-cong-cu.md`, `vb/T3-Cot-cong-cu.md`, `vb/T4-Quy-tac-cot-cong-cu.md` | **Có**: N7 (16/12) đổi hàng tab, menu Thêm, Tìm–thay, chế độ Đơn giản chỉ ở A0; đọc kèm `vb/F5-Nhom-viec.md` 54–67 trước |
| Tab, bố cục, khung Chính / Phụ / Tài liệu | `vb/L2-Studio-nhieu-tab.md`, `vb/L3-Quy-tac-bo-cuc.md` 45–94 | Tab nhiều khung đóng cột mặc định (N7) |
| Timeline trong Thư viện, tab toàn không gian | — (bảng M05 đã gỡ) | **Có**: đọc đoạn Timeline của A0 |
| Cột công cụ, hộp Công cụ nâng cao | `vb/T3-Cot-cong-cu.md`, `vb/T4-Quy-tac-cot-cong-cu.md`, `vb/A10-Bo-cong-cu.md` | Trang Công cụ và kiểm tra (thay hộp Công cụ nâng cao, ghép A22 22/12): `vb/A0-Trang-tong.md` 5–11, `vb/A22-Cong-cu-va-Cai-dat.md` §1 |
| Bộ icon gắn mục | `vb/A4-Bo-icon.md` | — |
| Wiki × Timeline | `vb/A5-Wiki-x-Timeline.md` | Menu Hiển thị gom Góc nhìn, Cột (N7) |
| Hồ sơ Wiki chi tiết | `vb/A9-Ho-so-Wiki.md` | — |
| Mệnh đề (tab) | `vb/A8-Menh-de.md` | Chọn theo hàng (N7) |
| Tìm kiếm | `vb/B5-Tim-toan-kho.md` | Lượt rà chiều 15/12 chưa ghép vào A0: theo B5 khi khác |
| Trạng thái khó | `vb/Trang-thai.md` | — |

## B. Đặc tả chức năng theo màn

`16` = `hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md`, `09` = `hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md`, `17` = `hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md`.

### B1. Điều hướng chung

| Thứ cần | Tệp · dòng |
|---|---|
| Danh mục trang lớn | `16` 7–35 |
| Luồng từ khởi động vào vùng viết | `16` 38–54 |
| Điểm vào theo phạm vi | `16` 55–82 |
| Quy tắc mở và quay lại | `16` 83–95 |
| Luồng vận hành dễ nhầm | `16` 232–243 |
| Sơ đồ điều hướng hiện tại, điểm nghẽn (sơ đồ sinh khi chạy: dữ liệu ở `bang/F1-So-do-dieu-huong.dc.html`) | `vb/F1-So-do-dieu-huong.md` 17–67, 68–83 |
| Số thao tác từng chức năng | `vb/F2-Luong-thao-tac.md` 16–29 (bảng sinh khi chạy: dữ liệu ở `bang/F2-Luong-thao-tac.dc.html`) |
| Mật độ từng màn | `vb/F4-Mat-do-man-hinh.md` 15–48 (bảng 44 màn của A0 sinh khi chạy, bản chữ chỉ có hàng tiêu đề: đọc `bang/F4-Mat-do-man-hinh.dc.html`, tìm `const DATA`) |

### B2. Theo trang

| Màn | Chức năng (16) | Mô-đun (09) | Lưu trữ (17) | Bảng nguồn |
|---|---|---|---|---|
| Thư viện | 100–115 | N2 202–334 | §2.3 52–71 | `vb/B1-Thu-vien.md` |
| Chi tiết Truyện, Quyển | 116–132 | N2 223–245 | §2.4 72–82 | `vb/B2-…`, `vb/B3-…` |
| Soạn thảo | 133–154 | N3 335–442 | §5.2 239–262 | `vb/A0-Trang-tong.md`, `vb/L2-Studio-nhieu-tab.md` |
| Ý tưởng | 155–169 | M1 578–704 | §2.4 72–82 | `vb/M03-Y-tuong.md`, `vb/M03b-Duyet-nhanh.md` |
| Wiki | 155–169 | M2 705–784 | — | `vb/A9`, `vb/A15`, `vb/A6`, `vb/A7` |
| Quan hệ | — | M3 785–819 | — | `vb/A18-Quan-he-Wiki.md` |
| Timeline | 170–182 | M4 820–923 | §6.1 303–328 | `vb/A5-Wiki-x-Timeline.md` |
| Lịch, thời gian thế giới | 170–182 | M5 924–986 | — | `vb/A16`, `vb/A17` |
| Mệnh đề | — | M6 987–1014 | — | `vb/A8-Menh-de.md` |
| Dữ kiện theo mốc | — | M7 1015–1078 | — | `vb/A5-Wiki-x-Timeline.md` |
| Tìm kiếm | 170–182 | N5 463–558 | §6.2 329–349 | `vb/B5-Tim-toan-kho.md` |
| Phiên bản, nhánh | — | N4 443–462 | §5.3 263–281 | `vb/A13-Phien-ban-va-luong-mo.md` |
| Hành trình viết | 183–201 | M8 1079–1176 | §6.6 405–464 | `vb/M08-Hanh-trinh-viet.md` |
| Tiến độ và đăng kỳ | — | M9 1177–1211 | — | — |
| Đối chiếu bản dịch | 202–213 | M10 1212–1321 | — | `vb/M07-Ngon-ngu-doi-chieu.md` |
| Cài đặt | 183–201 | N6 559–577 | §4.1 124–159 | `vb/P10b-Danh-muc-cai-dat.md`, `vb/B4-Cai-dat.md` |
| Bộ công cụ, mức | — | Danh mục mô-đun 69–124 | §4.2–4.4 160–218 | `vb/A10-Bo-cong-cu.md`, `vb/T2-Quy-tac-bo-cong-cu.md` |

### B3. Quy tắc dữ liệu hay gặp khi vẽ

| Câu hỏi | Tệp · dòng |
|---|---|
| Xóa, Lưu trữ, ranh giới mô-đun | `17` 83–119 |
| Lịch sử lệnh cấu trúc, hoàn tác | `17` 289–298 |
| Neo văn bản, đoạn có neo bị xóa | `17` 303–328 |
| Đổi mức an toàn | `17` 211–218 |
| Tạo hoặc mở lại mục trống | `17` 549–564 |
| Nhập, sao chép, gói | `17` 644–661 |
| Ca xóa Quyển, gộp hồ sơ, chuyển kho | `vb/F7-Xoa-Quyen-gop-ho-so.md` 9–87, 88–152, 153–181 |
| Ca xóa Chương, gỡ quan hệ, bỏ lịch, đổi tên thẻ, nhập .docx | `vb/F8-Ca-du-lieu-con-lai.md` 18–38, 39–59, 60–76, 77–89, 90–109 |
| Ô CRUD còn thiếu | `vb/F3-Ma-tran-CRUD.md` 21–35 |
| Ca dữ liệu chưa thiết kế | `vb/F6-Du-lieu-chua-thiet-ke.md` 17–26 |


## C. Mục lục bảng nguồn và mô-đun

### C1. Bảng nguồn

Mỗi bảng một dòng: tên mục và dòng (theo bản chép hiện tại). Đọc đúng mục cần, không mở cả bảng.

| Bảng | Mục · dòng |
|---|---|
| `vb/A0-Trang-tong.md` (404 dòng) | trang phủ Công cụ và kiểm tra 5–11 · Cài đặt của Truyện 13–24 · Thư viện 25–118 (Truyện 37–118, Lưu trữ 70–88, hộp «Bến đợi» 83) · Tìm kiếm 119–132 · vùng viết: tiêu đề, thanh tab, thanh định dạng, tìm và thay 133–157 · tab Wiki × Timeline, Mệnh đề 158–202 · tab Timeline 203–222 · khung, cột công cụ 223–290 (Thứ tự trên ray 277, Chưa thiết kế, chưa ghép 282) · Chưa có tài liệu đang mở 291–294 · Cài đặt 295–302 · trang viết «Cầu Bến Gió» 303–342 · hộp thoại ghép A22 (xem trước công cụ, Bộ danh sách, Gói đặc thù, Thống kê sử dụng, Cài đặt của Truyện) 343–390 · hộp Gán phím 391–397 · Xóa lịch sử hoạt động? 398–400 · Tạo gói chẩn đoán 401–404 |
| `vb/A5-Wiki-x-Timeline.md` (161 dòng) | Wiki × Timeline 10–49 · 1 · Trang này trả lời câu hỏi gì 50–57 · 2 · Bố cục trang 58–64 · 3 · Góc nhìn: sự thật khác điều người ta biết 65–86 · 4 · Từ dữ liệu đặc tả đến ký hiệu 87–102 · 5 · Theo cấu hình mô-đun 103–113 · 6 · Thao tác và quy tắc 114–140 · 7 · Ca nghiệm thu dùng dữ liệu mẫu 141–153 · 8 · Đề xuất bổ sung đặc tả 154–161 |
| `vb/A6-Mo-phong-goi-y.md` (75 dòng) | 1 · Chạy luồng theo từng Chương 10–22 · 3 · Số liệu cần nhập 23–62 · 4 · Điều cần đo khi thử với tác giả thật 63–75 |
| `vb/A7-Duyet-Wiki-sau-chuong.md` (80 dòng) | 1 · Duyệt Wiki sau Chương 20 17–46 · 2 · Hồ sơ tại Chương N (bản rút gọn trong luồng duyệt) · Dữ kiện theo  47–55 · 3 · Quy tắc của luồng 56–80 |
| `vb/A8-Menh-de.md` (148 dòng) | 1 · Bảng mệnh đề của ví dụ 22–41 · 2 · Danh sách mệnh đề 42–75 · 3 · Điểm kết thúc của mệnh đề 76–84 · 4 · Thêm mệnh đề 85–122 · 5 · Tạo mệnh đề khi không biết đặt câu hỏi 123–132 · 6 · Cùng một ý viết theo nhiều cách 133–141 · 7 · Luật cố định 142–143 · 8 · Số thao tác so với ghi vào từng hồ sơ 144–148 |
| `vb/A9-Ho-so-Wiki.md` (130 dòng) | 1 · Trang hồ sơ đầy đủ 19–58 · 6 · Số thao tác: Cổ điển và Hiện đại 59–72 · 2 · Hồ sơ trong khung tài liệu 73–76 · 3 · Mục lớn theo loại hồ sơ 77–92 · 4 · Mục nhỏ tự tạo 93–105 · 5 · Quy tắc của trang hồ sơ 106–130 |
| `vb/A10-Bo-cong-cu.md` (63 dòng) | 1 · Trang chọn bộ công cụ 10–33 · 2 · Gói nào thêm công cụ nào 34–39 · 3 · Nguyên tắc 40–51 · 4 · Lối vào trang và số thao tác 52–63 |
| `vb/A13-Phien-ban-va-luong-mo.md` (157 dòng) | 1 · Sáu khái niệm 9–28 · 2 · Bản đồ phiên bản của một Chương 29–39 · 3 · Đã đăng ở đâu 40–45 · 4 · Cập nhật bản dịch: hai cách 46–52 · 5 · Nhánh truyện 53–103 · 6 · Luồng mở: bấm vào đâu, mở bản nào 104–108 · 7 · Sáu thao tác và điều xảy ra sau đó 109–113 · 8 · Phiên bản, nhánh hiện ở đâu 114–139 · 9 · Quy tắc 140–155 · 10 · Ca kiểm 156–157 |
| `vb/A14-Bo-dinh-dang-vai-tro.md` (54 dòng) | 1 · Chọn bộ có sẵn 8–9 · 2 · Ký hiệu và vai trò 10–12 · 3 · Ngoặc kép: câu hoàn chỉnh hay chỉ trong câu 13–24 · 4 · Xem trước và tỉ lệ 25–30 · 5 · Vai trò tự đặt 31–34 · 6 · Quy tắc chồng, phạm vi và nơi đặt 35–54 |
| `vb/A15-Soan-Wiki.md` (160 dòng) | 1 · Tạo hồ sơ Wiki 9–41 · 2 · Soạn hồ sơ 42–125 · 3 · Quy tắc 126–145 · 4 · Dữ liệu 146–160 |
| `vb/A16-Lich-hu-cau.md` (300 dòng) | 1 · Bộ lịch của truyện 22–46 · 2 · Tạo và sửa lịch 47–191 · 3 · Gắn thời gian vào cảnh 192–234 · 4 · Timeline theo thời gian thế giới 235–253 · 5 · Sự kiện lặp: Wiki × lịch · khi Wiki bật 254–289 · 6 · Trình kiểm tra 290–290 · 7 · Nền móng và ánh xạ 291–298 · 8 · Lược đồ dữ liệu 299–300 |
| `vb/A17-Thoi-gian-dac-biet.md` (70 dòng) | 1 · Ba trường hợp 22–25 · 2 · Các lịch trên trục thời gian thế giới 26–50 · 3 · Timeline theo thời gian thế giới và Wiki 51–69 · 4 · Trình kiểm tra 70–70 |
| `vb/A18-Quan-he-Wiki.md` (148 dòng) | 1 · Hai mức: Cơ bản và Nâng cao 22–59 · 2 · Sơ đồ 60–115 · 3 · Danh mục họ quan hệ 116–122 · 4 · Suy ra và gợi ý Nâng cao 123–127 · 5 · Kiểm tra 128–129 · 6 · Tham khảo và nguyên tắc 130–148 |
| `vb/A19-Khung-cua-so-va-su-co.md` (188 dòng) | Khung cửa sổ riêng 9–63 · P-B16 · Giao diện sập không làm kẹt cửa sổ 64–118 · P-B17 · Mở Lilikan lần hai 119–146 · Màn Chưa mở kho 147–172 · Tham số, chữ và quyết định cần chốt 173–188 |
| `vb/A20-Luu-tru-xoa-khoi-phuc.md` (431 dòng) | 1 · Lưu trữ, xóa và khôi phục 9–89 · 2 · Hồ sơ đang dùng: đổi tên, gộp, lưu trữ, xóa vĩnh viễn 90–141 · 3 · Neo cần gắn lại 142–148 · 4 · Mở lại sau khi tắt đột ngột 149–181 · 5 · Hoàn tác thao tác cấu trúc 182–227 · 6 · Xóa vai trò tự đặt; Arc và bản ghi theo mốc 228–271 · 7 · Bảng và đặc tả 272–337 · 8 · Nguyên tắc 338–347 · 9 · Lối vào và số thao tác 348–377 · 10 · Bảng tương tác 378–393 · 11 · Ca kiểm và phần còn chờ chốt 394–431 |
| `vb/A21-Cau-truc-Truyen.md` (286 dòng) | 1 · Trang Quyển: nhãn, dời, thứ tự kể và ảnh bìa 9–67 · 2 · Trang Truyện: gom Chương ngoài Quyển và lệnh dữ liệu 68–109 · 3 · Bản thảo: đưa vào Truyện và tạo Chương 110–139 · 4 · Kho ảnh và dùng ảnh làm bìa 140–160 · 5 · Bảng và đặc tả 161–212 · 6 · Nguyên tắc 213–222 · 7 · Lối vào và số thao tác 223–248 · 8 · Bảng tương tác 249–262 · 9 · Ca kiểm và phần còn chờ chốt 263–286 |
| `vb/A22-Cong-cu-va-Cai-dat.md` (426 dòng) | 1 · Công cụ và kiểm tra: một danh sách cho mọi lối vào 9–48 · 2 · Cài đặt › Soạn thảo và Mặc định cho Truyện mới 49–223 · 3 · Cài đặt của Truyện: bộ danh sách và vai trò 224–289 · 4 · Bảng và đặc tả 290–335 · 5 · Nguyên tắc 336–345 · 6 · Lối vào và số thao tác 346–380 · 7 · Bảng tương tác 381–399 · 8 · Ca kiểm và phần còn chờ chốt 400–426 |
| `vb/A23-Wiki-va-Menh-de.md` (271 dòng) | 1 · Neo trong bản văn và Duyệt Wiki 9–48 · 2 · Quan hệ chưa xác định và rà cặp đồng hiện 49–56 · 3 · Soạn hồ sơ: mật độ, mục, trường và tên trùng 57–106 · 4 · Tab Mệnh đề và cảnh báo xung đột 107–113 · 5 · Bảng và đặc tả 114–193 · 6 · Nguyên tắc 194–203 · 7 · Lối vào và số thao tác 204–232 · 8 · Bảng tương tác 233–247 · 9 · Ca kiểm và phần còn chờ chốt 248–271 |
| `vb/A24-Lenh-cua-so-phien-ban.md` (293 dòng) | 1 · Bảng lệnh và Mở nhanh 9–27 · 2 · Cột Phiên bản, so sánh và nhánh 28–65 · 3 · Khung Phụ, cửa sổ lớn, tên tab và menu rút gọn 66–112 · 4 · Bản đồ phiên bản 113–120 · 5 · Viết tiếp theo điểm cục bộ 121–143 · 6 · Bảng và đặc tả 144–204 · 7 · Nguyên tắc 205–214 · 8 · Lối vào và số thao tác 215–247 · 9 · Bảng tương tác 248–263 · 10 · Ca kiểm và phần còn chờ chốt 264–293 |
| `vb/A25-Timeline-va-thoi-gian.md` (302 dòng) | 1 · Tab Timeline, Bộ lịch và Arc 9–82 · 2 · Cảnh ở nơi đang viết và cảnh thiếu giờ 83–116 · 3 · Timeline độc lập và đổi lịch từ trang Truyện 117–145 · 4 · Wiki × Timeline và bản ghi tại mốc 146–152 · 5 · Nhánh, lượt lặp, tầng thực tại và du hành 153–167 · 6 · Bảng và đặc tả 168–224 · 7 · Nguyên tắc 225–234 · 8 · Lối vào và số thao tác 235–262 · 9 · Bảng tương tác 263–276 · 10 · Ca kiểm và phần còn chờ chốt 277–302 |
| `vb/A26-Theo-doi-quanh-Truyen.md` (475 dòng) | 1 · Trang Truyện: Cần xử lý, Ý tưởng và Tiến độ 9–156 · 2 · Soạn thảo: công cụ quanh vùng viết 157–273 · 3 · Đưa việc về Cần xử lý 274–280 · 4 · Bảng và đặc tả 281–371 · 5 · Nguyên tắc 372–381 · 6 · Lối vào và số thao tác 382–414 · 7 · Bảng tương tác 415–430 · 8 · Số đo, ca kiểm và phần còn chờ chốt 431–475 |
| `vb/A27-Muc-tieu-theo-ky.md` (207 dòng) | 1 · Mục tiêu trong Hành trình viết 9–57 · 2 · Ô ngày và cách đo 58–80 · 3 · Đặc tả màn 81–118 · 4 · Nguyên tắc 119–128 · 5 · Lối vào và số thao tác 129–151 · 6 · Bảng tương tác 152–174 · 7 · Số đo, ca kiểm và phần còn chờ chốt 175–207 |
| `vb/A28-Thuat-ngu-ban-dich.md` (188 dòng) | 1 · Thuật ngữ bản dịch 9–46 · 2 · Trạng thái và tên 47–67 · 3 · Đặc tả màn 68–102 · 4 · Nguyên tắc 103–112 · 5 · Lối vào và số thao tác 113–135 · 6 · Bảng tương tác 136–154 · 7 · Số đo, ca kiểm và phần còn chờ chốt 155–188 |
| `vb/A29-Logo-Lilikan.md` (64 dòng) | 1 · Bản chính thức (bản đủ, bản nhỏ, khoảng trống, màu, nút Thư viện) 9–22 · 2 · Mười hai mẫu đã xem 23–24 · 3 · Xem thử mẫu đang chọn 25–42 · 4 · So sánh 43–60 · 5 · Cần chốt 61–64 |
| `vb/B1-Thu-vien.md` (25 dòng) | Truyện 10–25 |
| `vb/B2-Chi-tiet-truyen.md` (40 dòng) | Quyển 30–40 |
| `vb/B3-Chi-tiet-quyen.md` (37 dòng) | Chương 25–37 |
| `vb/B5-Tim-toan-kho.md` (182 dòng) | Bốn cấp của một truy vấn 28–40 · Cơ bản và Nâng cao 41–68 · Kết quả và số đếm 69–87 · Trạng thái 88–121 · Đối chiếu dữ liệu 122–143 · Ranh giới với P-T07 144–161 · Chỗ chỉnh so với bản 14/12 162–182 |
| `vb/L2-Studio-nhieu-tab.md` (22 dòng) | một khối 1–22 |
| `vb/M03-Y-tuong.md` (49 dòng) | Xem 10–14 · Tiến độ 15–17 · Vòng đời 18–22 · Tag 23–40 · Nơi dùng · 2 41–49 |
| `vb/M03b-Duyet-nhanh.md` (24 dòng) | một khối 1–24 |
| `vb/M07-Ngon-ngu-doi-chieu.md` (33 dòng) | Bản gốc · Tiếng Việt (vi) 14–19 · Bản dịch · English (en) 20–23 · Đối chiếu · VI v2 + EN v1 24–33 |
| `vb/M08-Hanh-trinh-viet.md` (51 dòng) | Phiên làm việc 19–32 · Cột mốc 33–36 · Tiến độ · Mùa gió chướng 37–51 |
| `vb/P10b-Danh-muc-cai-dat.md` (78 dòng) | 1 · Nguyên tắc 8–17 · 2 · Danh mục cài đặt 18–56 · 3 · Phím tắt 57–62 · 4 · Dữ liệu và trợ giúp 63–68 · 5 · Cần cập nhật tài liệu 69–78 |
| `vb/T2-Quy-tac-bo-cong-cu.md` (108 dòng) | 1 · Ba tầng lệnh 8–21 · 2 · Ma trận lệnh 22–50 · 3 · Thanh nổi vùng chọn 51–56 · 4 · Lệnh không dùng được 57–66 · 5 · Thu gọn theo chiều rộng 67–76 · 6 · Ghim lệnh 77–82 · 7 · Bàn phím và trợ năng 83–89 · 8 · Lấy từ hai mẫu Altair 90–97 · 9 · Cần cập nhật tài liệu 98–108 |
| `vb/T4-Quy-tac-cot-cong-cu.md` (64 dòng) | 1 · Cấu trúc ray và bảng 8–14 · 2 · Bảy bảng 15–27 · 3 · Timeline dạng cột 28–34 · 4 · Phím tắt 35–45 · 5 · Quy tắc chung 46–52 · 6 · Cần cập nhật tài liệu 53–64 |
| `vb/F9-Thu-vien-chuc-nang.md` (73 dòng) | 1 · Thư viện chức năng 9–23 · 2 · Gửi thống kê sử dụng về trang quản lý 24–35 · 3 · Nhật ký cá nhân: sao lưu, thời hạn, chuỗi ngày viết 36–53 · 4 · Dữ liệu 54–73 |

### C2. Đặc tả 09 theo mục con

| Mục | Dòng |
|---|---|
| N1. Kho và dữ liệu 182–201 | (không có mục con: đọc cả mục 182–201) |
| N2. Thư viện và cấu trúc 202–205 | 1. Phạm vi và vị trí trên giao diện 206–222 · 2. Tổ chức bản thảo và tư liệu 223–245 · 3. Dữ liệu và trạng thái chia sẻ 246–293 · 4. Bộ đếm và bảng chỉ số nâng cao 294–316 · 5. Triển khai và nghiệm thu 317–334 |
| N3. Soạn thảo 335–338 | 1. Mức cơ bản 339–363 · 2. Khung phụ, bố cục và quyền sửa 364–389 · 3. Dữ liệu, trạng thái và chỉ số dùng chung 390–406 · 4. Phạm vi mở rộng 407–421 · 5. Triển khai và nghiệm thu 422–432 · Tham chiếu 433–442 |
| N4. Phiên bản và nhánh 443–462 | (không có mục con: đọc cả mục 443–462) |
| N5. Tìm kiếm 463–468 | 1. Mức sử dụng và yêu cầu xuyên suốt 469–491 · 2. Mức chuyên sâu · Tìm cảnh 492–505 · 3. Mức chuyên sâu · Tìm trạng thái Wiki theo mốc hoặc khoảng 506–522 · 4. Dữ liệu chia sẻ và cách giữ kết quả đúng 523–536 · 5. Triển khai và nghiệm thu 537–547 · Tham chiếu 548–558 |
| N6. Khung và cấu hình 559–577 | (không có mục con: đọc cả mục 559–577) |
| M1. Ý tưởng 578–581 | 1. Phạm vi và mức sử dụng 582–600 · 2. Phạm vi sở hữu và các nơi sử dụng 601–617 · 3. Vòng đời và trạng thái sử dụng 618–640 · 4. Danh sách, tìm kiếm và duyệt nhanh 641–658 · 5. Tái sử dụng và sao chép 659–669 · 6. Dữ liệu và trạng thái chia sẻ giữa các mô-đun 670–684 · 7. Triển khai và nghiệm thu 685–695 · Tham chiếu 696–704 |
| M2. Wiki 705–708 | 1. Mức cơ bản · Hồ sơ, tra cứu và nguồn 709–738 · 2. Duyệt ý tưởng thành hồ sơ Wiki chính thức 739–751 · 3. Dữ liệu và trạng thái dùng chung 752–764 · 4. Triển khai và nghiệm thu 765–773 · Tham chiếu 774–784 |
| M3. Quan hệ và thế giới 785–788 | 1. Chức năng 789–801 · 2. Mô hình quan hệ 802–811 · 3. Chạy độc lập 812–819 |
| M4. Timeline 820–823 | 1. Mức cơ bản · Tuyến tính theo chương 824–868 · 2. Mức nâng cao · Các cách xem song song 869–879 · 3. Chỉnh sửa, phụ thuộc và quyền quyết định 880–889 · 4. Hợp đồng giữa các mô-đun 890–903 · 5. Triển khai và nghiệm thu 904–911 · Tham chiếu 912–923 |
| M5. Lịch và thời gian thế giới 924–927 | 1. Chức năng 928–938 · 2. Sự kiện và mốc thế giới 939–946 · 3. Lịch hư cấu và gắn thời gian vào cảnh 947–958 · 4. Du hành thời gian, nhánh và vòng lặp 959–969 · 5. Bước và nghiệm thu 970–978 · 6. Chạy độc lập 979–986 |
| M6. Mệnh đề 987–990 | 1. Chức năng 991–1000 · 2. Dữ liệu 1001–1006 · 3. Chạy độc lập 1007–1014 |
| M7. Dữ kiện theo mốc 1015–1018 | 1. Chức năng 1019–1028 · 2. Bản ghi theo mốc 1029–1051 · 3. Ba mốc tra cứu và giới hạn tiết lộ 1052–1063 · 4. Bước và nghiệm thu 1064–1070 · 5. Chạy độc lập 1071–1078 |
| M8. Hành trình viết 1079–1082 | 1. Tác giả quan tâm đến điều gì? 1083–1097 · 2. Mục hiển thị trong Thư viện 1098–1109 · 3. Chức năng và mức 1110–1139 · 4. Nguồn dữ liệu và cách đọc số 1140–1154 · 5. Triển khai và nghiệm thu 1155–1165 · Tham chiếu 1166–1176 |
| M9. Tiến độ và đăng kỳ 1177–1180 | 1. Chức năng 1181–1191 · 2. Tiến độ và lần đăng 1192–1203 · 3. Chạy độc lập 1204–1211 |
| M10. Đối chiếu bản dịch 1212–1217 | 1. Phạm vi 1218–1231 · 2. Bản thảo, phiên bản và bản dịch 1232–1254 · 3. Quan hệ với Soạn thảo 1255–1268 · 4. Wiki đa ngôn ngữ và gói ngữ cảnh 1269–1287 · 5. Dữ liệu chia sẻ 1288–1299 · 6. Triển khai và nghiệm thu 1300–1310 · Tham chiếu 1311–1321 |

## D. Thành phần mới đang vẽ hoặc vừa chốt (báo trước khi vẽ)

Đăng ký bằng PR nhỏ riêng chỉ sửa mục này, gộp ngay; trước khi vẽ tra cả `main` và các PR đang mở ([thiet-ke-man.md](thiet-ke-man.md) §2). Thiết kế ngoài §A mà dùng lại được, hoặc có thể trùng với phiếu khác, phải có hàng ở đây trước khi vẽ ([thiet-ke-man.md](thiet-ke-man.md) §2). Được vẽ nhiều mẫu cho cùng một thứ: thêm hàng «mẫu 2», «mẫu 3» và ghi điểm khác; lượt chỉnh hợp chọn bản chuẩn. Trạng thái: đang vẽ → đã vẽ → đã chốt hoặc tham khảo. Cột «Bảng canvas · mục» ghi cả đường dẫn HTML tĩnh hoặc tài liệu đặc tả nếu thiết kế ở dạng đó.

| Thành phần | Phiếu | Trạng thái | Bảng canvas · mục | Chỗ sẽ dùng | Ghi chú |
|---|---|---|---|---|---|
| Trang Lưu trữ dùng chung | P-T09 | đã vẽ | A20 · §1 | Thư viện › Lưu trữ, cho mọi loại có vòng đời Lưu trữ | B1, lọc A12 theo loại và Truyện, 24 mục mỗi trang; Khôi phục có Hoàn tác và Xóa vĩnh viễn dùng mẫu có sẵn. |
| Dòng số Chương trước → sau | P-T10 | đã vẽ | A21 · §1–3 | Tạo Chương từ bản thảo, Dời, Gom, đổi thứ tự | Biến thể nội dung của A11 và hộp Dời: hiện phạm vi, vị trí và số đổi. |
| Kết quả theo từng tệp trong vùng tải ảnh | P-T10 | đã vẽ | A21 · §4 | Kho ảnh, F26 Ảnh và bìa | Mở rộng vùng nhận ảnh của F26 với tiến trình B4 và lỗi kèm tên từng tệp. |
| Hàng mô-đun theo phạm vi | P-T11 | đã vẽ | A22 · §2 | Cài đặt › Mặc định cho Truyện mới; ghép A10 | Biến thể dòng thiết lập và A12: tên, mô tả một dòng, công tắc; mô-đun có mức thêm menu mức. |
| Áp bộ danh sách dùng chung: Chép hoặc Tham chiếu | P-T12 | đã vẽ | A22 · §3 | Tạo Truyện; Cài đặt của Truyện | Biến thể A3 F16 và A12: phân biệt bản riêng, bộ tham chiếu theo Thư viện, lối «Chuyển thành bản riêng…». |
| Trang Trợ giúp ngoại tuyến và giấy phép | P-T12 | đã vẽ | A22 · §2 (Cài đặt › Trợ giúp) | Cài đặt › Trợ giúp | Dòng thiết lập và khối thu gọn A1.1; tài liệu đọc trong bản cài. |
| Mốc trên sơ đồ A13 | P-T20 | đã vẽ | A13 · §2 | Bản đồ phiên bản, sơ đồ nhánh | Biến thể chấm A13: vùng bấm 24 px trở lên tách khỏi kích thước chấm; một menu cho chuột và bàn phím. |
| Dải chuyển chỗ khác nhau | P-T20 | đã vẽ | A24 · §2 | So sánh phiên bản; đối chiếu bản dịch | Nút chung Chỗ trước / Chỗ kế tiếp, số thứ tự ở giữa; phím ← → khi focus trong dải. |
| Hộp Đổi tên hồ sơ | P-T13 | đã vẽ | A20 · §2 | Trang hồ sơ Wiki; Sửa tên và Đổi tên từ mốc | A3 + A11: tách sửa hồi tố và tên theo mốc; xem trước neo đã xác nhận của đúng hồ sơ. |
| Khối khôi phục phiên sau gián đoạn | P-T13 | đã vẽ | A20 · §4 | Lần mở kho sau gián đoạn; đường Viết tiếp | A19: tách vị trí đã lưu và ứng viên cứu phần đang viết, đối chiếu khi bản đã đổi. |
| Hàng rà cặp hồ sơ | P-T14 | đã vẽ | A23 · §1 | A18 theo hồ sơ; bước cuối A7 | Hai hồ sơ, căn cứ theo cảnh và trạng thái tri thức; lệnh theo cặp, không tạo cạnh tự động. |
| Hàng chọn hồ sơ trùng tên | P-T14 | đã vẽ | A23 · §3 | A11 chọn hồ sơ từ bản văn hoặc từ A7 | Biến thể hàng chọn A11: số ổn định, loại và cảnh gần nhất; chốt đúng một neo. |
| Dấu gạch của ứng viên và neo Wiki | P-T14 | đã vẽ | A23 · §1 | Vùng viết và lối mở bộ chọn hồ sơ trùng tên | Gạch chấm và gạch liền; chữ trợ giúp khi focus, số xuất hiện chỉ tính neo xác nhận. |
| Danh sách Arc trong Timeline | P-T17 | đã vẽ | A25 · §1 | Timeline theo Truyện từ Thư viện và từ Soạn thảo | Danh sách A11 và hàng dùng chung; tìm Arc, mở F09 hoặc F24 tại đúng hàng. |
| Dấu nhánh, lượt lặp, tầng thực tại và cặp đi–đến | P-T17 | đã vẽ | A25 · §5 | Trục thế giới của Timeline, đối chiếu các mạch thời gian | Mở rộng dấu A13/A17; phân biệt trục thế giới với lượt và tầng, nối cặp đi–đến, dùng nhóm chấm N12. |
| Hàng hồ sơ với dấu Chương | P-T17 | đã vẽ | A5 · bản thử | A5, các góc nhìn Wiki × Timeline theo Chương | Một điểm thao tác mỗi hàng; dấu Chương hiển thị quan hệ, thao tác theo cặp hồ sơ và Chương. |
| Hàng Cần xử lý có lối về nguồn | P-T18 | đã vẽ | A26 · §1 | Wiki, Wiki × Timeline, neo lệch, cảnh thiếu giờ | Biến thể hàng B1/T09: nguyên nhân, nguồn, một việc làm tiếp và trạng thái xử lý. |
| Thẻ duyệt từng mục | P-T18 | đã vẽ | A26 · §1 (Ý tưởng) | Ý tưởng; tham chiếu cho lượt duyệt Wiki sau Chương | M03b cập nhật: một thẻ, vị trí trong lượt, hành động và hoàn tác quay đúng thẻ. |
| Hàng đối chiếu lần đăng với bản đã lưu | P-T18 | đã vẽ | A26 · §1 (Tiến độ) | Tiến độ, lịch sử Chương và Hành trình viết | Biến thể B1 với đích, bản đã lưu và dấu lần đăng, kể cả khi đã gỡ. |
| Hàng ánh xạ hai bản theo cảnh | P-T19 | đã vẽ | A26 · §2 | Soạn thảo · khung Phụ; rà bản dịch | Hàng chọn A11 với cặp cảnh, dấu tách/gộp, trạng thái có hoặc thiếu ánh xạ; dùng chung điều hướng khung L3. |
| Dòng phạm vi tiết lộ trong xem trước gói | P-T19 | đã vẽ | A26 · §2 | Soạn thảo; Truyện/Quyển · xem trước xuất ngữ cảnh | B4/A11: ghi nguồn, mốc kể, đích và phần đã duyệt; không đưa dữ kiện bị ẩn vào bản xem trước hoặc gói. |
| Dòng độ phủ theo dõi theo kỳ | P-T19 | đã vẽ | A26 · §4 (Đọc số kèm độ phủ) | Hành trình viết; thẻ tóm tắt tùy chọn ở Thư viện | Biến thể dòng tóm tắt B1: có đo bằng 0, có quãng chưa đo, kỳ và phạm vi đọc rõ cùng số. |
| Thẻ mục tiêu theo kỳ và ô ngày | P-T21 | đã vẽ | A27 · §1, §2 | Hành trình viết › Xem › Mục tiêu; thẻ ghim ở Thư viện; thanh trạng thái | Thẻ: chỉ tiêu, đơn vị, kỳ, trạng thái, số kỳ này; dải ô ngày hoặc kỳ với bảy cách hiện (đạt, chưa đủ, đang tính, tạm dừng, tạm dừng do tắt theo dõi, một phần chưa đo, chưa có dữ liệu), bốn cách cuối vẽ trung tính. Hộp Đổi chỉ tiêu có xem trước Giữ, Đổi, Tính, Hẹn. |
| Bảng thuật ngữ theo cặp ngôn ngữ | P-T21 | đã vẽ | A28 · §1 | Đối chiếu bản dịch › tab Thuật ngữ; Chuẩn bị chương (bước bảng tên và thuật ngữ) | Năm cột (Gốc, Đích, Hồ sơ Wiki, Ghi chú, lệnh); lọc ba trạng thái bằng nút đoạn; dòng «Wiki ghi «…»» khi tên lệch; khối gập «Hồ sơ chưa có tên ở …». Dùng khuôn danh sách có lọc B1 và ⋯ hiện khi rê. |
