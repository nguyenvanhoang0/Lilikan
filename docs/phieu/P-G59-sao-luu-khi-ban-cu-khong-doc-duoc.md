# P-G59 · Sao lưu: một bản cũ không đọc được vẫn tạo được bản mới; hỏi trạng thái không đọc lại mọi gói

- **Tạo lúc** 2026-12-31 08:50 (UTC+07:00)
- **Ảnh hưởng đến** Sao lưu tự động, Cài đặt, thanh trạng thái.
- **Bản sửa của** Không có. [Kiểm định mã 31/12 7:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0748.md), mục 1, 2, 3.

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N7), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**4 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G59`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 430–580 | 430–580 | 462 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 146–261 | 146–261 | 494 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/backup/runner.rs` | dòng 80–170 | 80–170 | 312 |
| 4 | `src-tauri/src/backup/automatic.rs` | dòng 326–394 | 326–394 | 260 |

## Mục tiêu

USB có một chỗ hỏng, đúng ở tệp của bản sao lưu tuần trước. Tối nay sao lưu vẫn tạo được bản mới; Cài đặt nói «Một bản cũ chưa kiểm được: 24/12». Nay cả lượt dừng vì bản cũ đó, và tối nào cũng dừng ở đúng chỗ ấy. Mở app với 24 Truyện thì trạng thái sao lưu hiện ngay, không đọc lại các gói Toàn Thư viện 24 lần.

## Bất biến

1. Bản cũ không đọc được **không bao giờ** bị dọn, không được coi là tốt, không dùng để so trùng.
2. Lỗi của chính nơi lưu (đầy ổ, mất quyền ghi, ổ biến mất) vẫn dừng như nay.
3. Bản mới công bố như nay; số thế hệ không bao giờ trùng, kể cả với bản không đọc được.
4. Màn không nói «đã kiểm» về một bản mới chỉ đọc kê khai.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu: một tệp của bản cũ nhất bị từ chối đọc | — | có bản mới, bản cũ còn nguyên, lượt kết thúc thành công kèm ghi chú |
| 2 | Bản **mới nhất** không đọc được | — | có bản mới với số kế tiếp; coi như nội dung đã đổi |
| 3 | Cả kê khai cũng không đọc được | — | như ca 1; số lấy từ tên thư mục |
| 4 | Giữ tối đa 7 bản mà có 2 bản không đọc được | — | dọn trong các bản đã kiểm; hai bản kia không tính vào 7, không bị xóa |
| 5 | Lần sau đọc lại được | — | trở lại bình thường, hết ghi chú |
| 6 | Nơi lưu mất giữa lúc kiểm bản cũ | ngay sau tệp đầu | dừng, báo mất nơi lưu, không ghi gì |
| 7 | Bản cũ sai băm | — | như nay |
| 8 | Hỏi trạng thái của một Truyện, của Toàn Thư viện | — | chỉ đọc kê khai; phép kiểm đủ chỉ chạy lúc tạo bản và phục hồi |
| 9 | 24 Truyện báo «đã đổi» liền nhau | — | giao diện hỏi lại Toàn Thư viện **một** lần |
| 10 | Truyện không có gì mới | — | không báo «đã đổi» |
| 11 | Phục hồi từ bản chưa kiểm | — | kiểm đủ trước khi phục hồi, như nay |
| 12 | Tác giả tự chọn đúng thư mục kho làm nơi lưu, rồi nối kho sang thư mục mới (P-A93, P-E90) | — | nơi lưu theo sang thư mục kho mới, có một câu báo; không bao giờ ghi vào thư mục cũ nay là bộ tệp của kho khác |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` và bộ thử; `src-tauri/src/backup/`; `crates/lilikan-core/src/common/` (hàm đọc tham số ở Phần 2); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `vault_backup_list`, phiếu cho phép); `app/src/app/App.svelte`, `StudioStatus.svelte`, `app/src/lib/features/settings/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Kèm số đo trước và sau: 24 Truyện, 7 gói Toàn Thư viện ở kho 2 triệu từ, số byte đọc và thời gian lúc mở app.
- Tách «lỗi gần nhất» (`readBackupFailure`) khỏi phép kiểm gói. Kết quả của danh sách thêm trạng thái «chưa kiểm», «chưa kiểm được», «sai».
- Câu của P-A16 «gặp lỗi đọc thì hoãn dọn» còn đúng cho **riêng** bản đó; ghi câu mới ở phiếu đó.
- [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md) làm tăng số lần báo: bên gộp sau lấy `main` và chạy ca 9.

## Phần 2 · Một hàm đọc tham số chung

Bảy tệp ở lõi và `default_parameter` ở vỏ Tauri mỗi nơi tự nhúng, tự phân tích `tham_so_mac_dinh.toml`. Thêm một hàm ở `common/`, phân tích một lần; phiếu này đổi các tệp nó đã chạm (`backup/support.rs`, vỏ Tauri), các tệp khác để phiếu sau. Phiên bản định dạng gói chỉ còn đọc ở một nơi.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07; ổ USB.
- **Ngoài miền:** sửa bản cũ bị hỏng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đúng các chỗ ngắt; ca 1, 2, 9 đỏ trước khi sửa.
- [ ] Bộ thử của P-A16, P-B61, P-E90, P-E94, P-G15 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi số bản giữ lại.

## Bàn giao

Điền trước khi mở PR.
