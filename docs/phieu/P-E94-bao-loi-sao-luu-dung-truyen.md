# P-E94 · Thanh trạng thái báo đúng lỗi và giờ sao lưu của Truyện đang viết

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** thanh trạng thái, dòng nhắc ở Thư viện.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 19:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1918-giu-ban-thao.md), MD-12 (mức đỏ). **Làm sớm:** sao lưu hỏng nhiều ngày mà app không nói.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E26](P-E26-noi-viet-tiep.md) đã gộp #1185); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**6 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E94`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/App.svelte` | dòng 955–1000 | 955–1000 | 125 |
| 2 | `src-tauri/src/backup/automatic.rs` | dòng 49–150 | 49–150 | 478 |
| 3 | `src-tauri/src/backup/automatic.rs` | dòng 300–362 | 300–362 | 262 |
| 4 | `app/src/app/StudioStatus.svelte` | dòng 150–227 | 150–227 | 220 |
| 5 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 225–250 | 225–250 | 42 |
| 6 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 76–82 | 76–82 | 163 |

## Mục tiêu

Nơi lưu là ổ USB đã hỏng. Rời trang viết, sao lưu Truyện lỗi: thanh trạng thái ghi «Sao lưu lỗi», bấm vào thấy lý do; Thư viện có cùng câu. Nay thanh chỉ hỏi gói Toàn Thư viện, còn lượt tự động chỉ tạo gói từng Truyện, nên lỗi không hiện ở đâu ngoài Cài đặt.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Truyện khác lỗi, Truyện đang viết đã sao lưu | vẫn báo có lỗi, kèm giờ của Truyện đang viết |
| 3 | Lượt sau của phạm vi lỗi thành công | hết báo lỗi, không phải mở lại Soạn thảo |
| 4 | Chưa từng bấm tay, app đã tự sao lưu Truyện này | có giờ «Lần sao lưu» |
| 5 | Bấm tay cả Thư viện lúc 20:00, app tự sao lưu Truyện lúc 21:00 | giờ là 21:00 |
| 6 | Đang viết bản thảo độc lập | lấy phạm vi của bản thảo đó |
| 7 | Mục «Lần sao lưu» tắt trong cài đặt, đang lỗi | lỗi vẫn hiện |
| 8 | Chưa chọn nơi lưu; thư mục kho đang mất | không gọi là lỗi |
| 9 | Đang sao lưu | không nháy giữa các trạng thái khi lượt ngắn |

## Phạm vi sửa

`src-tauri/src/backup/` (`automatic.rs`, trường mới ở `vault_backup_list`) và bộ thử; `app/src/app/App.svelte`, `StudioStatus.svelte`, `app/src/lib/features/resume/`, `features/library/LibraryPage.svelte` (dòng nhắc), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`; mô tả lệnh ở `lenh_nen_v0.toml` (phiếu cho phép); tệp sinh.

## Hợp đồng

- `VaultBackupListRes` thêm `any_failed`: có phạm vi tự động nào đang lỗi, tên phạm vi lỗi đầu tiên. Không đổi các trường cũ.
- Thanh hỏi phạm vi của tài liệu đang viết; đọc lại sau **mỗi** lượt tự động xong, không chỉ khi mở Soạn thảo hay trở lại cửa sổ.
- Có [P-A92](P-A92-tu-sao-luu-ca-thu-vien.md) thì lỗi của Toàn Thư viện cũng vào `any_failed`.
- Bấm vào mở Cài đặt › Dữ liệu như nay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** thông báo của Windows khi app đang đóng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4, 5 đỏ trước khi sửa, ca 1 qua lõi thật.
- [ ] **Người kiểm:** rút ổ USB làm nơi lưu, rời trang viết.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi lúc nào thì sao lưu.

## Bàn giao

Điền trước khi mở PR.
