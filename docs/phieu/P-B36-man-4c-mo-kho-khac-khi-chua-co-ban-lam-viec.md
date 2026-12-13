# P-B36 · Màn 4c: Mở kho khác… khi chưa có bản làm việc

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** dang_lam · **Nhận** Nam349256 (Codex)
- **Cần có trước** [P-B22](P-B22-man-chua-mo-kho-theo-a19.md) (màn Chưa mở kho, quyền giữ lượt mở, lệnh `vault_last_get`); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B36`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao. Phiếu UI/UX: mở thêm bảng A19 trên canvas gốc.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | Màn Chưa mở kho | 147–172 | 258 |
| 2 | `docs/phieu/P-B22-man-chua-mo-kho-theo-a19.md` | Đã chốt (12/12, thu hẹp 4c sau Dừng vá vòng 3, TL, chủ dự án chọn) | 42–49 | 339 |

Ngoài bảng: Bàn giao của P-B22 (tên tệp màn 4c sau khi gộp, cách giữ quyền lượt mở, hai hàm mở hộp chọn ở `app/src/lib/bridge/vault.ts`); `docs/quy-trinh/mien-ho-tro.md` MHT-05, MHT-06, MHT-07.

## Mục tiêu

Màn 4c (`vault.not_found` hoặc thư mục kho `missing`) khi **chưa có bản làm việc mở được** không còn là ngõ cụt: có nút chính **Mở kho khác…** nhận focus đầu, cạnh liên kết **Mở thư mục cha**. Khi bản làm việc đã mở được thì giữ **Để sau, vẫn viết**. **Chỉ chỗ mới…** vẫn thuộc P-A17.

Ví dụ: kho A trên ổ rời bị mất, ứng dụng khởi động ở 4c. Bấm Mở kho khác… rồi Hủy → vẫn ở 4c, đích và liên kết vẫn trỏ A, focus về nút Mở kho khác…, không có lệnh `vault_open` nào. Bấm lại, chọn kho B → một lệnh mở B với `op_id` mới; mở được thì vào Thư viện của B.

## Đã chốt (12/12, TL; chủ dự án chọn tách sau Dừng vá vòng 3 của P-B22)

- **Nút chính.** Chưa có bản làm việc: **Mở kho khác…** là nút chính và nhận focus đầu; liên kết **Mở thư mục cha** giữ nguyên, trỏ đích `last_attempt`. Đã có bản làm việc: giữ **Để sau, vẫn viết** như P-B22; không thêm Mở kho khác… ở nhánh này.
- **Dùng nguyên luồng hiện có.** Cùng hộp chọn và lệnh `vault_open` như 4a và 4b của P-B22 (chọn thư mục đã đăng ký thì mở kho đó, thư mục chưa đăng ký đi qua luồng dựng của P-B11). Không thêm lệnh Tauri, không đổi hợp đồng, không đổi mã lỗi. Cần lệnh mới thì dừng và hỏi.
- **Quyền giữ lượt mở của P-B22 (ca B1) áp dụng cho nút này.** Trong lúc hộp chọn đang mở, các nút khác của 4c không gửi IPC; chỉ phản hồi của lượt đang giữ quyền mới đổi màn.
- **Hủy hộp chọn.** Ở lại 4c, đích `last_attempt` không đổi, focus về nút Mở kho khác…, 0 lệnh `vault_open`.
- **Chọn kho B.** Một lệnh mở B với `op_id` mới (không dùng lại `op_id` của lượt lỗi A). Mở thành công vào Thư viện của B. Mở lỗi thì màn lỗi tương ứng (4b hoặc 4c) trỏ đích B.
- **Khung tạm.** Như P-B22: dựng theo bản sao A19 trong `docs/thiet-ke/`, ghi phiên bản canvas đã chép vào Bàn giao; ca đo vị trí và kích thước, phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md).

## Phạm vi sửa

`app/src/app/` (màn 4c do P-B22 dựng), `app/src/lib/i18n/vi.json`, `app/tests/`. Không chạm `src-tauri/`, `crates/`, kiểu TS sinh ra, `lenh_nen_v0.toml`.

## Hợp đồng

Không đổi.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: kho cục bộ bị mất thư mục hoặc ổ rời chưa cắm; đường dẫn tiếng Việt có dấu, dài (MHT-07); gửi lại cùng `op_id` khi lượt chưa trả kết quả (MHT-06).
- **Ngoài miền:** kho trên ổ mạng; hai ứng dụng cùng chọn một kho; thư mục kho B bị đổi tên giữa lúc hộp chọn đóng và lệnh mở chạy (kết quả theo lỗi của `vault_open`, không kiểm riêng).

## Tiến độ

- [ ] Nút Mở kho khác… ở 4c khi chưa có bản làm việc, focus đầu
- [ ] Hủy hộp chọn và chọn kho B: ca 2
- [ ] Ca Playwright đo vị trí và kích thước 4c hai nhánh; ảnh chụp đính vào PR (khung tạm)
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Ca 1: kho A mất thư mục trước khi bản làm việc mở → 4c có **Mở kho khác…** nhận focus đầu; liên kết Mở thư mục cha trỏ thư mục cha của A và dùng được; nút viết tiếp khóa
- [ ] Ca 2a: hủy hộp chọn → vẫn 4c, đích vẫn là A, focus về Mở kho khác…, 0 lệnh `vault_open`
- [ ] Ca 2b: chọn B → đúng 1 lệnh mở B với `op_id` mới, khác `op_id` của lượt lỗi A; mở thành công thì vào Thư viện của B
- [ ] Ca 2c: lượt mở B lỗi `vault.locked` → 4b trỏ B, Thử lại giữ `op_id` của lượt B
- [ ] Ca 3: bản làm việc A đã mở, thư mục bộ tệp báo `missing` → **Để sau, vẫn viết** đưa vào Thư viện A; không có nút Mở kho khác… ở nhánh này
- [ ] Ca: trong lúc hộp chọn mở, Thử lại hoặc liên kết khác không gửi IPC (quyền giữ lượt của P-B22)
- [ ] Ca: bàn phím tới đủ các nút; nút chính nhận focus đầu; cửa sổ 360×600 với đường dẫn dài vẫn thấy Cài đặt và Trợ giúp
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Luồng **Chỉ chỗ mới…** (F7, `vault_folder_relink` của P-A17); lệnh Tauri mới; tách ý định Mở kho và Tạo kho mới; thay đổi 4a và 4b.

## Bàn giao

(Người làm điền khi xong)
