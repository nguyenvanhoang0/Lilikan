# P-T10 · Thiết kế trên canvas: Hộp chọn đích, xem trước và xác nhận

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N2 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho · **Nhận** — (tài khoản nào cũng vẽ mẫu; Claude 1 tổng hợp ở P-T21)
- **Cần có trước** [P-T08](P-T08-thiet-ke-chot-muc-mac-dinh-a0.md); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 1.800 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T10`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–93 | 9–93 | 1.492 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 81–102 | 81–102 | 259 |

## Mục tiêu

Một khung hộp 2–3 bước (chọn đích, xem trước, xác nhận) thay mọi toast ở trang Truyện, Quyển; các việc trên B4 có lối vào từ A0.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Hộp Dời, Sao chép, Liên kết trích dẫn: `vb/Trang-thai.md` dòng 41–52
- Hộp nhiều bước: `vb/B4-Cai-dat.md` dòng 88–125; Xem trước tác động: `vb/A11-Cac-dang-cua-so.md` dòng 78–90
- Ảnh và bìa: `vb/A3-Form-thiet-ke-lai.md` dòng 598–602; Nhập, Phục hồi: dòng 531–555
- Nhập .docx, .md: `vb/F8-Ca-du-lieu-con-lai.md` dòng 90–109; chuyển kho: `vb/F7-Xoa-Quyen-gop-ho-so.md` dòng 153–181
- Chức năng trang Truyện, Quyển: `16` dòng 116–132; tổ chức bản thảo: `09` dòng 223–245; vị trí Doc: `17` dòng 52–71
- Lối vào B4 cần nối: `vb/B4-Cai-dat.md` dòng 19–70

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. **Khung chung** theo hộp Dời, Sao chép, Liên kết trích dẫn (Trang-thai §5): bước, nút Quay lại, nút chính ghi rõ việc.
2. Thay toast: **Tạo Chương từ bản thảo**, **Dời Chương hoặc bản thảo**, **Chuyển Chương sang Quyển khác** (F3), **Đổi ảnh bìa** (A3, F26).
3. Sửa đường: **Gom Chương vào Quyển**, **Nhãn trạng thái Chương** (đang 4–5 thao tác, F1).
4. **Kho ảnh** (Một phần) và **Tải ảnh lên kho** (Chưa có, F3).
5. **Đổi thứ tự Chương, cảnh có xem trước** (Chưa có, F6).
6. **Xuất**: Markdown đã có ở B4 màn 6; Word, EPUB, PDF (Chưa có) chỉ vẽ chỗ trong khung chọn định dạng và ghi Cần chốt (17 §7.1 để sau Markdown).
7. **Lối vào từ A0** cho các màn B4: Phục hồi toàn Thư viện, Nhập gói, Nhập tệp .docx/.md (F8 mục 6), gói một Truyện, Chuyển kho (F7 mục 4). Không vẽ lại B4.

Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Kéo Chương trong mục lục sang Quyển khác là lối nhanh của «Dời»; ghi đường không kéo (menu ⋯ › Dời…).
- Đổi thứ tự bằng kéo: ghi phím thay thế và cách xem trước khi thả.
- Hộp nhiều bước: Enter là bước kế, Esc đóng không ghi; bước cuối mới ghi dữ liệu.

## Chỉ số đích

Dời, Gom, Đổi nhãn: ≤ 3 thao tác từ vùng viết hoặc trang Quyển. Mỗi bước hộp ở mức Thoáng. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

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

Vẽ lại màn B4 (đã chốt, dựng ở P-B26); xuất Word, EPUB, PDF thật. Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
