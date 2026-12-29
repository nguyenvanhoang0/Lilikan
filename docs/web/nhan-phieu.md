# Nhận một phiếu web

- **Tạo lúc** 2026-12-29 07:20 (UTC+07:00)
- **Ảnh hưởng đến** các phiếu [P-W01](../phieu/P-W01-khung-web.md) đến [P-W13](../phieu/P-W13-dua-len-mang.md).
- **Bản sửa của** Không có. Lệnh chủ dự án 29/12 07:15.

Phiếu web ngắn và không chạm mã của app, nên đi theo trang này thay cho [phien-code.md](../quy-trinh/phien-code.md).

## Các bước

1. **Xem đã ai nhận chưa.** Tìm PR đang mở có mã phiếu ở **cả hai** kho: `nguyenvanhoang0/Lilikan` và `nguyenvanhoang0/lilikan-`. Có rồi thì dừng, báo lại.
2. **Kiểm quyền.** Phiếu viết mã (P-W01, P-W07 đến P-W13) cần quyền ghi ở kho `lilikan-`. Không đẩy được thì dừng, báo lại.
3. **Đọc:** [README.md](README.md), [tai-nguyen/README.md](tai-nguyen/README.md), rồi tệp phiếu và mọi mục trong Mục lục đọc của phiếu.
4. **Mở PR nháp trước khi làm,** nhánh `lam/<mã>-<tên ngắn>`, tiêu đề `<mã> · <tên phiếu>`, thân PR ghi tài khoản và kế hoạch 5 đến 10 dòng.
   - P-W02 đến P-W06: ở kho `Lilikan`, chỉ chạm thư mục ghi trong phiếu, nằm trong `docs/web/`.
   - Phiếu khác: ở kho `lilikan-`.
5. **Làm và tự kiểm** theo từng ô Nghiệm thu. Trang web thì mở bằng trình duyệt thật ở 1.440 và 390 px, chụp ảnh đính vào PR.
6. **Bàn giao ở thân PR:** đã đọc mấy trên mấy mục, đã làm gì, lệnh kiểm và kết quả, chỗ lệch, câu hỏi cho TL. Bỏ nháp, bình luận «Xin duyệt · commit <mã>».

**Không sửa tệp phiếu,** không tự gộp, không tự tick ô «Người kiểm». TL chép kết quả vào phiếu.

Vướng điều phiếu không nói rõ: chọn cách hẹp nhất, ghi vào Câu hỏi cho TL rồi làm tiếp. Chỉ dừng khi làm sai sẽ phải bỏ cả phần đã làm.

## Prompt

Thay mã phiếu rồi dán nguyên khối.

```text
Bạn nhận phiếu P-W02 của dự án Lilikan (trang web giới thiệu ứng dụng viết truyện).
Repo: nguyenvanhoang0/Lilikan. Lấy main mới nhất.
Làm đúng docs/web/nhan-phieu.md từ bước 1, đọc docs/web/README.md, docs/web/tai-nguyen/README.md và tệp phiếu docs/phieu/P-W02-*.md trước khi làm.
Tài nguyên (màu, phông, logo, truyện mẫu, tính năng được nói) đã có sẵn trong docs/web/tai-nguyen/, dùng thẳng, không tự tìm hay tự nghĩ.
Làm trọn phiếu trong phiên này: mở PR nháp, làm, tự kiểm bằng trình duyệt ở 1.440 và 390 px, điền Bàn giao, bỏ nháp và xin duyệt.
Kết thúc bằng: liên kết PR, ô Nghiệm thu nào chưa đạt, câu hỏi cho TL nếu có.
```

Duyệt một PR web: dùng khối dưới, bằng một phiên khác phiên đã làm.

```text
Bạn duyệt PR của phiếu P-W02 ở repo nguyenvanhoang0/Lilikan. Không phải phiên đã làm PR này.
Đọc docs/web/README.md, docs/web/tai-nguyen/README.md và tệp phiếu docs/phieu/P-W02-*.md.
Mở sản phẩm bằng trình duyệt thật ở 1.440 và 390 px, năm chủ đề, giảm chuyển động, tắt JavaScript. Kiểm từng ô Nghiệm thu và mục 4 đến 7 của README web, nhất là: không nói điều app chưa làm được, không gọi mạng, đủ tương phản.
Không sửa mã, không gộp. Đăng một Review: dòng đầu «Đạt» hoặc «Cần sửa», rồi các mục Chặn, Nên sửa kèm cách tái hiện.
Phần đẹp hay xấu để chủ dự án chọn, chỉ nêu lỗi nhìn thấy được.
```
