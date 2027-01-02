# P-U07 · Bản tiếng Anh cho khung app, Thư viện và vùng viết

- **Tạo lúc** 2027-01-02 10:12 (UTC+07:00)
- **Ảnh hưởng đến** Người dùng giao diện tiếng Anh.
- **Bản sửa của** Không có. Chủ dự án chốt 2/1 10:07: giao diện tiếng Anh có trước beta. TL sửa 2/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1130.md). TL sửa 2/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1230.md).

- **Làn** B · **Bước** Đợt 5 (trước beta) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-U10](P-U10-soat-giao-dien-tieng-anh.md)

## Mục lục đọc

**2 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U07`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thuat-ngu-tieng-anh.md` | dòng 1–83 | 1–83 | 1.010 |
| 2 | `app/src/lib/i18n/vi.json` | dòng 1–120 | 1–120 | 1.124 |

## Mục tiêu

Kệ Truyện, trang Truyện và Quyển, Soạn thảo, tab, Tìm kiếm, Bảng lệnh, Kiểm tra, Phiên bản và Bản dịch nói tiếng Anh tự nhiên. Khoảng 2.000 câu.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mỗi `vi.json` trong Phạm vi | có `en.json` cùng thư mục, đủ mọi khóa, đủ tham số |
| 2 | Từ ở [bảng thuật ngữ](../quy-trinh/thuat-ngu-tieng-anh.md) | dùng đúng, nhất là §3; từ chung chưa có thì thêm hàng vào bảng ngay trong PR, lấy `main` và so bảng trước khi xin duyệt |
| 2b | Câu Anh giống hệt câu Việt | chỉ khi là tên riêng hay phím tắt; kể ở Bàn giao |
| 3 | Câu có số đếm | `{count\|chapter\|chapters}`; không viết «chapter(s)» |
| 4 | Câu về mất chữ, xóa, lưu trữ, sao lưu, phục hồi | đủ điều kiện, đúng mức cảnh báo; **liệt kê riêng ở thân PR** cặp Việt, Anh để người duyệt đọc từng câu |
| 5 | Câu chỉ hiểu được khi thấy màn | mở màn đó rồi mới dịch; không đoán từ khóa |
| 6 | Nhãn nút, tab, cột | ngắn; quá 30% độ dài câu Việt thì ghi ở Bàn giao để P-U10 soi |
| 7 | Câu Việt sai hay tối nghĩa gặp khi dịch | dịch theo nghĩa đúng, ghi ở Bàn giao, không sửa `vi.json` |

## Phạm vi sửa

Chỉ tạo `en.json` ở: `app/src/lib/i18n/` và `app/src/lib/features/` (`resume/`, `studio-tabs/`, `structure/`, `tool-rail/`, `command-palette/`, `writing-checks/`, `versions/`, `translation/`, `scene-forms/`). Được thêm hàng vào `docs/quy-trinh/thuat-ngu-tieng-anh.md`. Không sửa mã, không sửa `vi.json`.

## Hợp đồng

- Làm được ngay, không đợi [P-U05](P-U05-chon-ngon-ngu-giao-dien.md): tệp mới chưa ảnh hưởng app.
- Mỗi thư mục một commit. `main` thêm khóa mới trong lúc làm thì lấy `main` một lần trước khi xin duyệt và dịch nốt.
- Người duyệt đọc **toàn bộ** câu thuộc ca 4 và ít nhất một phần năm số câu còn lại, rải đều các thư mục.

## Miền hỗ trợ

- Trong miền: tiếng Anh Mỹ.
- **Ngoài miền:** chữ của màn mẫu chỉ dùng khi phát triển (`*.sample.*`, `shell/demo/`): không dịch.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Khóa và tham số khớp từng cặp tệp (in kết quả phép so ở thân PR).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Sửa giao diện cho vừa chữ ([P-U10](P-U10-soat-giao-dien-tieng-anh.md)).

## Bàn giao

Điền trước khi mở PR.
