# P-T11 · Thiết kế trên canvas: Ghép A10: Bộ công cụ, Công cụ và kiểm tra

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N3 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2) · **Cỡ** L · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** san_sang · **Nhận** — (tài khoản nào cũng vẽ mẫu; Claude 1 tổng hợp ở P-T21)
- **Cần có trước** —; **Mở khóa** [P-T14](P-T14-thiet-ke-ghep-wiki-ho-so-goi-y.md), [P-T17](P-T17-thiet-ke-timeline-va-thoi-gian.md), [P-T18](P-T18-thiet-ke-cac-trang-con-trong.md), [P-T19](P-T19-thiet-ke-trang-mo-dun-chua-co-bang.md); phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 1.700 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T11`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–93 | 9–93 | 1.492 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 103–121 | 103–121 | 169 |

## Mục tiêu

Một trang «Công cụ và kiểm tra» của Truyện và Quyển thay ba lối vào đang ra toast (lối cụt lớn nhất ở F1), và A0 ẩn lối vào của mô-đun đang tắt.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Bộ công cụ: `vb/A10-Bo-cong-cu.md`; quy tắc: `vb/T2-Quy-tac-bo-cong-cu.md`; cột công cụ: `vb/T4-Quy-tac-cot-cong-cu.md`
- Ma trận mô-đun, tổ hợp, đổi mức an toàn: `17` dòng 160–218
- Danh mục mô-đun, tính năng kết hợp: `09` dòng 69–124
- Công cụ nâng cao trong A0: `vb/A0-Trang-tong.md` dòng 265–271
- Công tắc có mô tả: `vb/A12-Mau-bo-chon.md` dòng 34–35; Xem trước tác động: `vb/A11-Cac-dang-cua-so.md` dòng 78–90
- Lối cụt hiện tại: `vb/F1-So-do-dieu-huong.md` dòng 68 trở đi

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. **Công cụ và kiểm tra của Quyển** (Toast): trang hoặc hộp theo A10; ba nơi đang trỏ tới (Công cụ nâng cao, gắn cảnh, mô-đun chưa bật) mở đúng chỗ.
2. **Bộ công cụ của Quyển**, **Timeline Ngang, Làn (Nâng cao)**, **Đổi mức Wiki × Timeline của Truyện**: đang 4–5 thao tác qua Cài đặt và chỉ áp cho Truyện tạo sau; cho Truyện đang viết đổi được.
3. **Tinh chỉnh bộ công cụ**, **Ẩn hiện nút cột theo bộ công cụ**, **Bộ công cụ của tôi** (A10, F3).
4. **Công cụ nâng cao**, **Gắn đầu, cuối cảnh vào đoạn** (Một phần).
5. **Hộp Bộ công cụ ở trang Truyện** chỉ hiện cách viết và gói đang bật; **hộp Công cụ nâng cao** mỗi thẻ một dòng mô tả (F4).
6. **A0 đọc bộ công cụ của Truyện**, ẩn lối vào khi mô-đun tắt (Chưa có).
7. **Đổi mức Cơ bản, Nâng cao an toàn** (Chưa có, F6): xem trước cái gì ẩn đi, dữ liệu giữ nguyên.

Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Bật, tắt mô-đun là công tắc; đổi mức có dữ liệu bị ẩn thì hiện Xem trước tác động, không hỏi khi hoàn tác được.
- Mỗi mô-đun một dòng: tên, một dòng mô tả, công tắc; mô tả dài vào chú thích khi rê hoặc focus.

## Chỉ số đích

Bật Timeline Nâng cao cho Truyện đang viết: từ 5 xuống ≤ 3 thao tác. Trang A10 (F4: 2,8 màn, 76 điều khiển, 5.779 ký tự) về mỗi màn cuộn ở mức Thoáng. Hộp Công cụ nâng cao: ≤ 4 cỡ chữ (đã gom ở N12), ≤ 1.200 ký tự. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

## Phạm vi sửa

`docs/quy-trinh/tra-cuu-thiet-ke.md` §D (đăng ký thành phần mới); `docs/thiet-ke/mau/<mã phiếu>/` (HTML tĩnh, dữ liệu mẫu tạm) và `docs/thiet-ke/dac-ta/` (đặc tả + lát cắt cho mục phức tạp) khi dùng các dạng này ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.1). Canvas gốc: bảng riêng của phiếu (không sửa A0; ghép A0 ở P-T21, [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.3), sửa nhỏ theo neo ở bảng nguồn của nhóm, A1.2 (hàng quyết định mới), F1, F2, F4, F5. Không chạm mã. Chép về `docs/thiet-ke/`, `vi.json` và viết phiếu dựng là việc của TL.

## Hợp đồng

Không đổi lệnh, mã lỗi hay schema. Dữ liệu chưa có ghi dòng **Cần chốt** trong bảng đối chiếu (§7 quy chuẩn), không tự đặt mã, tên lệnh hay số.

## Miền hỗ trợ

- Trong miền: Windows 10 và 11, khung 1440 × 900 và 1100 px, năm chủ đề và Tương phản cao, chuột và bàn phím, bộ gõ Telex, VNI.
- **Ngoài miền:** cảm ứng, trình đọc màn hình ngoài thuộc tính ARIA ghi trong đặc tả, hệ điều hành khác, ngôn ngữ giao diện ngoài tiếng Việt.

## Tiến độ

- [ ] Cổng `--gate bat-dau`, đọc mục lục bước `thiet-ke` và phiếu; liệt kê thành phần tái dùng; đăng ký thành phần mới ở tra cứu §D
- [ ] Vẽ màn và trạng thái
- [ ] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [ ] Cập nhật F1, F2, F4, F5; Bàn giao

## Nghiệm thu

- [ ] Mọi việc ở «Việc cần vẽ» có màn trên canvas hoặc dòng ghi lý do không vẽ; F5 đổi nhãn tương ứng.
- [ ] Mỗi màn có Đặc tả màn đủ chín phần (§8.2), Bảng tương tác không để trống cột nào. Mục phức tạp được thay bằng tài liệu đặc tả + lát cắt; HTML tĩnh dùng dữ liệu mẫu ghi rõ là tạm.
- [ ] Chỉ số đích đạt, hoặc ghi lý do từng chỗ vượt; không còn lối vào cụt trong phạm vi nhóm.
- [ ] Mọi thiết kế ngoài phần dùng chung mà dùng lại được hoặc có thể trùng phiếu khác đã có hàng ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §D trước khi vẽ (được vẽ thêm mẫu song song), và đã chuyển «đã vẽ» khi xong.
- [ ] Phím mới không trùng bảng phím đã có (L3 §10, He-thiet-ke, A1.2 #11, #17, #83).
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Nội dung từng mô-đun (Wiki P-T14, Timeline P-T17). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
