# P-C53 · Dọn sau các đợt 2/1: Hành trình viết giữ chữ và giữ danh sách, Thuật ngữ giữ con trỏ

- **Tạo lúc** 2027-01-02 06:34 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết, Thuật ngữ, bộ thử neo cảnh.
- **Bản sửa của** Không có. [đối chiếu giao diện 2/1 6:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/0610-hanh-trinh.md), HD-536 đến HD-538. Mục Nên sửa ở báo cáo duyệt của [#1939](https://github.com/nguyenvanhoang0/Lilikan/pull/1939), [#1886](https://github.com/nguyenvanhoang0/Lilikan/pull/1886).

- **Làn** C · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F49](P-F49-hanh-trinh-viet-quay-lai-sau-khi-nghi.md), [P-G91](P-G91-lay-thuat-ngu-tu-truyen-khac.md), [P-G63](P-G63-canh-giu-cho-bon-ca-con-lai.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C53`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/journey/MilestoneList.svelte` | dòng 1–110 | 1–110 | 463 |
| 2 | `app/src/lib/features/journey/Journal.svelte` | dòng 150–230 | 150–230 | 304 |

## Bảng ca

| # | Nay | Sửa |
|---|---|---|
| 1 | Hành trình viết: gõ dở tên cột mốc rồi bấm mục Phiên thì chữ mất, không hỏi (HD-536) | đổi mục giữ ô và chữ, như khi đổi Phạm vi |
| 1b | Như hàng 1, bấm × của tab hay Ctrl+W | hỏi một lần bằng hộp chung của [P-F25](P-F25-hop-nhap-con-lai-qua-cong-cho.md); kiểm luôn × và Ctrl+W của mọi tab không phải Chương |
| 2 | Một ghi chú đọc lỗi thì cả danh sách phiên biến mất, «Thử lại» mất chỗ cuộn (HD-537) | chỉ hàng đó ghi «Không đọc được ghi chú», kèm «Thử lại» nhỏ; danh sách, Cột mốc, Sản lượng còn nguyên |
| 3 | Mỗi lần mở tab, ô Kỳ nhảy ngang khi tên Truyện hiện ra (HD-538) | dùng tên Truyện mà Soạn thảo đã biết; không có thì ô Phạm vi có bề rộng cố định |
| 4 | Thuật ngữ: «Lấy từ Truyện khác…» từ bảng trống xong thì con trỏ về `body` | về ⋯ hoặc hàng đầu vừa lấy |
| 5 | Thuật ngữ: lấy xong mà mất phản hồi, đóng hộp, từ chối một mục, mở lại và lấy lần nữa: báo «Đã lấy 7 thuật ngữ» nhưng không ghi gì | nhận bản xem trước mới thì dùng `op_id` mới; «Thử lại» trong hộp đang mở giữ `op_id` cũ |
| 6 | Bộ thử chuỗi ngẫu nhiên của neo cảnh không có bước cắt rồi dán; cắt cuối cảnh 2 và đầu cảnh 3, dán thành đoạn mới, lưu, rồi hoàn tác và nối vào đoạn trên trong một lượt lưu: cảnh 2 giữ chữ của cảnh 3, không có việc nào | thêm bước đó vào chuỗi và ca trên; sửa luật neo nếu ca đỏ, không sửa được trong cỡ này thì ghi Bàn giao |

## Phạm vi sửa

`app/src/lib/features/journey/`, `translation-terms/`, `studio-tabs/` (hàng 1b), `app/src/app/StudioPage.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `crates/lilikan-core/src/foundation/n3_editor/anchor/` và bộ thử (hàng 6). Không migration, không lệnh mới.

## Hợp đồng

- Mỗi hàng một ca thử đỏ trước khi sửa.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** làm lại màn Hành trình viết.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Việc ngoài các hàng trên.

## Bàn giao

Điền trước khi mở PR.
