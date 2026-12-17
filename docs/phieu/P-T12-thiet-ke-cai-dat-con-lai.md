# P-T12 · Thiết kế trên canvas: Cài đặt còn lại

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N9 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0 (Codex)
- **Cần có trước** —; **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 5.000 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T12`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 128–143 | 128–143 | 989 |

## Mục tiêu

Bổ sung các dòng còn thiếu vào danh mục Cài đặt đã có (P10b, dòng thiết lập A1.1) và nối A14; vẽ mới chỉ trang Trợ giúp, giấy phép.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Danh mục cài đặt: `vb/P10b-Danh-muc-cai-dat.md`; Bộ định dạng vai trò: `vb/A14-Bo-dinh-dang-vai-tro.md`
- Dòng thiết lập trong Cài đặt: `vb/A1-1-Nen-tang-chung.md` dòng 82–124
- Chủ đề, ngôn ngữ, phím: `vb/L3-Quy-tac-bo-cuc.md` dòng 95–147
- Chức năng Cài đặt: `16` dòng 183–201; `09` N6 dòng 559–577; thiết lập và giá trị hiệu lực: `17` dòng 124–159
- Mã thiết lập: `docs/phat-trien/sqlite/danh_muc_ma.toml` (tìm `ui.`)

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Sửa nhỏ]** Danh mục cài đặt đầy đủ (Một phần; P10b): thêm các dòng còn thiếu, gồm Giao diện › Chung › Thanh cuộn (Gọn, Hiện khi rê, Ẩn; `ui.scrollbar`, P-B38); ghi kiểu thanh đi theo chủ đề (A1.2 #87, P-B40), không có dòng chọn. **Chốt 17/12 (chủ dự án):** số mục mỗi trang của Thư viện là **24** (theo `lib.page_size` ở `danh_muc_ma.toml`; P10b đang ghi 10 phải sửa); bỏ phím Ctrl+Alt+N khỏi danh mục phím và trang Cài đặt › Phím tắt.
2. **[Luồng]** Bộ định dạng vai trò, Thành phần văn bản (Bảng riêng, Một phần; A14, A1.2 hàng 18): lối vào Cài đặt › Soạn thảo và từ vùng viết.
3. **[Vẽ mới nhỏ]** Bộ danh sách mặc định của Thư viện: thẻ Wiki, nhãn loại hồ sơ, loại cảnh (Toast). **Chốt 17/12 (chủ dự án, cách A):**
   - Bộ mặc định và bộ tải về đều nằm ở phạm vi **toàn Thư viện**; sửa trong Cài đặt › Mặc định cho Truyện mới bằng mẫu gắn thẻ A3 F16 (dòng 452–463): thêm, đổi tên, đổi màu, ẩn; chia nhóm Thẻ Wiki, Nhãn loại, Loại cảnh. Thư viện chưa sửa gì thì dùng bộ có sẵn của danh mục.
   - Áp bộ vào Truyện (khi tạo Truyện và ở Cài đặt của Truyện) có hai cách, tác giả chọn: **Chép** (bản riêng của Truyện, sửa riêng trong Truyện, sửa ở Thư viện không ảnh hưởng) hoặc **Tham chiếu** (Truyện nhận ngay thay đổi của bộ ở Thư viện; **không** sửa được trong Truyện, muốn sửa thì chuyển sang Chép).
   - Vẽ: màn sửa bộ ở Thư viện; bước chọn Chép / Tham chiếu khi áp; trong Truyện, bộ tham chiếu hiện chỉ đọc kèm nhãn «Theo bộ của Thư viện» và nút «Chuyển thành bản riêng…»; xem trước tác động khi sửa hoặc ẩn một mục ở Thư viện đang có Truyện tham chiếu dùng (số Truyện, số cảnh hoặc hồ sơ bị ảnh hưởng).
   - Dữ liệu: bảng hiện có (`wiki_tags`, `wiki_type_catalog`, `tl_scene_types`) lưu được bộ của Thư viện theo `scope_id`; cách đánh dấu Truyện đang tham chiếu chưa có mã thiết lập hay cột: ghi **Cần chốt** trong bảng đối chiếu dữ liệu, TL đặt mã khi viết phiếu lõi (không tự đặt).
4. **[Sửa nhỏ]** Rút mô tả Cài đặt › Thư viện, › Soạn thảo, › Thanh (Sửa lại, F4): mỗi dòng một câu, chi tiết vào chú thích; Thanh tách thanh điều hướng và thanh trạng thái thành hai khối gập (đang 23 điều khiển chung một khối); Thư viện dùng ô xem trước bố cục thay đoạn giải thích (F5 17/12).
5. **[Luồng]** Xuất nhật ký cá nhân; lịch sử hoạt động ở chế độ đọc (Toast): hộp xuất và thẻ việc nền của B4.
6. **[Sửa nhỏ]** Phím tắt: danh sách đủ theo tra cứu §A6 trong trang Cài đặt › Phím tắt đã có.
7. **[Vẽ mới]** Trợ giúp ngoại tuyến, danh sách giấy phép (Chưa có): một trang trong Cài đặt, dùng dòng thiết lập và khối thu gọn A1.1.
8. **[Luồng]** Tô đoạn theo vai trò ở vùng viết (Một phần; A14 §6): bấm thẻ ở cột Kiểm tra › Thành phần văn bản thì tô, có nút Tắt tô (F5 17/12).
9. **[Luồng]** Đổi tên thẻ Wiki, nhãn trạng thái Chương; tạo nhãn mới, đổi màu nhãn (Bảng riêng; F8 §5, bộ chọn màu A12) (F5 17/12).
10. **[Luồng]** Đổi bộ định dạng vai trò khi đã có đoạn được nhận vai trò (Bảng riêng, F6; bước xem trước của A14) (F5 17/12).
11. **[Sửa nhỏ]** Dòng «Thư viện chức năng» ở trang Trợ giúp và khối Thống kê sử dụng ở Cài đặt › Dữ liệu (Chưa có; F9 §1–2) (F5 17/12).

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
  - Ô 1, cập nhật nhãn F5: ghi 11 hàng thay ở bảng nộp §17 vì bản sao canvas do TL cập nhật. F1/F2/F4 và A1.2/A10 cũng có neo trong §17. Mục 11 ghi chỗ lắp F9 §2; màn B4/Dữ liệu thuộc phần Không làm.
  - Ô 3, dùng số F4 cho màn A0 và số đo 1440 × 900 cho mẫu. Các lát cắt §1, §2, §4, §5 và §8–11 sẽ đo lại cả màn khi P-T21 ghép A0. Đã thử 1100 px và mô phỏng Tương phản cao trong Chromium; chưa kiểm Telex/VNI trên Windows.
  - Ô 4, PR đăng ký #346 mở trước khi vẽ; hai hàng tại §D của PR thiết kế đã chuyển «đã vẽ». PR đăng ký dùng hậu tố `-17-12` vì nhánh cũ của PR #298 còn trên GitHub.
  - Ô 5 không áp dụng vì không thêm phím; danh mục đã đối chiếu §A6 và bỏ Ctrl+Alt+N.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Cài đặt › Dữ liệu (B4, P-B26). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke`, 2/2 mục phiếu. Tra: tra-cuu §A–D; A10 HTML 891–940, 1038–1081; VB P10 6–31, P10b 8–68, T12 125–148/416–480, A1.1 7–41/82–137, A1.2 144–178/180–214, L3 95–147, A3 452–463, A11 78–99, A12 26–35, A14 8–9/25–30/35–54, T2 22–50, T4 35–45, B4 88–125/231–275, M08 19–39, F8 77–89, F9 9–75, F1 45–67, F2 15–29, F4 15–56; các hàng F2 HTML 999 và F4 HTML 1026. Tra 16 183–201, 09 559–577, 17 124–159; danh mục mã 133–141/236–269; DDL `wiki_tags`, `wiki_type_catalog`, `tl_scene_types`, `act_sessions`/`act_spans`, `loi.toml` và OFL của Source Serif 4. Bảng rời đủ cho lát cắt, không tra A0.
- **Mẫu** [Cài đặt, mặc định và trợ giúp](../thiet-ke/mau/P-T12/cai-dat.html). §13 có luồng A0, §17 ghi các hàng cập nhật F1/F2/F4/F5 và bảng nguồn.
- **Số đo trước → sau** (điều khiển/ký tự): Thư viện 34/1.616 → 6/201; Soạn thảo giao diện 33/1.433 → 12/472; Thanh 35/1.209 → 9/213; Trợ giúp 24/976 → 11/532. Ba dòng đầu là số A0 → lát cắt; số cả trang cần đo lại khi ghép. Bộ Thư viện mới 10/214; bước áp 7/311. Tìm 2 thao tác, đích bấm nhỏ nhất đo 26 px.
- **Thành phần mới** Áp bộ Chép/Tham chiếu và Trợ giúp ngoại tuyến cùng giấy phép, đã báo ở §D qua PR #346. **Phím mới** không có.
- **Cần chốt** Cách lưu tham chiếu, ánh xạ mục đã dùng, màu Nhãn loại, ẩn Loại cảnh, hợp đồng nhật ký và nhãn Chương; danh mục giấy phép theo bản cài; các dòng khác ở bảng đối chiếu §16.
- **Tiêu hao** Hạn mức 5 giờ trước → sau: không có số đo phiên Codex; 1 phiên, không có số ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** A14 §6 đặt bộ mặc định ở Cài đặt; có cần thêm lối sửa bộ của Truyện đang mở từ đó như F5 gợi ý? Khi áp lại bộ mà một mục đang dùng không có đích tương ứng, có giữ mục riêng đến khi tác giả chọn ánh xạ không?
