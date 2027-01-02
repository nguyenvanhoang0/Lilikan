# P-K48 · Neo cảnh: cắt cuối cảnh này, đầu cảnh kia rồi dán, hoàn tác và nối đoạn trong một lượt lưu

- **Tạo lúc** 2027-01-02 08:39 (UTC+07:00)
- **Ảnh hưởng đến** Cảnh giữ chỗ trong bài.
- **Bản sửa của** Không có. Mục Nên sửa ở báo cáo duyệt [#1886](https://github.com/nguyenvanhoang0/Lilikan/pull/1886). TL sửa 2/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0730.md). Tách từ [P-C53](P-C53-don-sau-cac-dot-02-01.md).

- **Làn** A · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G63](P-G63-canh-giu-cho-bon-ca-con-lai.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K48`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-G63-canh-giu-cho-bon-ca-con-lai.md` | dòng 18–60 | 18–60 | 714 |
| 2 | `docs/phieu/P-G36-canh-giu-cho-theo-hai-dau.md` | dòng 18–70 | 18–70 | 966 |

## Mục tiêu

Cắt câu cuối của cảnh hai cùng câu đầu của cảnh ba, dán thành đoạn mới, lưu; rồi hoàn tác và nối vào đoạn trên trong **một** lượt lưu. Nay cảnh hai giữ luôn chữ của cảnh ba mà không có việc nào báo.

## Bất biến

1. Một cảnh không bao giờ nhận chữ của cảnh khác mà không báo (Bất biến 1 của [P-G63](P-G63-canh-giu-cho-bon-ca-con-lai.md)).
2. Các ca đã đạt của P-G36, P-G63 không đổi kết quả.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | hai cảnh giữ đúng chữ của mình; không chắc thì cảnh đó vào «Cần gắn lại» |
| 2 | Như ca 1, dán sang Chương khác | — | như ca 1 |
| 3 | Bộ thử chuỗi ngẫu nhiên có thêm bước cắt, dán, hoàn tác, nối đoạn | — | 2.000 chuỗi, không chuỗi nào trái Bất biến 1; ghi hạt giống ở Bàn giao |
| 4 | Chương 20.000 tiếng, 40 cảnh | — | thời gian lưu không tăng quá 10%; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/anchor/` và bộ thử. Không migration, không lệnh, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Viết ca 1 đỏ trước. Sửa luật phải nêu luật mới ở Bàn giao, kèm ca nào của P-G36, P-G63 bảo vệ nó.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05.
- **Ngoài miền:** đoán ý tác giả khi dán chữ từ ngoài app.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hộp Gắn lại ([P-F67](P-F67-can-xu-ly-mo-dung-cho.md)).

## Bàn giao

Điền trước khi mở PR.
