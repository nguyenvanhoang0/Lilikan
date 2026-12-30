# P-W10 · Trang Tải, hướng dẫn cài và bắt đầu viết

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web. TL sửa 29/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 5, 14.

- **Làn** W · **Bước** Web đợt 1 (1b) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-W01](P-W01-khung-web.md), [P-W05](P-W05-noi-dung-tieng-viet.md); **Mở khóa** [P-W12](P-W12-ra-hoan-thien.md)

## Mục lục đọc

**4 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W10`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 15–25 | 15–25 | 112 |
| 2 | `docs/web/README.md` | dòng 37–41 | 37–41 | 172 |
| 3 | `docs/web/README.md` | dòng 60–68 | 60–68 | 105 |
| 4 | `docs/phieu/P-C29-dong-goi-cai-dat-windows.md` | dòng 30–60 | 30–60 | 564 |

## Mục tiêu

Hôm nay trang Tải nói thật là chưa có bản thử và cần máy gì. Ngày có bộ cài, sửa một tệp là nút tải mở, kèm phiên bản, dung lượng, mã kiểm.

## Phạm vi sửa

Kho web `lilikan-`. Không sửa kho `Lilikan`.

## Hợp đồng

- `/tai`, `/huong-dan/cai-dat`, `/huong-dan/bat-dau-viet`.
- Một tệp dữ liệu bản phát hành: trạng thái (`soon`, `beta`, `stable`), phiên bản, ngày, đường dẫn GitHub Releases, dung lượng, SHA-256, yêu cầu máy, thay đổi. Dựng trang báo lỗi khi `beta` hay `stable` mà thiếu trường.
- Trạng thái `soon`: không có nút tải giả, không hứa ngày, không xin email.
- Khách mở bằng điện thoại, macOS hay Linux: nói rõ chỉ có bản Windows, vẫn đọc được hướng dẫn.
- Trong lúc chưa có bộ cài, `/huong-dan/cai-dat` chỉ có yêu cầu máy và câu của P-W05; các bước cài thêm sau [P-C29](P-C29-dong-goi-cai-dat-windows.md).
- Kho chứa GitHub Releases phải công khai, nếu không khách không tải được; chủ dự án chọn kho.
- Chưa ký số thì hướng dẫn nêu đúng cảnh báo Windows sẽ hiện, không dạy tắt bảo vệ của máy.

## Miền hỗ trợ

- Trong miền: Chrome, Edge, Firefox, Safari bản hiện hành; 360–1.920 px; chuột, chạm, bàn phím; năm chủ đề.
- **Ngoài miền:** tự cập nhật; nhiều kênh phát hành; đếm lượt tải.

## Tiến độ

- [ ] Dàn ý hoặc ca đỏ
- [ ] Phần chính
- [ ] Tự kiểm, Bàn giao ở thân PR

## Nghiệm thu

- [ ] Ba trạng thái dựng đúng bằng dữ liệu thử; thiếu mã kiểm thì dựng lỗi.
- [ ] Đường dẫn tải chỉ nhận GitHub Releases của dự án.
- [ ] Hướng dẫn khớp chữ trên nút của app.
- [ ] Bộ kiểm của kho web đạt (`pnpm run check`, `lint`, `build`, `test`) và CI xanh.

## Không làm

Dựng bộ cài ([P-C29](P-C29-dong-goi-cai-dat-windows.md)).

## Bàn giao

Điền trước khi mở PR.
