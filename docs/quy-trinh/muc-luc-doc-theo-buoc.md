# Lilikan · Mục lục đọc theo bước

- **Tạo lúc** 2026-12-08 16:30 (UTC+07:00)
- **Ảnh hưởng đến** [phien-code.md](phien-code.md) §1 (đọc theo mục lục); [phieu-viec.md](phieu-viec.md) mục Mục lục đọc; prompt các giai đoạn trên trang quản lý phiếu. Kiểm bằng [tools/check_phieu_doc.py](../../tools/check_phieu_doc.py).
- **Bản sửa của** Không có.

Mỗi bước của một phiếu đọc hai mục lục: mục lục của **bước** (quy trình, ở tệp này) và mục lục của **phiếu** (đặc tả, ở đầu tệp phiếu). Cả hai chỉ đích danh từng phần, không phải cả tệp, và ghi tổng số mục ở đầu để người đọc biết đã đủ chưa.

```sh
python3 tools/check_phieu_doc.py --print-step <bước>   # phần quy trình của bước
python3 tools/check_phieu_doc.py --print <mã-phiếu>    # phần đặc tả của phiếu
```

Đọc đủ cả hai rồi mới làm. Cần đọc thêm phần ngoài mục lục thì ghi phần đó và lý do vào Bàn giao (người làm) hoặc báo cáo duyệt (người duyệt); phần nào bị cần thêm nhiều lần thì đưa vào mục lục. Cột Dòng, Chữ do `--fix` điền.

## bat-dau · Bắt đầu phiếu

**12 mục · khoảng 3.200 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `AGENTS.md` | Quy tắc cứng | 29–40 | 272 |
| 2 | `AGENTS.md` | Lệnh | 41–51 | 85 |
| 3 | `AGENTS.md` | Nhánh, commit, PR | 52–56 | 43 |
| 4 | `docs/quy-trinh/phien-code.md` | 1. Bắt đầu | 9–23 | 312 |
| 5 | `docs/quy-trinh/phien-code.md` | 2. Trước khi sửa | 24–29 | 69 |
| 6 | `docs/quy-trinh/phien-code.md` | 3. Trong phiên | 30–37 | 119 |
| 7 | `docs/quy-trinh/phien-code.md` | 4. Trước khi kết thúc | 38–52 | 121 |
| 8 | `docs/quy-trinh/phien-code.md` | 5. Bàn giao | 53–58 | 62 |
| 9 | `docs/quy-trinh/quy-uoc-ma.md` | 1. Ngôn ngữ | 9–52 | 582 |
| 10 | `docs/quy-trinh/quy-uoc-ma.md` | 4. Chú thích | 75–81 | 101 |
| 11 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–35 | 1.308 |
| 12 | `docs/quy-trinh/mien-ho-tro.md` | Cách dùng | 36–40 | 78 |

Phiếu chạm `crates/` hay `src-tauri/` đọc thêm `quy-uoc-ma.md` mục `3. Rust`; phiếu chạm `app/` đọc thêm mục `5. TypeScript và Svelte`. Hai mục này nằm ở bước `ma-rust` và `ma-ts`.

## ma-rust · Phần thêm khi sửa Rust

**1 mục · khoảng 300 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/quy-uoc-ma.md` | 3. Rust | 63–74 | 302 |

## ma-ts · Phần thêm khi sửa TypeScript, Svelte

**1 mục · khoảng 200 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/quy-uoc-ma.md` | 5. TypeScript và Svelte | 82–91 | 191 |

## tiep-tuc · Tiếp tục phiên dừng giữa chừng

**5 mục · khoảng 700 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `AGENTS.md` | Quy tắc cứng | 29–40 | 272 |
| 2 | `AGENTS.md` | Lệnh | 41–51 | 85 |
| 3 | `docs/quy-trinh/phien-code.md` | 3. Trong phiên | 30–37 | 119 |
| 4 | `docs/quy-trinh/phien-code.md` | 4. Trước khi kết thúc | 38–52 | 121 |
| 5 | `docs/quy-trinh/phien-code.md` | 5. Bàn giao | 53–58 | 62 |

## duyet-1 · Duyệt chéo vòng 1

**14 mục · khoảng 4.000 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `AGENTS.md` | Quy tắc cứng | 29–40 | 272 |
| 2 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–13 | 35 |
| 3 | `docs/quy-trinh/duyet-pr.md` | 2. Phạm vi | 14–19 | 54 |
| 4 | `docs/quy-trinh/duyet-pr.md` | 3. Dữ liệu | 20–26 | 80 |
| 5 | `docs/quy-trinh/duyet-pr.md` | 4. Hợp đồng | 27–32 | 58 |
| 6 | `docs/quy-trinh/duyet-pr.md` | 4b. Quy ước mã | 33–38 | 55 |
| 7 | `docs/quy-trinh/duyet-pr.md` | 5. Hành vi | 39–45 | 118 |
| 8 | `docs/quy-trinh/duyet-pr.md` | 6. Bàn giao | 46–50 | 40 |
| 9 | `docs/quy-trinh/duyet-pr.md` | 7. Phân mức và các vòng duyệt | 51–124 | 1.448 |
| 10 | `docs/quy-trinh/duyet-pr.md` | 8. Tiêu chuẩn theo loại phiếu, gộp sớm, đóng băng quy ước | 125–145 | 251 |
| 11 | `docs/quy-trinh/quy-uoc-ma.md` | 7. Khi duyệt | 97–99 | 44 |
| 12 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–35 | 1.308 |
| 13 | `docs/quy-trinh/mau-duyet.md` | Báo cáo duyệt | 22–47 | 190 |
| 14 | `docs/quy-trinh/mau-duyet.md` | Ca tái hiện | 48–60 | 75 |

## duyet-2 · Duyệt vòng 2 trở đi

**4 mục · khoảng 3.000 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/duyet-pr.md` | 7. Phân mức và các vòng duyệt | 51–124 | 1.448 |
| 2 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–35 | 1.308 |
| 3 | `docs/quy-trinh/mau-duyet.md` | Báo cáo duyệt | 22–47 | 190 |
| 4 | `docs/quy-trinh/mau-duyet.md` | Ca tái hiện | 48–60 | 75 |

## sua-gop-y · Sửa theo góp ý

**6 mục · khoảng 2.500 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `AGENTS.md` | Quy tắc cứng | 29–40 | 272 |
| 2 | `AGENTS.md` | Lệnh | 41–51 | 85 |
| 3 | `docs/quy-trinh/phien-code.md` | 4. Trước khi kết thúc | 38–52 | 121 |
| 4 | `docs/quy-trinh/phien-code.md` | 6. Sửa sau khi duyệt | 59–67 | 172 |
| 5 | `docs/quy-trinh/quy-uoc-ma.md` | 1. Ngôn ngữ | 9–52 | 582 |
| 6 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–35 | 1.308 |

## sua-loi · Sửa lỗi phát sinh sau khi gộp

**6 mục · khoảng 800 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `AGENTS.md` | Quy tắc cứng | 29–40 | 272 |
| 2 | `AGENTS.md` | Lệnh | 41–51 | 85 |
| 3 | `AGENTS.md` | Nhánh, commit, PR | 52–56 | 43 |
| 4 | `docs/quy-trinh/phien-code.md` | 3. Trong phiên | 30–37 | 119 |
| 5 | `docs/quy-trinh/phien-code.md` | 4. Trước khi kết thúc | 38–52 | 121 |
| 6 | `docs/quy-trinh/phien-code.md` | 6. Sửa sau khi duyệt | 59–67 | 172 |

## ghi-tra-loi · Ghi câu trả lời của chủ dự án vào tài liệu

**4 mục · khoảng 800 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/AGENTS.md` | toàn tệp | 1–15 | 249 |
| 2 | `docs/quy-trinh/chi-duong.md` | Luôn đọc | 9–17 | 73 |
| 3 | `docs/quy-trinh/chi-duong.md` | Theo phần | 18–39 | 446 |
| 4 | `AGENTS.md` | Nhánh, commit, PR | 52–56 | 43 |

## dong-phieu · Đóng phiếu sau khi gộp

**2 mục · khoảng 100 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/phieu-viec.md` | Trạng thái | 14–17 | 47 |
| 2 | `AGENTS.md` | Nhánh, commit, PR | 52–56 | 43 |

## viet-phieu · Viết phiếu mới (chủ dự án hoặc điều phối)

**3 mục · khoảng 800 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/phieu-viec.md` | Mẫu | 18–62 | 381 |
| 2 | `docs/quy-trinh/phieu-viec.md` | Mục lục đọc | 63–76 | 250 |
| 3 | `docs/quy-trinh/phieu-viec.md` | Quy tắc | 77–84 | 213 |
