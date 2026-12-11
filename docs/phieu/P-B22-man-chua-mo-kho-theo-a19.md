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

- **"Kho lần trước" ở 4a.** Chưa có chỗ lưu đường dẫn kho mở thành công gần nhất. Đề xuất TL: một thiết lập máy qua N6 (mã thiết lập mới trong `danh_muc_ma.toml`, ghi khi `vault_open` thành công); nếu chưa thêm thì v0 bỏ dòng này. Mặc định 11/12: thiết lập qua N6, mã mới do phiếu C14 (chưa viết), nên phiếu này chờ C14; chủ dự án chọn bỏ dòng ở v0 thì chốt xong và mở ngay sau P-B17.

## Phạm vi sửa

`app/src/app/`, `app/src/lib/i18n/vi.json`, `app/tests/`

## Hợp đồng

Không đổi.

## Dữ liệu

Không đổi (trừ khi chốt thiết lập "kho lần trước").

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
