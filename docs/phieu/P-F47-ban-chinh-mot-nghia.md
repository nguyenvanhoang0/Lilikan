# P-F47 · «Bản chính» chỉ còn một nghĩa: phiên bản được đọc, xuất, đăng

- **Tạo lúc** 2026-12-30 06:45 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, thanh trạng thái.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 6:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0615-phien-ban.md), MD-103. TL chọn chữ «Bài đang viết» cho tab và khung, chủ dự án đổi được.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E25](P-E25-noi-cot-phien-ban.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F47`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/resume/vi.json` | dòng 1–95 | 1–95 | 619 |
| 2 | `app/src/lib/features/studio-tabs/vi.json` | dòng 1–85 | 1–85 | 489 |
| 3 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | dòng 36–50 | 36–50 | 252 |
| 4 | `docs/phieu/P-E25-noi-cot-phien-ban.md` | dòng 24–90 | 24–90 | 1.303 |

## Mục tiêu

v1 là bản chính, đang viết v2, mở thêm một tab: thanh trạng thái ghi «Đang viết ở: Chương 12» và «v2 · bản chính là v1». Nay ghi «★ Bản chính: Chương 12» rồi «v2», nên tác giả tin v2 là bản sẽ xuất, trong khi bản xuất lấy v1.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | «★ Bản chính: <tab>» ở thanh trạng thái; «Tab đang chứa bản chính» | «Đang viết ở: <tab>»; «Tab đang có bài đang viết» |
| 2 | Hộp đóng tab, hộp đổi khung: «giữ bản chính “…”», «đặt “…” làm bản chính» | «đang giữ bài đang viết “…”»; «chuyển sang viết “…” ở đây», nút «Viết ở đây» |
| 3 | «v2», không nói gì thêm khi bản chính là v1 | «v2 · bản chính là v1»; bấm mở cột Phiên bản |
| 4 | Bản đang viết đúng là bản chính | «v2 · bản chính», như nay |
| 5 | Đã tự chọn bản chính thì không về tự động được | ⋯ của phiên bản có «Để bản chính tự theo bản viết gần nhất», có Hoàn tác |
| 6 | Tên cho trình đọc màn hình, bảng lệnh, phím | cùng chữ mới |

## Phạm vi sửa

`app/src/lib/features/resume/`, `app/src/lib/features/studio-tabs/`, `app/src/lib/features/versions/`, `app/src/app/StudioStatus.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust; hàng 5 cần lệnh thì dùng `ver_set_main` sẵn có, thiếu thì dừng và nêu ở PR.

## Hợp đồng

- Chữ «bản chính» ở `resume.card`, `resume.toc`, `search.target`, `studio.export` nói đúng về phiên bản: giữ.
- L3 dòng 42, A0: ghi Chỗ lệch bản sao để sửa thiết kế.
- [P-E70](P-E70-don-giao-dien-sau-duyet-29-12.md), [P-E94](P-E94-bao-loi-sao-luu-dung-truyen.md) đang sửa thanh trạng thái: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đổi luật chọn bản chính (chờ chủ dự án).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng đạt; tìm trong `app/src` không còn «bản chính» nói về tab, khung.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách tính quyền sửa giữa các khung.

## Bàn giao

Điền trước khi mở PR.
