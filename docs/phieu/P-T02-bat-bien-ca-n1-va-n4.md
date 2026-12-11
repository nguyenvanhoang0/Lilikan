# P-T02 · Bất biến, bảng ca và dòng MHT cho N1 (nhiều bản sao dữ liệu) và N4 (hệ tệp Windows)

- **Làn** TL · **Bước** Đợt 2 · **Cỡ** M · **Hạng** TL · **Trạng thái** dang_lam · **Nhận** lethihaha
- **Cần có trước** —; **Mở khóa** P-A15, P-A16, P-A17 (N1, N4), P-C13 và mọi phiếu Cơ chế N1 hoặc N4 về sau. N1 làm trước N4 (hạn PR nháp 12/12, N1 trước)

## Mục lục đọc

**9 mục · khoảng 5.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-T02`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | Các nhóm | 11–31 | 715 |
| 2 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | Hiệu chỉnh so với bản tổng hợp gốc | 32–38 | 177 |
| 3 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | Việc làm trước cho mỗi nhóm | 39–55 | 232 |
| 4 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 5.4. Giao dịch an toàn với tệp ảnh | 282–288 | 299 |
| 5 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.2. Kho chỉ mục tách khỏi kho nghiệp vụ | 329–349 | 810 |
| 6 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.3. Tự sao lưu, nhất quán và dung lượng đỉnh | 539–552 | 624 |
| 7 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 553–568 | 723 |
| 8 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–35 | 1.308 |
| 9 | `docs/phieu/P-A14-dong-ho-va-diem-ngat-cho-bo-thu-rust.md` | Bảng ca | 32–44 | 239 |

Mục 9 chỉ là mẫu cách viết bảng ca của phiếu Cơ chế. Ngoài bảng, đọc các đoạn đặc tả 15 §4 bước 3 và §6 mục "Schema, sao lưu và tính tương thích" (`docs/hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md`) mà nhóm ca biên trích.

## Mục tiêu

Trước phiếu Cơ chế đầu tiên của N1 và của N4, đặc tả có một bảng bất biến và một bảng ca cho mỗi nhóm, kèm dòng MHT; phiếu chỉ dẫn tới bảng đó, không viết lại. Kiểm bằng cách: người duyệt đọc từng bất biến và không tìm ra đầu vào hiểu được hai cách (`phieu-viec.md` mục Quyết định của TL).

## Nội dung phải viết

Đặt ở **Đặc tả 17, mục mới 7.5 "Nhiều bản sao dữ liệu và hệ tệp Windows: bất biến và bảng ca"** (hai bảng con N1, N4). Mỗi dòng bất biến kèm một ví dụ số "đầu vào → kết quả", và định nghĩa ngay thuật ngữ mới ("bản chính", "mốc nhất quán", "bản hoàn chỉnh"…).

**N1.** Phải trả lời được, mỗi câu một bất biến (gợi ý, người viết sửa theo đặc tả):
- Sau một ngắt giữa năm tệp SQLite và chỉ mục FTS, tệp nào là sự thật và tệp nào dựng lại được; mở kho lần sau làm gì với từng tệp lệch.
- Sao lưu chụp năm tệp không cùng thời điểm: điểm nhất quán là gì, chụp dở thì bản chụp có hợp lệ không.
- Khôi phục mốc và đổi bản chính: thứ tự ghi các tệp, điểm nào ngắt thì lùi, điểm nào thì tiếp.
- Xóa ảnh khi revision cũ còn trỏ: điều kiện được xóa, ảnh mồ côi dọn lúc nào.
- Bộ đếm cộng dồn lệch đếm lại: lệch tới đâu thì dựng lại, dựng lại có đổi lịch sử đã báo không.

**Bảng ca N1.** Hàng: sự kiện (sao lưu, khôi phục mốc, đổi bản chính, xóa ảnh, đếm lại). Cột: điểm ngắt (trước ghi, giữa các tệp, sau ghi chưa đóng dấu), tiến trình khác đang ghi, tệp bị khóa. Mỗi ô một kết quả. Điểm ngắt chỉ dùng tên đã có trong P-A14; ô cần giả lập khóa, đầy, chậm ghi **hạ tầng: P-A21**.

**N4.** Bất biến cho: đường dẫn quá 260 ký tự; tên có dấu và phân biệt hoa thường; symlink và junction; kho trong OneDrive hoặc Dropbox; diệt virus khóa tệp lúc đổi tên hay checkpoint; rút USB giữa ghi; đĩa đầy; tệp chỉ đọc. Bảng ca N4: hàng là thao tác (mở, ghi, đổi tên, checkpoint, sao lưu), cột là tình huống hệ tệp. Mỗi ô: thành công, thử lại có hạn rồi lỗi `io.*` (mã do P-T01 đặt), hoặc từ chối mở; luôn nêu trạng thái bản hoàn chỉnh sau đó.

**Dòng MHT.** Thêm MHT-07 trở đi vào `docs/quy-trinh/mien-ho-tro.md` (số kế tiếp; không dùng lại số nào). Phải chốt trong và ngoài miền cho: kho trong thư mục đồng bộ (OneDrive, Dropbox), đĩa đầy và tệp chỉ đọc (đặc tả 15 §4 bước 3 đòi giữ bản hoàn chỉnh, miền hiện chưa có dòng), đường dẫn dài, symlink và junction, ổ rút giữa ghi. Mỗi dòng ghi hành vi khi ngoài miền (báo lỗi, không hỏng dữ liệu).

## Phạm vi sửa

`docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` (chỉ thêm mục 7.5), `docs/quy-trinh/mien-ho-tro.md` (chỉ thêm dòng), mô tả PR. Không sửa mục có sẵn trừ một dòng liên kết tới mục 7.5. Không chạm mã.

## Hợp đồng

Không đổi. Mã lỗi `io.*` dùng tên P-T01 đặt; nếu thiếu thì ghi **Cần chốt** trỏ P-T01, không tự đặt.

## Dữ liệu

Không.

## Miền hỗ trợ

- Trong miền của phiếu: các dòng MHT mới ở trên là đầu ra, người viết đề xuất, chủ dự án chốt khi duyệt PR.
- Ngoài miền: nhập từ tệp ngoài (N9), nâng phiên bản schema (N8), hiệu năng kho lớn (N7).
- **Cần chốt** (người viết đề xuất mặc định, ghi rõ ở PR): kho trong OneDrive hoặc Dropbox có trong miền không (đề xuất: trong miền với kho đã đồng bộ xong và đóng; ngoài miền khi đang đồng bộ, báo cảnh báo lúc mở).

## Tiến độ

- [x] Bất biến N1 (PR nháp trước, 12/12)
- [x] Bảng ca N1
- [x] Bất biến và bảng ca N4
- [x] Dòng MHT
- [ ] Chạy bộ kiểm; ghi Bàn giao

## Nghiệm thu

- [ ] Mỗi bất biến có ví dụ số và không dùng thuật ngữ chưa định nghĩa
- [ ] Mỗi ô bảng ca có đúng một kết quả; không ô nào ghi "tùy"
- [ ] Mỗi ô cần hệ tệp giả lập lỗi ghi rõ phụ thuộc P-A21
- [ ] Dòng MHT mới đủ trong miền, ngoài miền và hành vi khi ngoài miền
- [ ] Hai bộ kiểm đặc tả và mọi `tools/check_*.py` đạt; `check_phieu_doc.py --fix` không báo lỗi

## Không làm

Không viết mã hay bộ thử; không viết phiếu A15–A17 (phiếu riêng dẫn tới mục 7.5); không đặt mã lỗi hay số.

## Bàn giao

(Người làm điền: đã đọc, đã xong, kiểm, còn mở, tiêu hao; **Câu hỏi cho chủ dự án** nếu có.)
