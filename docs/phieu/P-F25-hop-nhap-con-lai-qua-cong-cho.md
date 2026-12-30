# P-F25 · Các hộp nhập còn lại cũng được chờ khi đóng cửa sổ hay đổi màn

- **Tạo lúc** 2026-12-30 00:55 (UTC+07:00)
- **Ảnh hưởng đến** Ý tưởng, Timeline, Hành trình viết, Phiên bản, Thuật ngữ, Tiến độ, Ghi chú, đổi tên.
- **Bản sửa của** Không có. Danh sách ở Bàn giao của [P-E60](P-E60-cong-dong-chung-cho-moi-man.md) (#1235): các chỗ này chưa đăng ký với cổng chờ chung. TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 1. Thêm ca 4b theo câu 1 của [#1313](https://github.com/nguyenvanhoang0/Lilikan/pull/1313) (TL 30/12); làm sau khi P-E29 gộp.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E60](P-E60-cong-dong-chung-cho-moi-man.md) đã gộp #1235); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F25`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/workspace/pending-saves.ts` | dòng 1–38 | 1–38 | 243 |
| 2 | `docs/phieu/P-E60-cong-dong-chung-cho-moi-man.md` | dòng 28–75 | 28–75 | 888 |
| 3 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 21–105 | 21–105 | 342 |
| 4 | `app/tests/pending-saves.spec.js` | dòng 1–80 | 1–80 | 380 |

## Mục tiêu

Đang gõ lời ghi cho lần đăng Chương 12, bấm Alt+F4: app hỏi như ở trang Ý tưởng, không mất câu đang gõ. Nay cửa sổ đóng luôn.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ở từng chỗ trong danh sách dưới: đang có chữ chưa lưu, đóng cửa sổ, đổi màn, Lùi | hỏi một lần; ở lại thì chữ còn nguyên, focus đúng ô, địa chỉ như cũ; bỏ thì tới đúng màn đang chờ |
| 1b | Alt+← khi hộp đang mở | như ca 1 |
| 2 | Hộp đang mở mà chưa gõ gì, hoặc chữ bằng giá trị đang có | không hỏi |
| 3 | Ô tự lưu (đổi tên tại chỗ, cột Ghi chú) | lưu rồi đi, không hỏi; lưu lỗi mới hỏi |
| 4 | Hai chỗ cùng có chữ chưa lưu | một hộp, không hai hộp nối nhau |
| 4b | Đổi sang kho khác khi hộp «Ghi ý» còn chữ đang nhớ | hỏi như đóng cửa sổ, lưu vào kho **đang mở**; nay chữ giữ lại rồi vào kho mới |
| 5 | Kho chỉ đọc; màn đã đóng | không đăng ký; không còn hàm chờ sót lại |

## Danh sách chỗ phải nối

Tên thẻ ở Ý tưởng; hộp Cảnh, Arc, Timeline mới; mục tiêu, mốc và tên ở Hành trình viết; tên phiên bản; thuật ngữ bản dịch; hộp ghi lần đăng và thêm nơi đăng ở Tiến độ; cột Ghi chú; tên đang sửa ở trang Truyện và ở Soạn thảo. Chỗ nào chưa có màn thật thì ghi ở Bàn giao để phiếu nối màn đó nhận.

## Phạm vi sửa

Các thư mục `app/src/lib/features/` có tên ở danh sách, `app/src/app/` (chỗ đăng ký, `leaveScreen`), `app/src/lib/workspace/pending-saves.ts`, `app/src/lib/i18n/vi.json`, `app/tests/`.

## Hợp đồng

- Cổng của P-E60 nay chỉ hỏi khi **đóng cửa sổ**; đổi màn hay Lùi mà gặp `ask` thì đứng yên, không câu nào. Phiếu này cho `ask` trả được cả khi đổi màn, dùng lại **đúng hộp chung** với «Ở lại», «Bỏ phần chưa lưu»; chọn bỏ thì đi tiếp tới màn đang chờ. Hộp không tự lưu trả `ask` ngay lần đầu. Không thêm hộp thứ hai, không đổi thứ tự kết phiên viết.
- Ý tưởng ở khung bên và Ctrl+N do [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md) làm: không chạm.
- Màn nào đang có PR mở thì chừa lại, ghi ở Bàn giao.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Thêm MHT-06.
- **Ngoài miền:** khôi phục chữ gõ dở sau khi máy sập.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mỗi chỗ trong danh sách một ca cho hàng 1, đỏ trước khi sửa; hàng 2 đến 5 mỗi hàng ít nhất một ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi giao diện của các hộp.

## Bàn giao

Điền trước khi mở PR.
