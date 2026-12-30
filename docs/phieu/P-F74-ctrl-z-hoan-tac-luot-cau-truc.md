# P-F74 · Ngoài vùng gõ, Ctrl+Z hoàn tác lượt dời, lưu trữ, đổi tên vừa làm

- **Tạo lúc** 2026-12-30 21:10 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, Lưu trữ, Thư viện.
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 (A1.2 #101): trong phiên dùng Ctrl+Z theo phạm vi đang đứng. Chưa phiếu nào nhận: [đối chiếu giao diện 30/12 20:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2013-luu-tru.md), HD-249.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E33](P-E33-luu-tru-tu-trang-truyen.md) đã gộp #1247) ([P-E20](P-E20-noi-trang-luu-tru.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F74`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 178–226 | 178–226 | 496 |
| 2 | `app/src/lib/shell/toast.ts` | dòng 1–53 | 1–53 | 278 |
| 3 | `app/src/lib/features/archive/vault-restore.ts` | dòng 95–130 | 95–130 | 130 |

## Mục tiêu

Ở trang Quyển, lỡ dời Chương 9 lên đầu. Thông báo có «Hoàn tác» đã tắt sau 8 giây. Bấm Ctrl+Z: Chương 9 về đúng chỗ, thông báo nói vừa hoàn tác việc gì. Nay Ctrl+Z không làm gì, hết thông báo là phải tự dời về.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; lưu trữ, khôi phục, đổi tên, đặt làm Chương, gom Quyển | như Mục tiêu, đúng lượt gần nhất của trang đang đứng |
| 2 | Con trỏ ở vùng viết, ô nhập, ô tìm | Ctrl+Z là hoàn tác chữ, như nay |
| 3 | Bấm Ctrl+Z hai lần | lần hai hoàn tác lượt trước đó của cùng trang, nếu còn |
| 4 | Dời ở trang Quyển, sang trang Truyện của cùng Truyện, bấm Ctrl+Z | hoàn tác được: phạm vi là Truyện. Sang Truyện khác thì không |
| 5 | Lượt không còn hoàn tác được vì đã sửa tiếp | nói rõ lý do như nút «Hoàn tác» nay nói, không đổi gì |
| 6 | Không còn lượt nào | câu ngắn «Không còn gì để hoàn tác ở đây.» |
| 7 | Hộp thoại, menu đang mở; đang ghép chữ Telex; giữ phím lặp | không chạy; lặp phím chỉ tính một lần |
| 8 | Đóng app rồi mở lại | không còn, như chủ dự án chốt; qua phiên là việc của Lịch sử cấu trúc |

## Phạm vi sửa

`app/src/lib/shell/` (một chỗ nhớ các lượt hoàn tác được của phiên, theo Truyện), các chỗ đang hiện nút «Hoàn tác» của lượt cấu trúc ở `app/src/lib/features/library/`, `structure/`, `archive/`; `app/src/app/App.svelte` (phím), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust, không lệnh mới.

## Hợp đồng

- Dùng lại **đúng hàm** mà nút «Hoàn tác» ở thông báo đang gọi, không viết đường hoàn tác thứ hai. Nhớ tối đa 20 lượt mỗi Truyện trong bộ nhớ, không ghi kho.
- Bấm «Hoàn tác» ở thông báo thì lượt đó cũng ra khỏi danh sách nhớ.
- Hiện Ctrl+Z ở danh sách phím tắt và ở gợi ý của nút «Hoàn tác».
- **Lịch sử cấu trúc** (hoàn tác qua phiên, bảng ở ⋯ của Truyện) để bản thử thứ hai, như A20 §5; không thuộc phiếu này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** Ctrl+Y làm lại; hoàn tác ở Wiki, Timeline, Ý tưởng (mỗi màn có luật riêng).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bảng Lịch sử cấu trúc.

## Bàn giao

Điền trước khi mở PR.
