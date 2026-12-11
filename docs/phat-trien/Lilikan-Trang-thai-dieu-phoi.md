# Lilikan · Trạng thái điều phối

- **Tạo lúc** 2026-12-08 21:30 (UTC+07:00)
- **Ảnh hưởng đến** [docs/phieu](../phieu/README.md) (phiếu đang mở, quyết định chờ); [phieu-viec.md](../quy-trinh/phieu-viec.md) (Quyết định của TL). Tệp này thay cho việc giữ trạng thái trong một cuộc trò chuyện điều phối kéo dài.
- **Bản sửa của** Không có.

Mỗi đợt mở **một cuộc trò chuyện điều phối mới**. Cuộc mới chỉ đọc tệp này, không đọc lại các cuộc trước. Quyết định 08/12: cuộc điều phối đợt đầu kéo quá 130 lượt, dùng chung hạn mức với tài khoản Claude làm làn B, trong khi trạng thái thật đã nằm trong repo.

Cách dùng: TL cập nhật tệp này trong cùng PR với mọi thay đổi trạng thái lớn (đóng đợt, chốt quyết định, mở phiếu mới). Trạng thái từng phiếu xem bằng `python3 tools/check_phieu_doc.py --status`, không chép vào đây.

## Đợt hiện tại

- **Đợt đầu (bước 0–4)**: xong 08/12, 39 phiếu. Nghiệm thu người kiểm P-B10 trên Windows đạt.
- **Bàn giao điều phối 10/12:** [Lilikan-Ban-giao-dieu-phoi-10-12.md](Lilikan-Ban-giao-dieu-phoi-10-12.md) (gồm kết quả kiểm CI `main` đỏ do bộ thử P-B19 chập chờn trên Windows).
- **10–14/12:** chạy theo [Kế hoạch 10–14/12](Lilikan-Ke-hoach-10-14-12.md): GPT viết phiếu nháp và làm, Claude C2 làm canvas, Claude C1 chỉ chốt và gộp đến thứ Hai.
- **11/12:** G1 hết hạn, việc chia lại ở [Kế hoạch chia lại 11–14/12](Lilikan-Ke-hoach-chia-lai-11-12.md) (thay mục Phân việc của kế hoạch 10–14/12). Thêm [P-B30](../phieu/P-B30-sua-ca-3-and-5-chap-chon-khi-gui-lai-den-cham.md) sửa ca `P-B19 3 and 5` chập chờn trên Windows; P-B17 chuyển G5.
- **11/12 09:17:** chỉ còn một tài khoản Claude hoạt động; chủ dự án đồng ý chế độ **khung tạm** cho việc UI ([phien-code.md](../quy-trinh/phien-code.md) §1, [nợ hình](Lilikan-No-hinh.md)). #116 do G4 sửa, #128 do G5 sửa, duyệt hình dồn theo lô.
- **11/12 10:55:** chủ dự án báo lỗi chữ Việt tách dấu (ấ ầ ắ ằ ế ề ố ồ) trên Windows; nguyên nhân là phông Source Serif 4 chưa đóng gói. Mở [P-B31](../phieu/P-B31-phong-chu-viet-dau-chong.md) (`san_sang`, khung tạm); thêm hàng hiển thị dấu chồng vào bảng ca N3 (xem kế hoạch chia lại).
- **11/12 14:40:** CI `main` đỏ lại sau khi P-B30 gộp: ca `3 and 5` mới đỏ hai lần trên Ubuntu (`Condition not met after 200 turns`), ba ca Rust chập chờn trên Windows. Chủ dự án đồng ý mở [P-B32](../phieu/P-B32-on-dinh-ca-3-and-5-lan-hai.md) (bằng chứng trước, sửa sau; ca lặp 30 lần), [P-B33](../phieu/P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md) (ca `b16_native_close_…saturated`), [P-C16](../phieu/P-C16-on-dinh-ca-tien-trinh-con-c10-tren-windows.md) (các ca tiến trình con của C10); ghi chú vào P-B30 (giữ `xong`). Bổ sung khung tạm: dựng cấu trúc giống bản sao thiết kế nhất có thể ([phien-code.md](../quy-trinh/phien-code.md) §1).
- **11/12 16:40:** chủ dự án quyết định PR TL, tài liệu và quy trình gộp không cần chờ CI xanh; ghi ở [duyet-pr.md](../quy-trinh/duyet-pr.md) §8 ("Gộp PR TL, tài liệu và quy trình"). PR có mã vẫn cần CI 5/5 và duyệt Đạt. Gộp #142 (P-B32, f64c0e4).
- **11/12 17:00:** duyệt vòng 4 của #127 (P-B17): lỗi Chặn mới (lượt mở thứ hai đến lúc P-B16 dựng lại cửa sổ chính) hạ xuống Nên sửa, ngoài miền tạm thời; tách [P-B34](../phieu/P-B34-mo-thu-hai-khi-dung-lai-cua-so-chinh.md) (Hạng Cơ chế, mốc cửa sổ chính có thể dùng). P-B17 đóng, mở khóa P-B21 và P-B22 (P-B22 còn một dòng Cần chốt). Gộp #140 (P-B31, 27a3d61) và PR TL #144 (30ca19a).
- **Đợt 2 (bước 5–6, tới ứng viên beta)**: kế hoạch chốt 09/12, chia bốn chặng; phiếu chưa viết ghi "dự kiến" (mã có thể đổi khi viết). Hạ tầng thử P-A14, P-B19 đã xong. Tài khoản Claude (mở được canvas) có hạn mức, nên mỗi chặng chỉ 1–2 phiếu UI/UX; phiếu UI/UX chỉ làm phần hình, nối dây và duyệt mã do tài khoản khác ([phieu-viec.md](../quy-trinh/phieu-viec.md), Phiếu UI/UX).

| Chặng | Tài khoản khác (Cơ chế, lõi, adapter, mẫu) | Tài khoản Claude (UI/UX, phần hình) |
|---|---|---|
| 2a | P-B16 giao diện sập · A15 chụp bộ tệp (hợp đồng bộ tệp) · C11 cập nhật FTS5 sau ghi · D03 mẫu vòng SQLite ↔ bộ tệp | P-B20 Thư viện, trang Truyện (sau chốt) |
| 2b | P-B17 mở lần hai · A16 sao lưu cuối phiên, tạo bù đầu phiên · A17 dựng lại SQLite trống và thư mục kho · C12 tìm có dấu / không dấu | P-B23 khung cửa sổ riêng |
| 2c | A18 nhập có xem trước, nhập lặp không nhân đôi · A19 xuất Chương Markdown · C13 khôi phục, dựng lại chỉ mục · B24 lệnh Tauri nhập / xuất / sao lưu, hộp chọn tệp · A20 giờ lưu trong `EdDocOpenRes` (P-B21) · ~~C14~~ bỏ: lệnh đọc kho lần trước `vault_last_get` làm trong P-B22 | P-B22 màn Chưa mở kho · P-B21 màn sự cố |
| 2d | B25 hoàn thiện editor Việt–Anh (13) · C15 mở đúng bản / đoạn từ kết quả tìm · D04 bộ truy vấn có đáp án · B28 nối màn sao lưu, nhập / xuất · B29 nối màn tìm | B26 màn sao lưu, nhập / xuất · B27 màn tìm (M06) |
| Cuối | Nghiệm thu ứng viên beta (13–14), người kiểm trên Windows | |

P-B16, P-B17 là phiếu Cơ chế, không phải UI/UX: chữ hộp thoại TL đã thêm sẵn vào `vi.json`.

- **09/12:** P-B16 xong (PR #119, 3/4 vòng duyệt). Ca **Người kiểm** trên Windows (tắt nhóm WebView2 Manager giữa lúc gõ, Alt+F4 khi giao diện treo, hộp sự cố thật) còn chờ người kiểm, chạy cùng đợt kiểm của P-B17. Mở P-B17 (tài khoản nào cũng nhận) và P-B23 (tài khoản Claude).
- **Việc làm trước đợt 2** ([Nhóm ca biên](Lilikan-Nhom-ca-bien-2026-12-08.md)): bất biến, bảng ca, dòng MHT và hạ tầng thử cho N1 (sao lưu, chỉ mục), N3, N4, N7, N8, N9, N13. Chốt trước: OneDrive và đĩa đầy trong hay ngoài miền (đặc tả 15 §4 bước 3 đòi giữ trạng thái khi đầy ổ, MHT chưa có dòng); TCVN3, VNI-Windows có nhập ở v0 không; WebView2 thiếu thì báo hay tự cài.
- Kế hoạch các đợt sau: đợt 3 gồm 7A–7F, đợt 4 gồm 8A–8C và 9, đợt 5 gồm bước 10 và phát hành ([15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §4).

## Quyết định đang chờ chủ dự án

| Phiếu | Cần chốt |
|---|---|
| P-B20 | Canvas A0 đổi 09/12 ([ghi chép](../thiet-ke/README.md#0912--thư-viện-và-trang-truyện-a0)): thanh tiến độ Quyển ở v0; nơi nhớ kiểu xem Cột / Lưới; thẻ "Một mạch" hay giữ mục Ngoài Quyển; ngoại lệ cho quy tắc dropdown với hàng tab điều hướng |
| P-B21 | Màn sự cố theo A19: giờ "lần lưu gần nhất" (thêm `saved_utc_ms` vào `EdDocOpenRes` hay v0 không ghi giờ) |
| P-B22 | Màn Chưa mở kho theo A19: đã chốt 11/12 chiều, "kho lần trước" đọc từ sổ đăng ký kho (không thêm mã N6); nút "Chỉ chỗ mới…" chờ bước 5. Lệnh đọc `vault_last_get` làm ngay trong phiếu (thay C14); chỉ còn chờ nhận phiếu |

Sau khi chốt: TL điền Bất biến, Bảng ca (phiếu Cơ chế), bỏ dòng Cần chốt, chuyển `san_sang`. Mỗi quyết định ghi kèm ví dụ số.

## Quy trình đã đổi trong đợt đầu, cần nhớ khi điều phối

- Bước 0 kiểm điều kiện (`--gate`) rồi mới đọc. Đọc theo mục lục (`--print`, `--print-step`).
- Phiếu Cơ chế: có Bất biến, Bảng ca, Ngoài miền trước khi giao. Phiên đầu chỉ nộp kế hoạch (`duyet-ke-hoach`).
- Mốc dừng cứng: một phiếu mỗi phiên; ngữ cảnh khoảng 150k; họ lỗi lần thứ 3.
- Bàn giao gọn (khoảng 400 chữ), có dòng Tiêu hao. Báo cáo duyệt có giới hạn độ dài. Không commit chỉ để ghi CI.
- Bảng phiếu trong README sinh tự động; PR của phiếu không sửa README.
- Mỗi phiếu có **Hạng** (TL, Thẳng, Thường, Cơ chế, Đầu nhóm): quyết định độ sâu tự kiểm, độ sâu vòng 1 (sâu hơn một lớp) và giới hạn vòng (dự kiến + 1). Phiếu bốn đặc điểm rủi ro trở lên thì tách trước khi giao.
- Quy trình đóng băng trong đợt; chỉ đổi giữa hai đợt. Cuối đợt so số vòng thật với dự kiến theo hạng.

## Liên kết ngoài repo

- Canvas thiết kế (chuẩn UI): https://claude.ai/artifact/HUP2DT6F7em9yheN7BmP42
- Trang quản lý phiếu và prompt: https://claude.ai/artifact/EcTpZgBtWYbRiER43wNV59
- Tổng kết đợt đầu (Sheet): https://claude.ai/artifact/2vwq87oKPmPpA2jmk72314

## Lời mở cho cuộc điều phối mới

```text
Bạn điều phối Lilikan (repo nguyenvanhoang0/Lilikan). Chỉ đọc theo thứ tự:
1. docs/phat-trien/Lilikan-Trang-thai-dieu-phoi.md
2. python3 tools/check_phieu_doc.py --status
3. python3 tools/check_phieu_doc.py --print-step viet-phieu
Không đọc lại các cuộc trò chuyện trước. Việc của đợt này: đợt 2 theo bảng chặng 2a–2d ở mục Đợt hiện tại; viết phiếu chặng kế tiếp trước khi chặng đang chạy hết việc, mỗi phiếu UI/UX kèm phiếu nối dây.
```
