# P-T12 · Thiết kế trên canvas: Cài đặt còn lại

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N9 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0 (Codex)
- **Cần có trước** —; **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 3.400 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T12`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–178 | 9–178 | 3.301 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 122–134 | 122–134 | 102 |

## Mục tiêu

Danh mục Cài đặt đầy đủ, cùng một kiểu dòng thiết lập, mô tả ngắn, và các dòng mà phiếu dựng đang chờ.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Danh mục cài đặt: `vb/P10b-Danh-muc-cai-dat.md`; Bộ định dạng vai trò: `vb/A14-Bo-dinh-dang-vai-tro.md`
- Dòng thiết lập trong Cài đặt: `vb/A1-1-Nen-tang-chung.md` dòng 82–124
- Chủ đề, ngôn ngữ, phím: `vb/L3-Quy-tac-bo-cuc.md` dòng 95–147
- Chức năng Cài đặt: `16` dòng 183–201; `09` N6 dòng 559–577; thiết lập và giá trị hiệu lực: `17` dòng 124–159
- Mã thiết lập: `docs/phat-trien/sqlite/danh_muc_ma.toml` (tìm `ui.`)

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. **Danh mục cài đặt đầy đủ** (Một phần, P10b) và **Bộ định dạng vai trò** A14 vào Cài đặt (A1.2 hàng 18).
2. **Thành phần văn bản** (Một phần).
3. **Sửa danh sách thẻ Wiki, loại cảnh mặc định** (Toast).
4. **Rút mô tả** Cài đặt › Thư viện, › Soạn thảo, › Thanh (trên 1.500 ký tự, F4).
5. **Xuất nhật ký cá nhân; lịch sử hoạt động chế độ đọc** (Toast).
6. **Trợ giúp ngoại tuyến, danh sách giấy phép** (Chưa có).
7. **Giao diện › Chung**: thêm dòng Thanh cuộn (Gọn, Hiện khi rê, Ẩn; mã `ui.scrollbar`, P-B38 đã dựng); ghi rõ kiểu thanh điều hướng không có thiết lập, đi theo chủ đề (A1.2 #87, P-B40).
8. **Phím tắt**: danh sách có Ctrl+, (A1.2 #11), Ctrl+Shift+F (#17), Ctrl+Shift+P và Ctrl+K (#83), nhóm Tab và khung (L3 §10).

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
  - [x] Ô 6: mẫu theo khuôn bảng A (§8.5), dùng HTML + CSS và một khối JS đổi trạng thái mô phỏng.
  - Ô 1: nhãn F5 và các cập nhật sơ đồ/số đo nằm trong đặc tả của mẫu để TL đưa vào canvas (§11.1, §8.3).
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Cài đặt › Dữ liệu (B4, P-B26). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke`, 2/2 mục phiếu. Tra §A–D, P10b 8–68, A14 8–54, A1.1 82–124, L3 95–147, 16 183–201, 09 346–365 và 559–577, 17 124–159. A0 231–264 để xác nhận ô tìm và lối lịch sử/xuất, vì P10b và F4 thiếu phần bố cục. Lượt sửa đọc thêm thiet-ke-man §8.5, §11.4 ô 6 và A10 (style trong helmet, header, mục 1). Các đoạn còn lại ghi tại [Đoạn tra bổ sung](../thiet-ke/dac-ta/P-T12-cai-dat-con-lai.md#đoạn-tra-bổ-sung).
- **Mẫu** [Cài đặt](../thiet-ke/mau/P-T12/cai-dat.html), [chi tiết các màn phức tạp và cập nhật F1/F2/F4/F5](../thiet-ke/dac-ta/P-T12-cai-dat-con-lai.md#thay-đổi-đề-nghị-cho-f1-f2-f4-và-f5). Bản sao nguồn ở `ed383b7`. Bảng A chứa Đặc tả màn và bản thử có các trạng thái viết sẵn.
- **Số đo** Điều khiển/ký tự ở 1440 × 900: Thư viện 36/1.683 → 18/422; Giao diện › Soạn thảo 37/1.510 → 20/645; Thanh 41/1.255 → 19/547. Tìm thấy hàng trong 2 thao tác. Trong các ca đo, nhiều nhất 30 điều khiển, 872 ký tự; đích bấm nhỏ nhất 26 px.
- **Thành phần mới** Kết quả tìm đổi tại chỗ, bảng sửa danh mục mặc định, bảng thử bộ định dạng vai trò. Đăng ký và vị trí mẫu ở [PR #298](https://github.com/nguyenvanhoang0/Lilikan/pull/298).
- **Phím mới** Không thêm. Ctrl+, đặt focus vào ô tìm; Telex/VNI giữ quyền xử lý trong lúc ghép chữ.
- **Cần chốt** Hợp đồng lưu bộ vai trò/cấu hình mặc định, xuất nhật ký và bộ tài nguyên trợ giúp/giấy phép. Mẫu dùng dữ liệu tạm. Đã thử trên Chromium năm chủ đề, luồng tìm và đổi tại hàng, Quay lại, Hoàn tác, chọn danh mục, đọc trợ giúp, xuất mẫu và kiểm trùng phím. Màu tương phản hệ thống, Telex/VNI và hộp tệp Windows còn cần kiểm trên bản dựng.
- **Tiêu hao** Không có số đo % hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh trong phiên này; 1 phiên.
- **Câu hỏi cho chủ dự án** Có đồng ý đặt hai danh mục dưới mặc định Truyện mới của B4 và cho gỡ chỉ mục tự đặt? Kho chỉ đọc có cho xuất nhật ký cá nhân đã ghi không?
