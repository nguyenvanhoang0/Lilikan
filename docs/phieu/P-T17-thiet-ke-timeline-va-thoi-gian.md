# P-T17 · Thiết kế trên canvas: Timeline và thời gian

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N6 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 4) · **Cỡ** L · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho · **Nhận** — (tài khoản nào cũng vẽ mẫu; Claude 1 tổng hợp ở P-T21)
- **Cần có trước** [P-T11](P-T11-thiet-ke-ghep-a10-bo-cong-cu.md); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 1.600 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T17`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–93 | 9–93 | 1.492 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 184–200 | 184–200 | 133 |

## Mục tiêu

Gắn lịch hư cấu, thời gian đặc biệt, sửa xóa cảnh, Arc vào menu ⋯ của Timeline trong A0.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Lịch hư cấu: `vb/A16-Lich-hu-cau.md`; thời gian đặc biệt: `vb/A17-Thoi-gian-dac-biet.md`; Wiki × Timeline: `vb/A5-Wiki-x-Timeline.md`
- Form Timeline, Cảnh, Arc: `vb/A3-Form-thiet-ke-lai.md` F07 dòng 266–294, F08 295–312, F09 313–330, F15 436–451
- Bỏ lịch đang dùng: `vb/F8-Ca-du-lieu-con-lai.md` dòng 60–76
- Chức năng: `16` dòng 170–182; `09` M4 dòng 820–923, M5 dòng 924–986, M7 dòng 1015–1078
- Neo và ba trục tự sự: `17` dòng 303–328

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. **Lịch hư cấu** (A16), **Thời gian đặc biệt** (A17), **Sự kiện lặp, sinh nhật, ngày giỗ** (A16): lối vào từ Timeline (F1: hiện chưa có chỗ gọi).
2. **Tạo Timeline ngoài Truyện** (Chưa có, F3), **Tạo, sửa, xóa Arc** (Chưa có, F3).
3. **Sửa, xóa cảnh** (A11), **Sửa, gỡ bản ghi theo mốc** (Một phần).
4. **Thêm cảnh dự kiến, tạo cảnh từ vùng chọn** (Toast).
5. **Bỏ một lịch đang dùng** (F8 mục 4).
6. **Cảnh thiếu giờ vào Việc cần làm** (Chưa có, F6).
7. **Nhánh, vòng lặp, tầng thực tại, điểm đi, đến khi du hành** (Chưa có, TL-09).
8. **Tab Timeline**: thu bản đồ Chương mặc định (F4).

Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Trục kéo được hai chiều (AGENTS.md: vùng dạng canvas); ghi bánh xe, Ctrl+bánh xe, kéo nền, và đường bàn phím tương đương.
- Chấm, cảnh trên trục ≥ 24 px vùng bấm; chấm sát nhau gộp (theo N12). Rê hiện tên cảnh, mốc.
- Tạo cảnh từ vùng chọn: ghi phím và mục menu chuột phải trong vùng viết.

## Chỉ số đích

A16 Bộ lịch (F4: 83 điều khiển/màn, 48 đích nhỏ) về mức Dày trở xuống, 0 đích nhỏ. Mở Lịch hư cấu từ Timeline ≤ 2 thao tác. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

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

Tìm theo mốc (P-T07). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
