# P-E94 · Thanh trạng thái báo đúng lỗi và giờ sao lưu của Truyện đang viết

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** thanh trạng thái, dòng nhắc ở Thư viện.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 19:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1918-giu-ban-thao.md), MD-12 (mức đỏ). **Làm sớm:** sao lưu hỏng nhiều ngày mà app không nói. TL thêm ca 15, 16 ngày 30/12 từ Bàn giao của [#1273](https://github.com/nguyenvanhoang0/Lilikan/pull/1273).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1265 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E26](P-E26-noi-viet-tiep.md) đã gộp #1185); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**14 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E94`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/App.svelte` | dòng 1049–1094 | 1049–1094 | 179 |
| 2 | `src-tauri/src/backup/automatic.rs` | dòng 49–150 | 49–150 | 533 |
| 3 | `src-tauri/src/backup/automatic.rs` | dòng 300–362 | 300–362 | 208 |
| 4 | `app/src/app/StudioStatus.svelte` | dòng 156–234 | 156–234 | 255 |
| 5 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 227–252 | 227–252 | 42 |
| 6 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 76–82 | 76–82 | 163 |
| 7 | `src-tauri/src/backup/manual.rs` | dòng 190–259 | 190–259 | 237 |
| 8 | `src-tauri/src/backup/automatic.rs` | dòng 191–222 | 191–222 | 123 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/backup/queue.rs` | dòng 42–55 | 42–55 | 63 |
| 10 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 85–123 | 85–123 | 206 |
| 11 | `app/src/lib/bridge/tauri-backup.ts` | dòng 105–124 | 105–124 | 75 |
| 12 | `src-tauri/src/tests/package_jobs/automatic.rs` | dòng 388–470 | 388–470 | 258 |
| 13 | `app/src/lib/features/settings/backup-text.ts` | dòng 93–131 | 93–131 | 184 |
| 14 | `src-tauri/src/backup/manual.rs` | dòng 78–113 | 78–113 | 118 |

## Mục tiêu

Nơi lưu là ổ USB đã hỏng. Rời trang viết, sao lưu Truyện lỗi: thanh trạng thái ghi «Sao lưu lỗi», bấm vào thấy lý do; Thư viện có cùng câu. Nay thanh chỉ hỏi gói Toàn Thư viện, còn lượt tự động chỉ tạo gói từng Truyện, nên lỗi không hiện ở đâu ngoài Cài đặt.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu; thẻ ở Cài đặt ghi «không thấy nơi lưu», không chỉ «Sao lưu lỗi» |
| 2 | Riêng một Truyện khác lỗi, nơi lưu còn đọc được, Truyện đang viết đã sao lưu | vẫn báo có lỗi, kèm giờ của Truyện đang viết |
| 3 | Lượt sau của phạm vi lỗi thành công | hết báo lỗi, không phải mở lại Soạn thảo |
| 4 | Chưa từng bấm tay, app đã tự sao lưu Truyện này | có giờ «Lần sao lưu» |
| 5 | Bấm tay cả Thư viện lúc 20:00, app tự sao lưu Truyện lúc 21:00 | giờ là 21:00 |
| 6 | Đang viết bản thảo độc lập | lấy phạm vi của bản thảo đó |
| 7 | Mục «Lần sao lưu» tắt trong cài đặt, đang lỗi | lỗi vẫn hiện |
| 8 | Chưa chọn nơi lưu; thư mục kho đang mất | không gọi là lỗi |
| 9 | Đang sao lưu | không nháy giữa các trạng thái khi lượt ngắn |
| 10 | Bản thảo độc lập sao lưu lỗi rồi dời vào Truyện | lượt sau của Truyện xong thì hết báo lỗi |
| 11 | App sao lưu Truyện lúc 21:00, bấm tay cả Thư viện lúc 22:00 | giờ là 22:00 |
| 12 | Đang ở Soạn thảo, lượt nền xong | thanh đổi ngay, không phải rời trang |
| 13 | Bấm sao lưu ở Cài đặt, về Soạn thảo trước khi xong | xong hay lỗi, thanh đổi ngay |
| 14 | Lượt tự động lỗi vì đầy đĩa, sau đó rút ổ | thanh vẫn báo lỗi |
| 15 | App đang tự chụp Toàn Thư viện (21 giây ở 2 triệu từ), mở thẻ sao lưu của một Truyện | hiện ngay kết quả đã chốt gần nhất, không chờ chụp xong |
| 16 | Xem số bản giữ ở Cài đặt | đúng cho từng loại: Truyện 5 bản; Toàn Thư viện theo luật giữ của [P-A92](P-A92-tu-sao-luu-ca-thu-vien.md), khi phiếu đó đã gộp |

## Phạm vi sửa

`src-tauri/src/backup/` (`automatic.rs`, `manual.rs`) và bộ thử ở `src-tauri/src/tests/package_jobs/`; `app/src/lib/features/settings/` (`SettingsPage`, `backup-text.ts`), `app/src/app/studio-status.ts`; `app/src/app/App.svelte`, `StudioStatus.svelte`, `app/src/lib/features/resume/`, `features/library/LibraryPage.svelte` (dòng nhắc), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`; mô tả lệnh ở `lenh_nen_v0.toml` (phiếu cho phép); tệp sinh.

## Hợp đồng

- **Biết lượt tự động vừa xong:** adapter phát sự kiện cửa sổ `lilikan://backup-changed`, không kèm dữ liệu, sau mỗi phạm vi tự động **và** sau lượt bấm tay (xong hay lỗi, ở `manual.rs`); giao diện đọc lại `vault_backup_list`. Không hỏi định kỳ. [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md) dùng lại sự kiện này.
- `VaultBackupListRes` thêm `failure: { scope, title, error: AppError } | null`: lỗi tự động đầu tiên ở **nơi lưu đang dùng**, trả ở cả nhánh lỗi sớm **kể cả khi mã lỗi nay khác mã đã nhớ** (đầy đĩa rồi mới rút ổ), đọc **sau** `backup.status`. Tên lấy qua ca dùng của lõi. `Failure` giữ cả lỗi, gồm `detail`: «không thấy nơi lưu» chỉ nằm ở đó. Lỗi của Toàn Thư viện thì `title` trống, giao diện dùng `settings.backup.library`. Lỗi của Toàn Thư viện ([P-A92](P-A92-tu-sao-luu-ca-thu-vien.md)) cũng vào đây. Không đổi trường cũ.
- **Giờ:** mới hơn giữa phạm vi của tài liệu đang viết và Toàn Thư viện. Nơi lưu không đọc được thì chỉ ghi «Sao lưu lỗi», không ghi giờ. Thư mục kho đang mất thì ẩn lỗi trong lúc tạm dừng.
- **Lỗi không kẹt:** lượt tự động nhận `notfound.*` thì bỏ lỗi của phạm vi đó; `note_moved` bỏ lỗi của bản thảo vừa dời.
- **Bấm vào** mở Cài đặt › Dữ liệu; thẻ sao lưu ở đó nêu lý do của lượt **tự động**, nay chỉ có lý do của lượt bấm tay. Nhiều phạm vi cùng lỗi: chỉ gắn lý do khi `failure.scope` đúng dòng đang hiện (bản thảo độc lập thuộc dòng Toàn Thư viện, như `shown_on`); không đúng thì câu chung.
- **Dòng nhắc ở Thư viện:** khi lỗi thì «Sao lưu lỗi · <tên>», nút «Xem», không có nút ẩn; đã ẩn câu «Chưa có bản sao lưu.» thì câu lỗi vẫn hiện.
- [P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) cũng đổi `VaultBackupListRes`; P-A92, P-E97 sửa `automatic.rs`; [P-E70](P-E70-don-giao-dien-sau-duyet-29-12.md) sửa `StatusBar`: bên gộp sau lấy `main`. Phiếu này nên gộp trước P-E75.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** thông báo của Windows khi app đang đóng.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4, 5 đỏ trước khi sửa, ca 1 qua lõi thật.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1322 đã duyệt Đạt).
- [ ] **Người kiểm:** rút ổ USB làm nơi lưu, rời trang viết.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1322 đã duyệt Đạt.

## Không làm

Đổi lúc nào thì sao lưu.

## Bàn giao

**Trạng thái:** chờ duyệt. Đã đọc 14/14. Kết quả kiểm và bảng ca → bộ thử ở thân PR #1322.

**Cách làm**

- Lõi: `status` không chờ lượt chụp đang chạy, của phạm vi nào cũng vậy; đọc kết quả đã chốt trên đĩa. Lượt đọc đang xếp sau một lượt chụp cũng được thả ra.
- Adapter: `settle` là chỗ duy nhất ghi kết quả một lượt, tay hay tự động. `failure` đọc sau `status`; phạm vi không còn thì bỏ lỗi của nó ngay lúc đọc.
- Giao diện: `studio-status.ts` đọc giờ và lỗi; `App.svelte` đếm sự kiện, thanh và Thư viện đọc lại theo số đó.

**Ngoài Phạm vi sửa:** `crates/lilikan-core/src/foundation/n1_vault/backup/` (ca 15, theo TL trả lời ở #1273; thêm `Backup::scope_title` để lấy tên qua lõi). Không sửa migration, danh mục.

**Kỳ vọng cũ đã đổi:** thanh từng ẩn «Lần sao lưu» khi có lỗi, trái ca 2; nay hiện cả hai. Sửa `resume.test.js`, hai chỗ ở `resume.spec.js`.

**Ghép với P-A92** (vào `main` khi phiếu này gần xong): lượt Toàn Thư viện tự động cũng đi qua `settle` và phát sự kiện; ca 15 thử trên chính lượt đó. Ca 16 thêm dòng «Toàn Thư viện: 2 gói tự động, 5 gói tạo tay» ở Cài đặt, số lấy từ danh mục.

**Câu hỏi cho TL**

1. Phiếu ghi `failure` là lỗi **tự động**, nhưng ca 13 đòi lượt bấm tay lỗi cũng đổi thanh. Đã nhớ cả lỗi bấm tay, chỉ khi ở nơi lưu đang dùng. Giữ vậy không?
2. Mở app khi ổ sao lưu đã hỏng mà không còn gì phải sao lưu thì chưa có lượt nào lỗi, nên thanh chưa báo cho tới lượt kế tiếp. Có cần báo ngay không?

**Chỗ lệch bản sao:** A1.1 có mẫu «Sao lưu lỗi · ổ đích đầy» trên thanh, phiếu chốt chỉ ghi «Sao lưu lỗi». B4 chỉ có «5 gói mỗi Truyện».

**Chưa kiểm:** «không thấy nơi lưu» chỉ có mã trên Windows (P-A23), bộ thử adapter kiểm nhánh đó ở CI Windows. Ô Người kiểm còn chờ.

**Chạm:** nhiều nhất là #1283 (cả ba tầng); rồi #1175 (`automatic.rs`), #1324, #1259, #1262, #1247, #1246, #1313 (thanh trạng thái, Thư viện, vỏ app), #1294, #1295, #1296, #1297, #1314, #1249 (tệp chung): bên gộp sau lấy `main`.

**Tiêu hao:** một phiên; % hạn mức không đo được.

**Đóng phiếu (TL, 30/12):** PR #1322 đã gộp vào `main` qua PR ghép #1368. TL trả lời: (1) giữ, nhớ cả lỗi bấm tay ở nơi lưu đang dùng; (2) không cần báo trước lượt kế tiếp. Hai mục Nên sửa giao [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md).
