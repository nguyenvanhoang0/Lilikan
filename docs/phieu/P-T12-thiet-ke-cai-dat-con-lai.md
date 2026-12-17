# P-T12 · Thiết kế trên canvas: Cài đặt còn lại

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N9 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** xong · **Nhận** nguyenvanhoang0 (vẽ mẫu); Claude 1 vẽ lại thành bảng T12 trên canvas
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
- [ ] Cập nhật F1, F2, F4, F5; Bàn giao
  - F1, F2, F4, F5 trên canvas chưa cập nhật theo bảng mới; chuyển sang P-T21 (chỉnh hợp). Bàn giao do TL ghi khi đóng 17/12.

## Nghiệm thu

- [ ] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Chưa đo đủ §11.4 trên bảng mới; số đo trước → sau và F4 làm cùng P-T21 khi ghép vào A0.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.
  - Chủ dự án chốt hoàn thành ngày 17/12 lúc 22:34 qua trò chuyện với TL. Ô này để chủ dự án tick.

## Không làm

Cài đặt › Dữ liệu (B4, P-B26). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
- **Đóng 17/12 (TL, theo lệnh chủ dự án):** Thiết kế nằm ở bảng `T12-Cai-dat-con-lai` trên canvas (bản `1797521026-cef4`), bản sao `docs/thiet-ke/bang/T12-Cai-dat-con-lai.dc.html` gộp ở PR TL #356. Độ phủ F5 theo bảng «Đối chiếu 7 phiếu T»: N9, đủ 11/11 dòng việc. Chưa ghép vào A0; chờ chủ dự án duyệt ghép (P-T21).
  - Còn lại: Khối Thống kê sử dụng (F9 §2) chỉ ghi chỗ lắp, chưa vẽ.
  - PR mẫu #340, #346 đã đóng; thành phần mới đăng ký ở `tra-cuu-thiet-ke.md` §D.
