# P-U03 · Thay kho hỏng: chữ viết sau bản sao lưu được xuất ra để lấy lại

- **Tạo lúc** 2027-01-01 23:33 (UTC+07:00)
- **Ảnh hưởng đến** Phục hồi khi bản làm việc hỏng, Cài đặt › Dữ liệu.
- **Bản sửa của** Không có. [đối chiếu mục đích 1/1 23:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/2322-giu-ban-thao.md), MD-385.

- **Làn** A · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G72](P-G72-phuc-hoi-du-buoi-viet-cuoi.md); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**4 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U03`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault/restore.rs` | dòng 206–237 | 206–237 | 128 |
| 2 | `src-tauri/src/vault/restore.rs` | dòng 356–446 | 356–446 | 283 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/replace.rs` | dòng 1–70 | 1–70 | 395 |
| 4 | `docs/phieu/P-G11-phuc-hoi-khi-ban-lam-viec-hong.md` | dòng 30–80 | 30–80 | 1.070 |

## Mục tiêu

Ổ sao lưu để quên ở nhà ba tuần. Ổ máy lỗi, Chương 12 không mở được, 40 Chương kia vẫn đọc được. Tác giả bấm phục hồi: kho về đúng chỗ, hộp ghi «9 Chương, 2 bản thảo viết sau bản sao lưu đã được xuất ra Markdown», nút mở đúng thư mục đó. Nay app nói chữ mới «nằm ở bản cũ» nhưng trong app không có lối nào đọc bản đó: ba tuần chữ coi như mất.

## Bất biến

1. Bản cũ không bị ghi vào, không bị sửa: chỉ mở để đọc.
2. Xuất hỏng hay không đọc được gì thì vẫn phục hồi được, và nói đúng là không lấy lại được.
3. Không tự ghép chữ cũ vào kho vừa phục hồi.
4. Không nói «đã cất» hay «đã xuất» khi chưa kiểm là tệp có thật.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | mỗi bài một tệp, đúng chữ mới nhất; tên tệp có số và tên Chương, kèm giờ lưu |
| 2 | Bài không đổi từ bản sao lưu | — | không xuất; so bằng mốc, không so giờ |
| 3 | Chương có trang dữ liệu hỏng | — | xuất các bài khác, nêu tên Chương không đọc được; mốc cũ hơn của chính Chương đó mà đọc được, vẫn mới hơn bản sao lưu, thì xuất mốc ấy |
| 4 | Cả tệp không mở được; bản làm việc không còn | — | «Lilikan không đọc được bản cũ nên không lấy lại được chữ viết sau …»; phục hồi vẫn chạy |
| 5 | Đầy ổ, thư mục chỉ đọc | giữa lượt xuất | nói xuất được mấy trên mấy bài, có «Thử lại» và «Chọn nơi khác…»; phục hồi không bị chặn |
| 6 | App tắt | sau khi xuất, trước khi thay | mở lại làm tiếp, không xuất thành hai bộ |
| 7 | [P-G72](P-G72-phuc-hoi-du-buoi-viet-cuoi.md) đã lấy thêm gói Truyện mới hơn | — | chỉ xuất bài còn mới hơn cả gói đó |
| 8 | Chữ còn trong nhật ký tự lưu, chưa vào mốc | — | nằm trong tệp xuất |
| 9 | Đóng hộp, hôm sau mới nhớ | — | Cài đặt › Dữ liệu còn một dòng «Chữ lấy lại ngày …» có nút mở thư mục, tới khi tác giả bỏ dòng đó |
| 10 | Hai lần hỏng | — | hai thư mục, hai dòng |
| 11 | 3.000 bài mới hơn | — | có tiến độ, không giữ hết trong bộ nhớ |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/rebuild/` (một tệp mới), `n1_vault/export/` (dùng lại chỗ ghi Markdown, không đổi khuôn) và bộ thử; `src-tauri/src/vault/restore.rs`, `vault/`, `backup/`, `jobs.rs` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (kết quả của `vault_backup_restore` và một lệnh đọc danh sách ở ca 9, phiếu cho phép); `app/src/lib/features/settings/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Một hàm chung «xuất bài mới hơn mốc này từ một kho mở chỉ đọc»; [P-G73](P-G73-giu-ban-truoc-khi-nang-cap-kho.md) ca 7c dùng lại.
- Thư mục đặt cạnh bản cất, mỗi lần một thư mục có ngày giờ.
- Chữ: ba câu đang hứa chữ nằm ở bản cũ (`settings.restore.replace.chapter`, `.complete`, `.loss`) đổi theo kết quả thật. Trước khi bấm Phục hồi thì nói «Lilikan sẽ xuất chữ viết sau giờ đó ra Markdown nếu còn đọc được.»

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-07; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** ghép chữ vào kho; cứu Wiki, Timeline, quan hệ từ bản cũ; sửa tệp SQLite hỏng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 8 đỏ trước khi sửa, trên tệp bị làm hỏng thật.
- [ ] **Người kiểm:** làm hỏng một trang của kho thử trên Windows rồi phục hồi.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách phục hồi của P-G11.

## Bàn giao

Điền trước khi mở PR.
