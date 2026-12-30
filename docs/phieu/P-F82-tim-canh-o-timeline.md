# P-F82 · Timeline có ô «Tìm cảnh» theo tên và tóm tắt

- **Tạo lúc** 2026-12-31 07:05 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, Tìm kiếm.
- **Bản sửa của** Không có. [Đối chiếu mục đích 31/12 6:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0611-tim-kiem.md), MD-239.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F27](P-F27-xep-canh-du-kien-va-gan-arc.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F82`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/timeline/ArcColumn.svelte` | dòng 80–140 | 80–140 | 119 |
| 2 | `app/src/lib/features/timeline/LiveTimeline.svelte` | dòng 1–120 | 1–120 | 471 |
| 3 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 1–60 | 1–60 | 410 |

## Mục tiêu

200 cảnh dự kiến. Nhớ có cảnh «Hạnh mở bức thư» mà quên đặt ở Quyển nào: gõ «buc thu» vào ô «Tìm cảnh», cảnh ở Quyển 3 được tô và cuộn tới, Enter tới cảnh kế. Nay phải mở từng nhóm rồi cuộn; trang Tìm kiếm không đọc tên hay tóm tắt cảnh nên trả lời 0.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, có dấu và không dấu, chuột và chỉ bàn phím | như Mục tiêu |
| 2 | Khớp trong tóm tắt | hàng hiện câu có chữ khớp, tô chữ |
| 3 | Cảnh khớp ở nhóm đang thu gọn, ở phần chưa tải | nhóm tự mở; tới đúng cảnh |
| 4 | Đang lọc «Chỉ hiện Arc này», «Loại cảnh» | chỉ tìm trong phần đang hiện, ghi «2 cảnh khớp, 3 cảnh khác đang bị lọc» kèm «Bỏ lọc» |
| 5 | Không có cảnh nào | «Không có cảnh nào khớp.», danh sách giữ nguyên |
| 6 | Esc; xóa chữ | về chỗ cuộn trước khi tìm, nếu chưa bấm vào cảnh nào |
| 7 | Ctrl+F ở Timeline | vào ô này |
| 8 | 3.000 cảnh | gõ không giật, ghi số đo |

## Phạm vi sửa

`app/src/lib/features/timeline/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; màn trống của Tìm kiếm (`features/search/`) thêm lối «Tìm trong Timeline» cạnh hai lối của [P-F43](P-F43-tim-kiem-chon-truyen-va-xem-doan-ke.md). Không Rust.

## Hợp đồng

- Tìm trên danh sách cảnh màn đã đọc bằng `tl_narrative_list`, bỏ dấu bằng `foldVi`. Danh sách đọc theo trang thì đọc nốt khi bắt đầu gõ, hủy được.
- Bản thiết kế chỉ vẽ «Tìm Arc»: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 3.000 cảnh.
- **Ngoài miền:** điều kiện theo Arc, góc nhìn, nhân vật (Kế hoạch đợt 6, N5 bước 2); tìm cảnh ở trang Tìm kiếm.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Chỉ mục cho cảnh ở lõi.

## Bàn giao

Điền trước khi mở PR.
