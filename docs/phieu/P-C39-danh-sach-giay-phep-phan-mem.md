# P-C39 · Trợ giúp hiện đủ giấy phép của phần mềm mã nguồn mở đang dùng

- **Tạo lúc** 2026-12-30 03:50 (UTC+07:00)
- **Ảnh hưởng đến** Trợ giúp, bộ cài.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 3:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0310-cai-dat.md), HD-106. P-B77, P-E03 để danh sách này cho phiếu riêng.

- **Làn** C · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**3 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C39`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings-general/HelpGroup.svelte` | dòng 1–129 | 1–129 | 373 |
| 2 | `src-tauri/Cargo.toml` | dòng 1–39 | 1–39 | 100 |
| 3 | `app/package.json` | dòng 1–44 | 1–44 | 97 |

## Mục tiêu

Tác giả mở Trợ giúp, «Giấy phép phần mềm», thấy Tauri, Svelte, Tiptap, SQLite và mọi thư viện đi trong bộ cài, kèm giấy phép. Nay hộp này hiện lại đúng giấy phép của phông chữ.

## Phạm vi sửa

`tools/` (một tệp sinh danh sách và một `check_*.py` nếu cần), `app/public/` (tệp sinh), `app/src/lib/features/settings-general/HelpGroup.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`; `.github/workflows/` chỉ khi phép kiểm cần thêm một bước.

## Hợp đồng

- Sinh từ `Cargo.lock` và `pnpm-lock.yaml`, **chỉ phần đi trong bộ cài**: bỏ thư viện chỉ dùng khi phát triển và thử. Mỗi mục: tên, phiên bản, mã giấy phép, toàn văn; cùng một văn bản thì gộp.
- Tệp sinh được commit. Khóa phiên bản đổi mà danh sách chưa sinh lại thì bộ kiểm đỏ; kiểm không cần mạng.
- Thư viện không ghi giấy phép, hoặc giấy phép ngoài danh sách cho phép: lệnh sinh dừng và nêu tên.
- Tệp có thể dài hàng trăm nghìn chữ: hộp hiện danh sách gọn, bấm một mục mới mở toàn văn; giữ riêng dòng giấy phép phông.
- SQLite đi kèm `rusqlite` và WebView2 ghi tay thành hai mục có nguồn.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; bàn phím.
- **Ngoài miền:** tư vấn pháp lý; trang web ([P-W11](P-W11-trang-du-lieu-lien-he-giay-phep.md)).

## Tiến độ

- [ ] Lệnh sinh và phép kiểm
- [ ] Màn
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi gói trong hai tệp khóa đi vào bộ cài đều có trong danh sách; bớt một mục thì bộ kiểm đỏ.
- [ ] Mở hộp dưới 200 ms trên Linux; đi hết bằng bàn phím.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi thư viện đang dùng.

## Bàn giao

Điền trước khi mở PR.
