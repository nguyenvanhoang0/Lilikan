# P-C56 · CI chạy đợt gộp và phiếu đã Đạt trước, phiếu thường nhường chỗ

- **Tạo lúc** 2027-01-02 20:21 (UTC+07:00)
- **Ảnh hưởng đến** Thứ tự chạy CI của mọi PR; đợt gộp vào `main` sớm hơn nên PR đã Đạt ít bị lỗi thời.
- **Bản sửa của** Không có. Chủ dự án giao 2/1 20:19: ưu tiên CI cho các phiếu gộp trước; lượt nào đang chạy thì cho chạy nốt. TL đo trên các lượt CI từ 29/12 tới 2/1.

- **Làn** C · **Bước** Đợt 3 (dọn CI) · **Cỡ** M · **Hạng** Thường · **Dấu** CI · **Trạng thái** san_sang · **Nhận** —
- **Gấp** (chủ dự án 2/1 20:19: CI cho phiếu gộp trước)
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C56`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `.github/workflows/kiem.yml` | dòng 1–62 | 1–62 | 318 |
| 2 | `tools/ci_scope.sh` | dòng 1–60 | 1–60 | 478 |
| 3 | `docs/quy-trinh/cong-cu/hang_viec.py` | dòng 140–200 | 140–200 | 471 |

## Mục tiêu

Đợt gộp vừa đẩy lên lúc 20 máy đều bận và sáu PR thường đang xếp hàng trước nó. Nay đợt phải chờ cả sáu PR đó. Sau phiếu này, các lượt đang chạy vẫn chạy hết, nhưng máy nào trống thì đợt gộp nhận trước; sáu PR kia tự chạy tiếp khi đợt đã có đủ máy, không ai phải bấm gì.

## Số đo

| Cách chia máy, mô phỏng lại các lượt ngày 1/1 và 2/1 | Gấp và đợt gộp, trung vị | Phiếu thường, trung vị |
|---|---|---|
| Đến trước chạy trước, 20 job | 128 phút | 100 phút |
| Gấp và đợt gộp trước | 67 phút | 111 phút |

Mô phỏng chậm hơn thực tế (nhóm trên thật là 102 phút), chỉ dùng để so hai dòng. 10 % phiếu thường chờ lâu nhất tăng từ 160 lên 232 phút, nên có ca 6.

## Thứ tự

1. Đợt gộp (`lam/TL-ghep-dot-*`) và PR gắn nhãn `gộp-trước`.
2. PR đã có kết luận Đạt mà CI chưa xong.
3. Phiếu có dòng **Gấp** hoặc mã P-U.
4. PR còn lại, lượt nào tạo trước đứng trước.
5. PR chưa Đạt mà đang xung đột với đợt gộp đang chờ: 64 % số lượt như vậy về sau phải chạy lại, các lượt khác khoảng 46 %.

## Bất biến

1. Không bao giờ hủy lượt đã có một job nặng bắt đầu chạy.
2. Lượt bị rút luôn được chạy lại mà không cần người. Bộ điều phối lỗi, tắt hay hết hạn mức API thì CI chạy như nay.
3. Chỉ đụng lượt `pull_request` của `kiem.yml`. Không đụng `main`, `bo-cai.yml`, lượt chạy tay, PR có nhãn `giữ-ci`.
4. Lượt bị rút không bao giờ được hiểu là CI đỏ hay CI xanh.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | rút các lượt nhóm thấp hơn **chưa có job nặng nào chạy**, từ cuối hàng lên, vừa đủ cho đợt; đợt nhận máy trống kế tiếp |
| 2 | Lượt thấp hơn đã chạy một trong năm job nặng | để nguyên cả lượt |
| 3 | Hàng chờ vơi: mọi lượt nhóm trên đã có máy | chạy lại các lượt bị rút theo Thứ tự, không quá số máy trống |
| 4 | PR bị rút có commit mới, đóng, gộp hay về nháp | bỏ dấu, không chạy lại lượt cũ |
| 5 | Còn máy trống, hoặc không có lượt nhóm trên nào đang chờ | không rút gì |
| 6 | Một lượt đã bị rút hai lần, hoặc đã chờ quá 2 giờ từ lúc xin duyệt | không rút nữa |
| 7 | `hang_viec.py` gặp PR đang bị rút | «CI chưa xong», không phải «CI đỏ»; `tiep` không trả PR về người làm |
| 8 | Hai lượt điều phối cùng lúc; API lỗi giữa chừng; lượt vừa rút thì job đầu bắt đầu | một lượt chạy một lúc; lượt sau đọc lại từ đầu và chạy lại thứ còn mang dấu |
| 9 | Lượt rút xong mà chạy lại bị GitHub từ chối | bình luận một lần ở PR và ghi vào nhật ký, `hang_viec.py gop` in ở dòng CHỜ TL |
| 10 | Công cụ chạy với `--thu` | chỉ in sẽ rút và chạy lại gì, không đổi gì |

## Phần 1 · Thử trước

Tài liệu GitHub không nói rõ `GITHUB_TOKEN` có chạy lại được một lượt hay không. Dựng một workflow thử trên nhánh của phiếu: rút một lượt của chính PR này rồi chạy lại bằng `GITHUB_TOKEN` có `actions: write`. Không được thì **dừng**, ghi câu trả lời của GitHub vào Câu hỏi cho TL, không đổi sang khóa cá nhân.

## Phần 2 · Bộ điều phối

- `tools/ci_queue.py`: phần chọn lượt là hàm thuần nhận danh sách lượt, trả việc phải làm; bộ thử `tools/test_ci_queue.py` chạy trên dữ liệu chép từ API. Phần gọi API tách riêng.
- `.github/workflows/dieu-phoi.yml`: chạy khi một lượt `kiem.yml` được tạo hay xong, cộng lịch 15 phút để bù khi lỡ sự kiện. Một job, dưới 30 giây, `concurrency` một nhóm.
- Dấu «đang bị rút» là nhãn `chờ-máy` trên PR.
- Chạy `--thu` một ngày trong nhật ký trước khi bật thật; bảng so «sẽ rút» với thực tế vào Bàn giao.

## Phạm vi sửa

`tools/ci_queue.py`, `tools/test_ci_queue.py`, `.github/workflows/dieu-phoi.yml`, `.github/workflows/kiem.yml` (chỉ bước chạy bộ thử mới), `docs/quy-trinh/cong-cu/hang_viec.py` (ca 7, 9). Không mã app, không lõi.

## Hợp đồng

- Lượt chạy lại dùng đúng commit cũ; không tạo commit, không kéo `main`.
- [P-C51](P-C51-pr-chi-chay-ca-lien-quan.md) sửa cùng `kiem.yml`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: tới 60 lượt đang mở cùng lúc; trần 20 và 40 job.
- **Ngoài miền:** chừa riêng một máy cho việc gấp (một lượt cần 5 đến 9 job, mô phỏng không nhanh hơn).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bớt ca thử; hủy lượt đang chạy.

## Bàn giao

Điền trước khi mở PR.
