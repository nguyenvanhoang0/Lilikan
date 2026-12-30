# P-F52 · Cột công cụ nhớ thứ tự, bề rộng, bảng đang mở qua lần mở app

- **Tạo lúc** 2026-12-30 07:55 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. Tách 30/12 từ [P-E68](P-E68-soan-thao-nho-bo-cuc.md) theo mô phỏng [#1348](https://github.com/nguyenvanhoang0/Lilikan/pull/1348); gốc là HD-61.

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E68](P-E68-soan-thao-nho-bo-cuc.md), [P-F14](P-F14-cot-cong-cu-va-cot-timeline.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F52`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/tool-rail/ToolRail.svelte` | dòng 1–157 | 1–157 | 628 |
| 2 | `docs/phieu/P-E68-soan-thao-nho-bo-cuc.md` | dòng 30–90 | 30–90 | 982 |
| 3 | `docs/phieu/P-F14-cot-cong-cu-va-cot-timeline.md` | dòng 24–75 | 24–75 | 920 |

## Mục tiêu

Kéo cột công cụ rộng 340 px, đưa Ghi chú lên đầu, để bảng Timeline mở ở tab Chương 12. Đóng app, mở lại: đúng như vậy.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Bảng đang mở của từng tab | mỗi tab nhớ riêng; thứ tự, ẩn hiện, bề rộng chung cho máy |
| 3 | Công cụ đã tắt ở Truyện; công cụ lạ ở tệp cũ hơn hoặc mới hơn | bỏ qua đúng mục đó, bật lại thì về chỗ cũ |
| 4 | Công cụ mới có sau khi đã xếp thứ tự | đứng cuối, hiện sẵn |
| 5 | Cửa sổ hẹp hơn lần trước | bề rộng hiện theo luật sẵn có, không ghi đè số đã chọn |
| 6 | `ed.restore_tabs` tắt | vẫn nhớ thứ tự, bề rộng; không mở lại bảng |

## Phạm vi sửa

`app/src/lib/features/tool-rail/`, `app/src/lib/features/studio-tabs/`, `app/src/app/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Ghi vào chỗ đã chừa trong tệp bố cục của P-E68; không tạo tệp hay lệnh thứ hai.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhớ theo từng Truyện.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình cột công cụ.

## Bàn giao

Điền trước khi mở PR.
