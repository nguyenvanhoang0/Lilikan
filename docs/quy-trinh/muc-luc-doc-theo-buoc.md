# Lilikan · Mục lục đọc theo bước

- **Tạo lúc** 2026-12-08 16:30 (UTC+07:00)
- **Ảnh hưởng đến** [phien-code.md](phien-code.md) §1 (đọc theo mục lục); [phieu-viec.md](phieu-viec.md) mục Mục lục đọc; prompt các giai đoạn trên trang quản lý phiếu. Kiểm bằng [tools/check_phieu_doc.py](../../tools/check_phieu_doc.py).
- **Bản sửa của** Không có.

Mỗi bước của một phiếu đọc hai mục lục: mục lục của **bước** (quy trình, ở tệp này) và mục lục của **phiếu** (đặc tả, ở đầu tệp phiếu). Cả hai chỉ đích danh từng phần, không phải cả tệp, và ghi tổng số mục ở đầu để người đọc biết đã đủ chưa.

```sh
python3 tools/check_phieu_doc.py --print-step <bước>   # phần quy trình của bước
python3 tools/check_phieu_doc.py --print <mã-phiếu>    # phần đặc tả của phiếu
```

**Kiểm điều kiện trước, đọc sau.** Mỗi bước bắt đầu bằng bước 0 dưới đây; còn một điều kiện DỪNG thì không đọc tài liệu, không dựng môi trường, chỉ báo lý do.

Đọc đủ cả hai rồi mới làm. Cần đọc thêm phần ngoài mục lục thì ghi phần đó và lý do vào Bàn giao (người làm) hoặc báo cáo duyệt (người duyệt); phần nào bị cần thêm nhiều lần thì đưa vào mục lục. Cột Dòng, Chữ do `--fix` điền.

## Bước 0 · Điều kiện vào bước

```sh
python3 tools/check_phieu_doc.py --gate <bước> <mã-phiếu> [số PR]   # mã thoát 2 là DỪNG
```

Công cụ kiểm phần có trong repo (trạng thái phiếu, phiếu cần có trước, dòng Cần chốt, có mục lục, dấu hiệu UI/UX) và in các lệnh `gh` cho phần nằm trên GitHub. Chạy ở đúng chỗ: bước `bat-dau` trên `main` mới nhất; các bước của PR (`tiep-tuc`, `duyet-ke-hoach`, `duyet-1`, `duyet-2`, `sua-gop-y`) trên nhánh của PR (`gh pr checkout <số PR>` rồi chạy lệnh), vì trạng thái `dang_lam`, `cho_duyet` được đổi trong PR, còn `main` vẫn ghi `san_sang` (làm rõ 11/12 sau P-A21: lượt duyệt kế hoạch chạy cổng trên `main` bị DỪNG oan). **Mọi bước của PR bắt đầu bằng kiểm đúng PR**: số PR trong prompt hay lời giao có thể sai (11/12: prompt P-A21 ghi #148, PR TL đã tạo phiếu, thay vì #155 của người làm); công cụ in sẵn lệnh `gh pr view <số PR> --json number,title,headRefName,state,author`, tên nhánh và tiêu đề phải có mã phiếu, lệch thì DỪNG; `dong-phieu` trên `main` sau khi gộp.

| Bước | Trong repo | Trên GitHub, tự xác nhận |
|---|---|---|
| `bat-dau` | Phiếu `san_sang`; mọi phiếu cần có trước `xong`; không còn dòng **Cần chốt trước `san_sang`**; có Mục lục đọc | Chưa có PR mở của tài khoản khác cho phiếu; phiếu UI/UX: khung tạm (tài khoản nào cũng nhận) hoặc bạn là tài khoản Claude mở được canvas gốc. Đạt thì **khai báo nhận ngay** bằng PR nháp (phien-code.md §1) trước khi đọc |
| `mo-phong` | Phiếu `san_sang` hoặc `cho` (chưa ai làm; phụ thuộc chưa xong vẫn được) | Chưa có PR mở nào cho phiếu, kể cả PR mô phỏng; không cần môi trường (mo-phong-phieu.md) |
| `tiep-tuc` | Phiếu `dang_lam` hoặc `cho_duyet` | Có nhánh hoặc PR nháp của phiên trước |
| `duyet-ke-hoach` | Phiếu `dang_lam` | PR nháp có bình luận kế hoạch chưa được xác nhận |
| `duyet-1` | Phiếu `cho_duyet`, hoặc `xong` trên nhánh `lam/<mã>-sua-…` (phien-code.md §7) | PR không nháp; CI đã chạy xong; chưa có báo cáo vòng 1 của bạn |
| `duyet-2` | Phiếu `cho_duyet`, hoặc `xong` trên nhánh `lam/<mã>-sua-…` (phien-code.md §7) | Có bản sửa sau commit đã duyệt (diff không rỗng); không có Dừng vá đang chờ |
| `sua-gop-y` | Phiếu `cho_duyet`, hoặc `xong` trên nhánh `lam/<mã>-sua-…` (phien-code.md §7) | Có báo cáo Cần sửa mới hơn commit sửa cuối; không có Dừng vá chưa chọn hướng |
| `sua-loi` | Phiếu `xong` | Lỗi tái hiện được |
| `dong-phieu` | Phiếu `cho_duyet` trên `main` | PR đã gộp |

## bat-dau · Bắt đầu phiếu

**12 mục · khoảng 6.800 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `AGENTS.md` | Quy tắc cứng | 29–40 | 317 |
| 2 | `AGENTS.md` | Lệnh | 41–54 | 159 |
| 3 | `AGENTS.md` | Nhánh, commit, PR | 55–59 | 43 |
| 4 | `docs/quy-trinh/phien-code.md` | 1. Bắt đầu | 9–41 | 1.474 |
| 5 | `docs/quy-trinh/phien-code.md` | 2. Trước khi sửa | 42–55 | 326 |
| 6 | `docs/quy-trinh/phien-code.md` | 3. Trong phiên | 56–75 | 793 |
| 7 | `docs/quy-trinh/phien-code.md` | 4. Trước khi kết thúc | 76–101 | 296 |
| 8 | `docs/quy-trinh/phien-code.md` | 5. Bàn giao | 102–110 | 277 |
| 9 | `docs/quy-trinh/quy-uoc-ma.md` | 1. Ngôn ngữ | 9–54 | 618 |
| 10 | `docs/quy-trinh/quy-uoc-ma.md` | 4. Chú thích | 77–83 | 101 |
| 11 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–43 | 2.243 |
| 12 | `docs/quy-trinh/mien-ho-tro.md` | Cách dùng | 44–48 | 115 |

Phiếu chạm `crates/` hay `src-tauri/` đọc thêm `quy-uoc-ma.md` mục `3. Rust`; phiếu chạm `app/` đọc thêm mục `5. TypeScript và Svelte`. Hai mục này nằm ở bước `ma-rust` và `ma-ts`.

## ma-rust · Phần thêm khi sửa Rust

**1 mục · khoảng 400 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/quy-uoc-ma.md` | 3. Rust | 65–76 | 352 |

## ma-ts · Phần thêm khi sửa TypeScript, Svelte

**1 mục · khoảng 300 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/quy-uoc-ma.md` | 5. TypeScript và Svelte | 84–94 | 285 |

## mo-phong · Mô phỏng phiếu chưa làm

**3 mục · khoảng 1.100 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/mo-phong-phieu.md` | 1. Quy tắc | 9–17 | 405 |
| 2 | `docs/quy-trinh/mo-phong-phieu.md` | 2. Prompt giao việc | 18–37 | 375 |
| 3 | `docs/quy-trinh/mo-phong-phieu.md` | 3. Khuôn báo cáo | 38–76 | 346 |

Sau đó đọc như người làm thật ở phiên đầu (`bat-dau`, `ma-rust` hoặc `ma-ts`, mục lục của phiếu) và ghi số mục, số chữ đã đọc vào báo cáo.

## tiep-tuc · Tiếp tục phiên dừng giữa chừng

**5 mục · khoảng 1.800 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `AGENTS.md` | Quy tắc cứng | 29–40 | 317 |
| 2 | `AGENTS.md` | Lệnh | 41–54 | 159 |
| 3 | `docs/quy-trinh/phien-code.md` | 3. Trong phiên | 56–75 | 793 |
| 4 | `docs/quy-trinh/phien-code.md` | 4. Trước khi kết thúc | 76–101 | 296 |
| 5 | `docs/quy-trinh/phien-code.md` | 5. Bàn giao | 102–110 | 277 |

## duyet-ke-hoach · Duyệt kế hoạch của phiếu Cơ chế

**3 mục · khoảng 2.800 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/duyet-pr.md` | Phiếu Cơ chế và PR của TL | 126–131 | 255 |
| 2 | `docs/quy-trinh/phien-code.md` | 2. Trước khi sửa | 42–55 | 326 |
| 3 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–43 | 2.243 |

Đọc thêm mục Bất biến, Bảng ca của phiếu (nằm ngay trong tệp phiếu, `--print` không in).

## duyet-1 · Duyệt chéo vòng 1

**14 mục · khoảng 8.500 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `AGENTS.md` | Quy tắc cứng | 29–40 | 317 |
| 2 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–28 | 818 |
| 3 | `docs/quy-trinh/duyet-pr.md` | 2. Phạm vi | 29–34 | 54 |
| 4 | `docs/quy-trinh/duyet-pr.md` | 3. Dữ liệu | 35–41 | 80 |
| 5 | `docs/quy-trinh/duyet-pr.md` | 4. Hợp đồng | 42–47 | 58 |
| 6 | `docs/quy-trinh/duyet-pr.md` | 4b. Quy ước mã | 48–53 | 55 |
| 7 | `docs/quy-trinh/duyet-pr.md` | 5. Hành vi | 54–60 | 263 |
| 8 | `docs/quy-trinh/duyet-pr.md` | 6. Bàn giao | 61–65 | 40 |
| 9 | `docs/quy-trinh/duyet-pr.md` | 7. Phân mức và các vòng duyệt | 66–186 | 2.746 |
| 10 | `docs/quy-trinh/duyet-pr.md` | 8. Tiêu chuẩn theo loại phiếu, gộp sớm, đóng băng quy ước | 187–248 | 1.298 |
| 11 | `docs/quy-trinh/quy-uoc-ma.md` | 7. Khi duyệt | 100–102 | 46 |
| 12 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–43 | 2.243 |
| 13 | `docs/quy-trinh/mau-duyet.md` | Báo cáo duyệt | 56–89 | 410 |
| 14 | `docs/quy-trinh/mau-duyet.md` | Ca tái hiện | 90–102 | 75 |

## duyet-2 · Duyệt vòng 2 trở đi

**4 mục · khoảng 5.500 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/duyet-pr.md` | 7. Phân mức và các vòng duyệt | 66–186 | 2.746 |
| 2 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–43 | 2.243 |
| 3 | `docs/quy-trinh/mau-duyet.md` | Báo cáo duyệt | 56–89 | 410 |
| 4 | `docs/quy-trinh/mau-duyet.md` | Ca tái hiện | 90–102 | 75 |

## sua-gop-y · Sửa theo góp ý

**6 mục · khoảng 3.900 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `AGENTS.md` | Quy tắc cứng | 29–40 | 317 |
| 2 | `AGENTS.md` | Lệnh | 41–54 | 159 |
| 3 | `docs/quy-trinh/phien-code.md` | 4. Trước khi kết thúc | 76–101 | 296 |
| 4 | `docs/quy-trinh/phien-code.md` | 6. Sửa sau khi duyệt | 111–126 | 299 |
| 5 | `docs/quy-trinh/quy-uoc-ma.md` | 1. Ngôn ngữ | 9–54 | 618 |
| 6 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–43 | 2.243 |

## sua-loi · Sửa lỗi phát sinh sau khi gộp

**7 mục · khoảng 2.100 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `AGENTS.md` | Quy tắc cứng | 29–40 | 317 |
| 2 | `AGENTS.md` | Lệnh | 41–54 | 159 |
| 3 | `AGENTS.md` | Nhánh, commit, PR | 55–59 | 43 |
| 4 | `docs/quy-trinh/phien-code.md` | 3. Trong phiên | 56–75 | 793 |
| 5 | `docs/quy-trinh/phien-code.md` | 4. Trước khi kết thúc | 76–101 | 296 |
| 6 | `docs/quy-trinh/phien-code.md` | 6. Sửa sau khi duyệt | 111–126 | 299 |
| 7 | `docs/quy-trinh/phien-code.md` | 7. Sửa lỗi sau khi gộp | 127–134 | 238 |

## ghi-tra-loi · Ghi câu trả lời của chủ dự án vào tài liệu

**4 mục · khoảng 800 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/AGENTS.md` | toàn tệp | 1–15 | 249 |
| 2 | `docs/quy-trinh/chi-duong.md` | Luôn đọc | 9–17 | 73 |
| 3 | `docs/quy-trinh/chi-duong.md` | Theo phần | 18–39 | 448 |
| 4 | `AGENTS.md` | Nhánh, commit, PR | 55–59 | 43 |

## thiet-ke · Bắt đầu phiếu thiết kế trên canvas

Thay bước `bat-dau` cho phiếu có dấu «UI/UX (thiết kế trên canvas)» (P-T08…P-T21, quyết định 16/12): phiếu không viết mã nên không đọc quy ước mã và lệnh kiểm Rust, TS. Cổng vẫn chạy `--gate bat-dau`.

**3 mục · khoảng 2.100 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `AGENTS.md` | Quy tắc cứng | 29–40 | 317 |
| 2 | `docs/quy-trinh/phien-code.md` | 1. Bắt đầu | 9–41 | 1.474 |
| 3 | `docs/quy-trinh/phien-code.md` | 5. Bàn giao | 102–110 | 277 |

## dong-phieu · Đóng phiếu sau khi gộp

**2 mục · khoảng 200 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/phieu-viec.md` | Trạng thái | 19–22 | 122 |
| 2 | `AGENTS.md` | Nhánh, commit, PR | 55–59 | 43 |

## viet-phieu · Viết phiếu mới (chủ dự án hoặc điều phối)

**8 mục · khoảng 3.600 chữ.**

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/phieu-viec.md` | Mẫu | 42–102 | 631 |
| 2 | `docs/quy-trinh/phieu-viec.md` | Mục lục đọc | 174–187 | 253 |
| 3 | `docs/quy-trinh/phieu-viec.md` | Quy tắc | 188–200 | 416 |
| 4 | `docs/quy-trinh/phieu-viec.md` | Phiếu Cơ chế | 128–148 | 674 |
| 5 | `docs/quy-trinh/phieu-viec.md` | Phiếu UI/UX | 153–163 | 330 |
| 6 | `docs/quy-trinh/phieu-viec.md` | Quyết định của TL | 164–173 | 210 |
| 7 | `docs/quy-trinh/phieu-viec.md` | Hạng phiếu | 103–127 | 412 |
| 8 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | Các nhóm | 11–31 | 715 |
