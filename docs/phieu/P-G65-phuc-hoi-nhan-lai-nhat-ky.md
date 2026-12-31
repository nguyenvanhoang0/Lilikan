# P-G65 · Phục hồi kho trên máy mới thì có lại nhật ký viết

- **Tạo lúc** 2026-12-31 11:15 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu, Hành trình viết.
- **Bản sửa của** Không có. [Báo cáo định kỳ 31/12 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0930.md), mục 1 (đỏ). TL đã tìm trong mã: sao lưu ghi `journal.sqlite3` vào gói, hộp Phục hồi ghi «Có kèm», còn `crates/lilikan-core/src/foundation/n1_vault/rebuild/` không đọc tệp đó. Trái dòng 575 của đặc tả lưu trữ. TL sửa 31/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1130.md). TL sửa 31/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1330.md).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md) đã gộp #1545); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md), [P-G60](P-G60-xoa-toan-bo-nhat-ky-viet.md)

## Mục lục đọc

**4 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G65`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 566–580 | 566–580 | 433 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 260–352 | 260–352 | 305 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 560–580 | 560–580 | 52 |
| 4 | `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql` | dòng 1–30 | 1–30 | 199 |

## Mục tiêu

Máy cũ hỏng. Tác giả cài Lilikan ở máy mới, phục hồi từ USB: truyện về đủ, và Hành trình viết cũng còn 214 phiên, mục tiêu, ba cột mốc, ghi chú phiên như ở máy cũ. Nay truyện về đủ còn nhật ký trống, app không nói gì, dù hộp Phục hồi ghi «Nhật ký cá nhân: Có kèm».

## Bất biến

1. Nhật ký hỏng, thiếu hay sai băm **không** làm hỏng lượt phục hồi truyện; app nói rõ nhật ký chưa về và vì sao.
2. Không bao giờ ghi đè hay trộn vào nhật ký của kho đang viết.
3. Bản sao lưu nguồn không đổi một byte.
4. Hộp không nói «có nhật ký» khi tệp nhật ký thiếu hoặc đã biết là hỏng.
5. Phiên cũ giữ nguyên ngày, giờ, máy ghi; không sinh số của những ngày không viết.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu: vùng dữ liệu của app trống | — | đủ phiên, mục tiêu, cột mốc, ghi chú, Sản lượng bằng máy cũ |
| 1b | Đặt mục tiêu, ghi chú ba phiên, không gõ chữ nào; gói Toàn Thư viện trước **đã quá 24 giờ**; đóng app, rồi phục hồi | — | mục tiêu và ghi chú còn. Giữ nhịp 24 giờ như nay; phần chưa kịp vào gói thì dòng ở ca 1c nói thật. «Thay đổi» chỉ tính mục tiêu, cột mốc, ghi chú, việc ghi tay và phiên có chữ. Gói tạo chỉ vì nhật ký **thay** gói liền trước có cùng nội dung truyện, không đẩy mất gói cũ hơn |
| 1c | Hộp Phục hồi | — | ghi «Nhật ký tới 29/12 17:40» |
| 2 | Kho phục hồi nhận mã kho mới | — | mã trong `journal_info` theo kho mới; mở lại không bị từ chối |
| 3 | Bản không kèm nhật ký (tác giả tắt) | — | hộp ghi «Không kèm»; phục hồi như nay |
| 4 | Nhật ký sai băm, cắt cụt, không đọc được | — | truyện về đủ; kết quả ghi «Nhật ký chưa phục hồi được, còn trong bản sao lưu» kèm lý do |
| 4b | Bản sao lưu có truyện tốt, riêng nhật ký sai băm | — | khi **chọn để phục hồi**: vẫn trong danh sách, kèm dấu «nhật ký hỏng». Khi **so trùng**: chưa đủ, tới nhịp kế thì tạo gói mới có nhật ký tốt dù truyện không đổi. Khi **dọn**: nhường chỗ cho gói lành |
| 4c | Máy mới dò thư mục, tệp nhật ký không còn | — | hộp ghi «Không có nhật ký», không ghi «Có kèm» |
| 5 | Nhật ký do bản app cũ tạo | — | nâng định dạng khi mở, như nhật ký thường |
| 6 | Nhật ký do bản app **mới hơn** tạo | — | như ca 4, lý do nói cần cập nhật app |
| 7 | Bị ngắt; hết ổ đĩa giữa lúc chép nhật ký | trước và sau khi đổi tên tệp | thử lại cùng `op_id` ra một kết quả; không để lại nhật ký dở |
| 7b | Nhật ký hỏng, tắt app ngay sau khi công bố kho, gửi lại cùng `op_id` | sau công bố | vẫn trả đúng lý do nhật ký chưa về |
| 8 | Phục hồi khi máy này đang có kho khác ([P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md)) | — | kho đang viết giữ nhật ký của nó; kho phục hồi có nhật ký riêng |
| 9 | Phiên trong nhật ký trỏ tới bài không có trong gói | — | giữ phiên, ghi như bài đã xóa |
| 10 | Nhật ký 100.000 phiên | — | ghi số đo; tiến độ của lượt phục hồi có tính bước này |
| 11 | Ở máy cũ đang tắt ghi hoạt động cho cả Thư viện, cho một Truyện, hay một Quyển | — | máy mới vẫn tắt ở đúng mức đó, trước khi bộ ghi mở phiên nào |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/rebuild/`, `crates/lilikan-core/src/foundation/n1_vault/storage/` (đổi mã kho trong nhật ký), `crates/lilikan-core/src/foundation/n1_vault/backup/` (đọc nhật ký của gói) và bộ thử; `src-tauri/src/` (lượt phục hồi); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (kết quả phục hồi thêm một trường; danh sách bản sao lưu trả tình trạng nhật ký: không kèm, có, thiếu tệp, hỏng, và giờ ghi cuối; phiếu cho phép); `docs/phat-trien/sqlite/danh_muc_ma.toml` (mã lý do nếu cần); `app/src/lib/features/settings/` (`RestoreDialog.svelte` và câu kết quả), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4), kèm bảng: bảng nào của nhật ký gắn với mã kho, mã máy; đổi hay giữ.
- Chép vào tệp tạm, kiểm băm theo kê khai, đổi mã kho, đóng, rồi mới đổi tên thành tệp thật; dùng lối ghi bền sẵn có.
- Phục hồi **một Truyện** hay nhập gói không đụng nhật ký, như nay.
- [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) dựng lại bản làm việc trên cùng máy: nhật ký tại máy còn thì giữ, không lấy của bản sao lưu.
- Câu «app chưa có đường phục hồi nào đưa nhật ký trở lại» ở P-C31 ca 9 hết đúng: ghi một dòng trỏ sang đây.
- Ít nhất một ca sao lưu rồi phục hồi bằng lệnh thật, đọc lại qua lệnh của Hành trình viết.
- Sổ phục hồi thêm kết quả nhật ký (đã về, không kèm, lý do chưa về), ghi **trước** lúc công bố kho; hàng cũ không có thì đọc là «chưa biết».
- Tách kết quả kiểm gói truyện và kiểm nhật ký ở `src-tauri/src/backup/publications.rs`; phần xét «không có gì mới» ở `publications/coverage.rs`. Thêm `src-tauri/src/backup/` vào Phạm vi.
- Ca 11: nhật ký có khoảng tắt chưa khép ở mức nào thì đặt `journal.enabled` tắt ở mức đó; lựa chọn này nằm ở thiết lập máy nên không đi theo gói.
- Giờ ghi cuối của nhật ký ghi vào `publication.json` lúc tạo gói; gói cũ không có thì ghi theo giờ của bản sao lưu.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-07, MHT-09.
- **Ngoài miền:** trộn nhật ký của hai máy; chọn từng phần nhật ký để lấy.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Lõi, lượt phục hồi
- [ ] Hộp và câu kết quả
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 8 qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** phục hồi trên một máy Windows khác từ USB.

## Không làm

Đồng bộ nhật ký giữa các máy.

## Bàn giao

Điền trước khi mở PR.
