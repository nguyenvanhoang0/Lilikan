# P-C42 · Bộ thử giao diện chạy trên bản đã đóng gói, không qua máy chủ dựng

- **Tạo lúc** 2026-12-31 08:30 (UTC+07:00)
- **Ảnh hưởng đến** CI, bộ thử giao diện.
- **Bản sửa của** Không có. Chủ dự án chốt 31/12 08:03. Số đo của TL 30/12: 53 ca chạy 137 giây trên máy chủ dựng, 60 giây trên bản đã gói; 1.932 ca tốn 63 phút máy. TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md). TL sửa 1/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1730.md).

- **Làn** C · **Bước** Đợt 3 (hạ tầng) · **Cỡ** L · **Hạng** Thường · **Dấu** CI · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**3 mục · khoảng 400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C42`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/playwright.config.js` | dòng 1–12 | 1–12 | 30 |
| 2 | `app/tests/warm-up.js` | dòng 1–21 | 1–21 | 123 |
| 3 | `.github/workflows/kiem.yml` | dòng 1–60 | 1–60 | 281 |

## Mục tiêu

Mỗi lượt CI, bốn job Giao diện chạy trên bản đã gói bằng `vite build` thay vì `pnpm run dev`: nhanh hơn, ít ca hết giờ vì chờ dựng, và thử đúng thứ tác giả sẽ dùng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bộ thử đầy đủ trên bản đã gói | cùng số ca, cùng kết quả như hôm nay |
| 2 | Ca nạp thẳng `/src/…` (khoảng 148 ca, 53 tệp) | sang nhóm riêng vẫn chạy trên máy chủ dựng, hoặc đổi thành `node --test` khi ca chỉ thử hàm thuần |
| 3 | Ca dùng cầu mẫu, đồng hồ, giữ lệnh của P-B19 | chạy được trên bản gói thử; bản **phát hành** không có một dòng nào của cầu mẫu |
| 4 | Máy người làm, đang sửa một tệp | vẫn chạy được trên máy chủ dựng bằng một cờ, không phải gói lại |
| 5 | Gói lỗi | job đỏ ngay ở bước gói, không chạy ca nào |
| 6 | Ba lượt CI liền trên cùng commit | ghi thời gian từng job trước và sau; số ca chập chờn không tăng |
| 7 | Bỏ một khóa chữ ở `vi.json` | ca của `basic.spec.js` **đỏ** trên bản gói thử; nay cảnh báo thiếu khóa chỉ có khi chạy dev nên ca sẽ xanh nhầm |

## Phạm vi sửa

`app/playwright.config.*`, `app/vite.config.*`, `app/package.json`, `app/tests/`, `main.ts`, `registry.ts`, `router.ts`, `App.svelte`, `translate.ts` ở `app/src/` (chỉ cờ và cách nạp cầu); `.github/workflows/kiem.yml`; `docs/quy-trinh/phien-code.md` (lệnh chạy). Không đổi kỳ vọng ca nào.

## Hợp đồng

- Gói **một** lần rồi các phần cùng dùng; Linux và Windows mỗi bên gói riêng.
- **Một cờ dựng riêng cho bộ thử** thay `import.meta.env.DEV` ở mọi chỗ bộ thử cần: màn mẫu `#/p`, trang catalog, móc `lilikanSample`, cảnh báo thiếu khóa chữ (89 tệp thử dùng các lối này; `vite build` tắt `DEV`, kể cả khi thêm `--mode`).
- `main.ts` đang nạp thẳng `sample-commands` và chọn cầu lúc chạy: đổi hai cầu sang nạp động theo cờ, để bản phát hành bỏ được phần mẫu. Bộ kiểm tìm chuỗi của cầu mẫu trong bản phát hành.
- Bản gói thử ghi vào `app/dist-test`, không vào `app/dist` là chỗ Tauri lấy.
- Sửa `kiem.yml` nên PR chạy đủ hai hệ điều hành: đẩy khi tại máy đã đạt.
- P-B89 (#1275) cũng sửa `kiem.yml`: bắt đầu sau khi PR đó gộp.

## Miền hỗ trợ

- Trong miền: CI Linux, Windows; máy người làm.
- **Ngoài miền:** chạy bộ thử trên cửa sổ Tauri thật.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; bảng thời gian trước và sau ở Bàn giao.
- [ ] Số ca trước và sau bằng nhau, liệt kê ca đã chuyển nhóm.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bớt ca thử.

## Bàn giao

Điền trước khi mở PR.
