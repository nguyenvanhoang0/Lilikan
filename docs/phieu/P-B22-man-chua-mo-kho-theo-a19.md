# P-B22 · Màn Chưa mở kho theo canvas A19

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md) (câu `vault.locked` mới); chốt các dòng **Cần chốt trước `san_sang`** dưới · **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B22`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao. Phiếu UI/UX: mở thêm bảng A19 trên canvas gốc.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | Màn Chưa mở kho | 147–172 | 258 |
| 2 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Bàn giao › khối B05-R3. | 68–68 | 77 |
| 3 | `app/src/app/VaultStatusPage.svelte` | toàn tệp | 1–122 | 297 |

## Mục tiêu

Thay trang trạng thái tạm hiện nay bằng màn Chưa mở kho theo canvas A19 mục 4 (B05-R3). Thanh điều hướng chỉ còn Cài đặt và Trợ giúp.

1. **4a · Chưa mở kho nào** (hủy hộp chọn, lần đầu dùng): giải thích kho là gì, nút Mở kho… (chính) và Tạo kho mới…; dòng "Kho lần trước: <đường dẫn> · Mở lại" nếu có.
2. **4b · Kho đang bị một chương trình khác giữ** (`vault.locked`): Thử lại (chính, giữ `op_id`), Mở kho khác…, liên kết Mở thư mục kho.
3. **4c · Không thấy thư mục kho** (`vault.not_found` hoặc thư mục `missing`): Chỉ chỗ mới… (chính), Để sau, vẫn viết.

Ví dụ: kho `D:\Viết\Kho Lilikan` bị OneDrive giữ → 4b; đóng OneDrive, bấm Thử lại → mở kho, vào Thư viện.

## Đã chốt (11/12, TL)

- **"Chỉ chỗ mới…" ở 4c.** **Chốt: v0 chỉ có "Để sau, vẫn viết" và liên kết mở thư mục cha;** nút Chỉ chỗ mới chờ phiếu A17 (`vault_rebuild_folder`), theo quyết định mặc định 11/12.
- **Khung tạm.** Chế độ khung tạm ([phien-code.md](../quy-trinh/phien-code.md) §1, 11/12): tài khoản không mở được canvas nhận được phiếu này. Dựng theo bản sao A19 mục 4 trong `docs/thiet-ke/` (canvas `1796799738-66d6`), ghi phiên bản đã chép vào Bàn giao. Nghiệm thu bằng ca đo vị trí và kích thước; phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md).

## Cần chốt trước `san_sang`

- **"Kho lần trước" ở 4a. Chốt 11/12 chiều (TL, chủ dự án đồng ý), thay mặc định sáng cùng ngày:** không thêm thiết lập N6 và không thêm mã. Dòng này đọc **sổ đăng ký kho** trên máy (MHT-05): mục có `open_seq` lớn nhất. Sổ đã ghi đường dẫn chuẩn hóa và `folder_exists` ở mỗi lượt mở thành công, nên không có nơi lưu thứ hai để hai nguồn lệch nhau. Ví dụ: sổ có `open_seq` 7 (D:\Viết\Kho Lilikan) và 5 (E:\Cũ) → hiện "Kho lần trước: D:\Viết\Kho Lilikan · Mở lại". Mục lớn nhất có `folder_exists = false` → không hiện dòng ở 4a (kho đó đi qua màn 4c). Sổ trống → không hiện dòng. Phiếu C14 chỉ còn là lệnh đọc (tên lệnh ghi ở `lenh_nen_v0.toml` khi viết phiếu), nên phiếu này vẫn chờ C14.

## Phạm vi sửa

`app/src/app/`, `app/src/lib/i18n/vi.json`, `app/tests/`

## Hợp đồng

Không đổi.

## Dữ liệu

Không đổi: "kho lần trước" đọc sổ đăng ký kho có sẵn, không thêm bảng, cột hay thiết lập.

## Miền hỗ trợ

- Trong miền: đường dẫn kho tiếng Việt có dấu, dài; ổ đĩa rời chưa cắm.
- Ngoài miền: kho trên ổ mạng.

## Tiến độ

- [ ] 4a, 4b, 4c
- [ ] Ca Playwright đo vị trí và kích thước 4a, 4b, 4c; ảnh chụp đính vào PR (khung tạm)
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Ca: hủy hộp chọn → 4a; `vault.locked` → 4b, Thử lại gửi lại cùng `op_id`; thư mục `missing` → 4c
- [ ] Ca: bàn phím tới đủ các nút; nút chính nhận focus đầu
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Luồng Chỉ chỗ mới đầy đủ (F7, bước 5); tạo kho mới đã có ở P-B11.

## Bàn giao

(Người làm điền khi xong)
