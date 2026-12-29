# P-F09 · Chọn nhiều Chương ở trang Quyển rồi dời một lượt

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Quyển.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-22 (phần dời nhiều Chương): lõi có `lib_chapters_move`, màn chỉ dùng khi gom.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F06](P-F06-xep-thu-tu-chuong-ngoai-quyen.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F09`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/structure/GatherDialog.svelte` | dòng 1–140 | 1–140 | 409 |
| 2 | `app/src/lib/features/structure/live-gather.ts` | dòng 1–115 | 1–115 | 497 |
| 3 | `app/src/lib/features/structure/ChapterRows.svelte` | dòng 1–90 | 1–90 | 385 |

## Mục tiêu

Ở trang Quyển 1, đánh dấu Chương 7, 8, 9, bấm «Dời…», chọn Quyển 2, «sau Chương 20»: ba Chương sang đúng thứ tự, một thông báo, Hoàn tác trả cả ba. Nay mất 24 lần bấm và Hoàn tác chỉ trả Chương cuối.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Chọn không liền nhau | giữ thứ tự kể giữa chúng, đứng liền nhau ở nơi nhận |
| 3 | Shift+bấm chọn một dải; bỏ chọn; Esc | như danh sách tệp |
| 4 | Dời vào Quyển mới, ra ngoài Quyển | được, có xem trước số đổi |
| 5 | Danh sách vừa đổi ở nơi khác | đọc lại, giữ các Chương còn được chọn |
| 6 | Chọn hết Chương của Quyển | được; Quyển còn, trống |

## Phạm vi sửa

`app/src/lib/features/structure/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Dùng `lib_chapters_move`, `lib_chapters_move_undo` và phần xem trước của hộp Gom.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** lưu trữ nhiều Chương một lượt; chia, gộp Chương (chờ chủ dự án).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh ở lõi.

## Bàn giao

Điền trước khi mở PR.
