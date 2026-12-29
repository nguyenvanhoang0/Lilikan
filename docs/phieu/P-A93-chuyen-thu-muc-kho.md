# P-A93 · Chuyển thư mục kho sang chỗ khác: chép, kiểm, rồi mới đổi

- **Tạo lúc** 2026-12-29 18:22 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 18:17, câu 3 của [đối chiếu mục đích 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md): tạo sẵn kho ở lần đầu thì phải đổi chỗ được về sau. KHO-03, [đặc tả 02/12 §5](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#kho).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E76](P-E76-thu-muc-kho-vang-van-viet-duoc.md) (cùng sửa sổ kho và `vault_info`); **Mở khóa** [P-E77](P-E77-man-chuyen-kho.md)

## Mục lục đọc

**5 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A93`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/folder.rs` | dòng 26–175 | 26–175 | 561 |
| 2 | `src-tauri/src/vault/relink.rs` | dòng 1–96 | 1–96 | 277 |
| 3 | `src-tauri/src/backup.rs` | dòng 178–321 | 178–321 | 350 |
| 4 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 97–106 | 97–106 | 298 |
| 5 | `docs/thiet-ke/van-ban/F7-Xoa-Quyen-gop-ho-so.md` | dòng 153–163 | 153–163 | 163 |

## Mục tiêu

Kho ở `C:\Users\Hạnh\Lilikan` có 1,8 GB bản sao lưu. Chuyển sang `D:\Viết\Lilikan`: chép xong, kiểm đủ mọi tệp, rồi kho mới trỏ sang D:. Rút ổ D: giữa chừng thì kho vẫn ở C:, không mất tệp nào.

## Bất biến

1. **Đổi đích là bước cuối và một lần.** Trước bước đó mọi thứ như chưa có gì.
2. Không xóa tệp nào ở chỗ cũ trong phiếu này.
3. Chỉ chép phần Lilikan sở hữu (`backup/`); tệp khác của tác giả ở lại và được đếm để màn nói rõ.
4. Bản làm việc, ID kho, lịch sử, Viết tiếp không đổi.
5. Đang chuyển thì vẫn viết và lưu được; sao lưu tự động chờ tới khi xong.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu, tổng kiểm hai bên bằng nhau |
| 2 | Hủy, rút ổ, hết chỗ, mất điện ở từng bước | đích cũ còn hiệu lực; phần chép dở nhận ra được và dọn ở lượt sau |
| 3 | Đích không trống, đích trong OneDrive, đích nằm trong chỗ cũ, đích chính là chỗ cũ | từ chối trước khi chép, mỗi loại một lý do |
| 4 | Đích đã có bản sao lưu của kho khác | từ chối |
| 5 | Một tệp ở chỗ cũ hỏng | dừng, nêu tệp; không đổi đích |
| 6 | Gửi lại cùng `op_id` sau khi xong; mở lại app sau khi bị ngắt ngay sau bước đổi đích | kết quả cũ; kho ở chỗ mới |
| 7 | Có nơi sao lưu riêng | nơi đó không đổi |
| 8 | Kho chỉ đọc; thư mục cũ đang mất | `vault.read_only`; dẫn sang nối lại hoặc dựng lại |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/rebuild/` (hàm chuyển) và bộ thử; `src-tauri/src/backup.rs`, `vault/relink.rs`, `main.rs` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh ở Hợp đồng, phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- `vault_move_preview` (query): dung lượng, số Truyện, số bản thảo độc lập, chỗ trống ở đích, số tệp lạ ở lại, lý do không chuyển được.
- `vault_move` (mutation, việc nền): `op_id`, đích; tiến độ và hủy qua `vault_job_status`, `vault_job_cancel`; biên nhận có đường dẫn mới và cũ.
- Chép vào thư mục tạm cạnh đích, kiểm từng tệp theo SHA-256, đổi tên vào chỗ, rồi đổi `vault_info` và sổ kho như `vault/relink.rs`.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07, MHT-09, MHT-10, MHT-11; 20 GB.
- **Ngoài miền:** chuyển bản làm việc; ổ mạng; đưa chỗ cũ vào Thùng rác (màn làm, nếu có).

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, có điểm ngắt ở từng bước.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện ([P-E77](P-E77-man-chuyen-kho.md)).

## Bàn giao

Điền trước khi mở PR.
