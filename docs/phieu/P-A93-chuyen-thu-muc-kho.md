# P-A93 · Chuyển thư mục kho sang chỗ khác: lõi, và «Chuyển kho…» ở Cài đặt

- **Tạo lúc** 2026-12-29 18:22 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu.
- **Bản sửa của** Không có. Gộp P-E77 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Chủ dự án chốt 29/12 18:17, câu 3 của [đối chiếu mục đích 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md): tạo sẵn kho ở lần đầu thì phải đổi chỗ được về sau. KHO-03, [đặc tả 02/12 §5](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#kho). TL sửa 30/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1930.md). TL sửa 31/12 theo duyệt [#1522](https://github.com/nguyenvanhoang0/Lilikan/pull/1522). TL sửa 31/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0930.md). Ca 7b là nơi duy nhất nhận việc nơi lưu trùng thư mục kho; P-G59 đã bỏ ca trùng.

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E90](P-E90-noi-lai-thu-muc-kho.md) đã gộp #1522); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 3.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A93`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/folder.rs` | dòng 27–169 | 27–169 | 596 |
| 2 | `src-tauri/src/vault/relink.rs` | dòng 1–145 | 1–145 | 546 |
| 3 | `src-tauri/src/backup.rs` | dòng 241–399 | 241–399 | 409 |
| 4 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 97–106 | 97–106 | 298 |
| 5 | `docs/thiet-ke/van-ban/F7-Xoa-Quyen-gop-ho-so.md` | dòng 153–163 | 153–163 | 163 |
| 6 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 20–48 | 20–48 | 177 |
| 7 | `app/src/lib/features/settings/RestoreDialog.svelte` | dòng 1–233 | 1–233 | 505 |
| 8 | `app/src/lib/features/transfer/export-session.ts` | dòng 1–104 | 1–104 | 457 |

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
| 7b | Tác giả từng chọn **đúng thư mục kho** làm nơi sao lưu, rồi nối lại hay dời kho sang chỗ mới | nơi sao lưu về theo thư mục kho mới, không giữ đường dẫn cũ: chỗ cũ có thể là thư mục của kho khác |
| 8 | Kho chỉ đọc; thư mục cũ đang mất | `vault.read_only`; dẫn sang nối lại hoặc dựng lại |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/rebuild/` (hàm chuyển) và bộ thử; `src-tauri/src/backup.rs`, `vault/relink.rs`, `main.rs` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh ở Hợp đồng, phiếu cho phép); tệp sinh. Không migration. `app/src/lib/features/library/LibraryPage.svelte` (nút «Đổi chỗ…»). Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- `vault_move_preview` (query): dung lượng, số Truyện, số bản thảo độc lập, chỗ trống ở đích, số tệp lạ ở lại, lý do không chuyển được.
- `vault_move` (mutation, việc nền): `op_id`, đích; tiến độ và hủy qua `vault_job_status`, `vault_job_cancel`; biên nhận có đường dẫn mới và cũ.
- Chép vào thư mục tạm cạnh đích, kiểm từng tệp theo SHA-256, đổi tên vào chỗ, rồi đổi `vault_info` và sổ kho như `vault/relink.rs`.
- Nối nút «Đổi chỗ…» ở dòng chỗ đặt kho của Thư viện ([P-E78](P-E78-lan-dau-mo-app-viet-ngay.md)); P-E78 chưa gộp thì để P-E78 nối.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07, MHT-09, MHT-10, MHT-11; 20 GB.
- **Ngoài miền:** chuyển bản làm việc; ổ mạng; đưa chỗ cũ vào Thùng rác (màn làm, nếu có).

## Phần 2 · Cài đặt › Dữ liệu: «Chuyển kho…» có xem trước (từ P-E77 cũ)

### Mục tiêu

Ở Cài đặt › Dữ liệu, tác giả bấm «Chuyển kho…», chọn `D:\Viết\Lilikan`. Hộp ghi «1,8 GB · 3 Truyện, 7 bản thảo độc lập · ổ đích còn 120 GB». Bấm Chuyển, thẻ việc nền chạy; xong thì mục Kho hiện đường dẫn mới và có nút mở thư mục cũ.

### Phạm vi sửa

`app/src/lib/features/settings/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/backup-settings.spec.js`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

### Hợp đồng

- Hộp mở sau khi chọn thư mục; mọi lý do không chuyển được của `vault_move_preview` hiện ở hộp kèm «Chọn thư mục khác…».
- Đóng thẻ việc nền không hủy việc; Hủy là nút riêng, nói rõ kho vẫn ở chỗ cũ. Mỗi lượt một `op_id`, Thử lại dùng lại.
- Xong thì nói thư mục cũ **còn nguyên**, kèm «Mở thư mục cũ». Hai lựa chọn «Tự xóa sau», «Thùng rác» của F7 chưa làm, ghi Chỗ lệch.
- Kho chỉ đọc, thư mục đang mất: nút mờ kèm lý do.

### Miền hỗ trợ

- Trong miền: MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** xóa thư mục cũ.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, có điểm ngắt ở từng bước.
- [ ] Phần 2: Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím; hủy giữa chừng; lỗi rồi Thử lại.
- [ ] Phần 2: **Người kiểm:** chuyển kho thật giữa hai ổ trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Xóa thư mục cũ.

## Bàn giao

Điền trước khi mở PR.
