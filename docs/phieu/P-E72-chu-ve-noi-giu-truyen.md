# P-E72 · Chữ về nơi giữ truyện nói đúng: bản đang viết ở máy, thư mục kho giữ bộ tệp

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** màn Chưa mở kho, Cài đặt › Dữ liệu.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md), MD-01. Đổi cách đặt nơi sao lưu ở [P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) (chủ dự án chốt 29/12 18:17).

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Thẳng · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E72`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/i18n/vi.json` | dòng 44–75 | 44–75 | 247 |
| 2 | `app/src/lib/i18n/vi.json` | dòng 726–751 | 726–751 | 176 |
| 3 | `app/src/lib/i18n/vi.json` | dòng 834–845 | 834–845 | 74 |
| 4 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 95–106 | 95–106 | 300 |

## Mục tiêu

Tác giả đọc màn Chưa mở kho hay Cài đặt › Dữ liệu thì biết: chữ đang viết nằm ở máy này, còn thư mục kho là nơi đặt bộ tệp mang đi được. Nay app ghi «Kho là thư mục giữ các Truyện, Wiki và bản sao lưu của bạn», trong khi thư mục đó trống tới lần sao lưu đầu; người chép nó sang máy mới sẽ mất truyện.

## Phạm vi sửa

`app/src/lib/i18n/vi.json`; các ca đọc đúng những câu này trong `app/tests/`; `app/src/lib/features/settings/SettingsPage.svelte` chỉ khi câu cần đường dẫn; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

| Khóa | Câu mới |
|---|---|
| `shell.vault.empty_description` | Lilikan giữ bản đang viết trên máy này. Thư mục kho là nơi đặt bộ tệp mang đi được của bạn. Chọn thư mục kho có sẵn, hoặc tạo kho mới ở chỗ bạn muốn. |
| `settings.vault.description` | Nơi đặt bộ tệp mang đi được. Bản đang viết nằm trong dữ liệu của Lilikan trên máy này. |
| `settings.backup.destination_description` | Nên chọn ổ khác với ổ đang chứa dữ liệu của Lilikan để chống hỏng ổ. Thư mục OneDrive, Dropbox không nhận làm nơi lưu. |

- Chưa có thế hệ sao lưu nào thì mục Kho có thêm một câu: «Chưa có bản sao lưu nào ở đây.»
- Rà mọi câu khác trong `vi.json` nói thư mục kho chứa truyện, hay gọi nơi lưu phải «khác ổ với kho»; sửa cho khớp, liệt kê ở Bàn giao.
- A19, B4 còn câu cũ: ghi Chỗ lệch, không sửa bản sao thiết kế.

## Miền hỗ trợ

- Trong miền: 1.440 và 1.100 px; sáu chủ đề.
- **Ngoài miền:** đổi nơi lưu mặc định; chuyển kho.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ba câu ở bảng hiện đúng ở hai màn; có và chưa có bản sao lưu.
- [ ] Không còn câu nào nói bản thảo nằm trong thư mục kho.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Cách mở kho ([P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md)).

## Bàn giao

Điền trước khi mở PR.
