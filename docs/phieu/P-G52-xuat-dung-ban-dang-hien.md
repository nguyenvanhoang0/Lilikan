# P-G52 · Xuất Markdown ở Soạn thảo lấy đúng bản đang hiện, và nói rõ là bản nào

- **Tạo lúc** 2026-12-31 08:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Xuất Markdown.
- **Bản sửa của** Không có. [Đối chiếu mục đích 31/12 7:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0712-phien-ban.md), MD-245. TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md). TL sửa 31/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1330.md). TL sửa 31/12 theo mô phỏng [#1684](https://github.com/nguyenvanhoang0/Lilikan/pull/1684). TL sửa 1/1 theo mô phỏng [#1702](https://github.com/nguyenvanhoang0/Lilikan/pull/1702). MD-345 ở [đối chiếu mục đích 1/1 8:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0817-phien-ban.md). [đối chiếu mục đích 2/1 12:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1212-tien-do-dang.md), MD-428. TL sửa 2/1 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1330.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Mô phỏng** #1702 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-F63](P-F63-soan-thao-sat-mep-bot-tang.md) đã gộp #1521); **Mở khóa** [P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md)

## Mục lục đọc

**11 mục · khoảng 4.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G52`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/export/snapshot.rs` | dòng 31–148 | 31–148 | 383 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/export/snapshot.rs` | dòng 310–460 | 310–460 | 555 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/export/mod.rs` | dòng 46–136 | 46–136 | 369 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/export/mod.rs` | dòng 150–270 | 150–270 | 407 |
| 5 | `app/src/app/StudioPage.svelte` | dòng 1238–1410 | 1238–1410 | 788 |
| 6 | `app/src/app/StudioPage.svelte` | dòng 1731–1945 | 1731–1945 | 1.057 |
| 7 | `src-tauri/src/import_export.rs` | dòng 41–158 | 41–158 | 278 |
| 8 | `crates/lilikan-core/src/foundation/n4_versions/relocation.rs` | dòng 15–55 | 15–55 | 199 |
| 9 | `app/src/lib/features/command-palette/studio-commands.ts` | dòng 90–120 | 90–120 | 72 |
| 10 | `crates/lilikan-core/src/foundation/n2_library/update.rs` | dòng 105–125 | 105–125 | 110 |
| 11 | `crates/lilikan-core/src/foundation/n2_library/update.rs` | dòng 326–406 | 326–406 | 325 |

## Mục tiêu

Bản chính là v1, đang viết v2. Bấm ⋯ › «Xuất Markdown…» ở Soạn thảo: tệp có đúng chữ v2 đang hiện, thẻ báo «v2 · 012-Bến sớm.md». Nay Sao chép ra v2 mà Xuất ra v1, không câu nào nói; tác giả gửi nhầm bản cho biên tập viên.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; Sao chép rồi Xuất từ cùng menu | hai bản chữ trùng byte |
| 2 | Đang viết bản chính | như nay |
| 3 | Khung bản cũ hay một mốc đứng **một mình** | xuất đúng bản đó, thẻ ghi tên bản hoặc giờ của mốc; có hai khung thì theo ca 3b |
| 3b | Hai khung cùng mở: bản đang viết ở khung Chính, bản đã xác nhận ở khung Phụ (Kho › «Mở bản đã lưu»). Nay mọi lối chép đều ra **bản đang viết** hoặc cả cửa sổ, nên đem đăng nhầm bản (MD-428) | khung bản cũ có «Sao chép cả bản» và «Xuất bản này…» cạnh «So sánh với bản đang viết»; ⋯ tài liệu vẫn là của khung viết. Chép còn chữ nghiêng, đậm; thông báo nêu tên bản: «Đã chép v1 · đã xác nhận sẵn sàng» |
| 3c | Ctrl+A rồi Ctrl+C khi con trỏ ở khung đọc; cả khung viết của kho chỉ đọc | chỉ chữ của khung đó, không tên nút, không bản bên cạnh |
| 4 | Còn chữ chưa lưu | lưu xong mới xuất |
| 5 | Xuất ở trang Truyện, trang Quyển, Cài đặt | bản chính như nay |
| 6 | Tệp trùng tên đã có ở đích, là bản chính xuất hôm trước | hỏi thay như nay, câu hỏi nói «Tệp đang có khác nội dung»; không tự đè |
| 7 | Mốc không thuộc Doc của Chương; đã bị dọn | `input.invalid` ở `revision_id`; `notfound.object` |
| 8 | Gửi lại cùng `op_id`, cùng và khác `revision_id` | một kết quả; `conflict.state` |
| 9 | Xuất hỏng, gõ thêm một câu, bấm «Thử lại» | lưu rồi xuất **bản mới nhất** đang hiện; gửi lại vì chưa có trả lời, hay sau câu hỏi thay tệp, thì giữ đúng bản cũ. Lưu không được thì không xuất, báo như Sao chép Markdown |
| 10 | Khung đang ghi là bản dịch | lệnh Xuất mờ, chú giải «Chưa xuất được bản dịch», ở cả ⋯ và Bảng lệnh; Sao chép vẫn chạy. Lệnh đã mờ từ P-F89, còn thiếu chú giải |

## Phạm vi sửa

`app/src/lib/features/versions/` (`MarkCommands.svelte`, `VersionPane.svelte`; ca 3b, 3c), `app/src/lib/editor/` (ca 3c); `crates/lilikan-core/src/foundation/n1_vault/export/`, `n4_versions/` (phân biệt mốc đã dọn với mốc của tài liệu khác), `n2_library/update.rs` (một trường) và bộ thử; `src-tauri/src/` (chuyển tham số); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `vault_export`, `lib_doc_place_get`, phiếu cho phép); `app/src/lib/bridge/`, `app/src/app/StudioPage.svelte` và một tệp mới cạnh nó cho phần sao chép, xuất, `app/src/lib/features/command-palette/` (ca 10), `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- Ca 3b: nơi mở khung truyền kèm **tên đầy đủ** của bản («v1 · đã xác nhận sẵn sàng»); `versions/` không tự đọc Tiến độ.
- **Sao chép và Xuất dùng chung một hàm** lấy tài liệu và `revision_id`, theo khung mà dải khung đang ghi (ca 6b của [P-F63](P-F63-soan-thao-sat-mep-bot-tang.md)).
- `vault_export` nhận thêm `revision_id`, **chỉ** ở phạm vi Chương, phạm vi khác mà gửi thì `input.invalid`; vắng thì bản chính như nay. Biên nhận trả lại `revision_id` đã dùng để [P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md) ghim đúng bản.
- Tên tệp giữ như nay, không thêm «v2»: số của phiên bản chỉ có nghĩa trong app. Dòng chú trong menu và thẻ ghi tên bản.
- Lệnh và bản chép lưu cho lượt xuất lại không đổi: xuất lại cả Truyện sau đó vẫn theo bản chính.
- Xuất cả Truyện, Quyển theo bản nào khi đang viết dở v2 là câu 7 ở [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md), không thuộc phiếu này.
- Ca 10: `lib_doc_place_get` trả thêm vai của tài liệu (`role_code`), vì nay bản dịch và Doc chính trả giống nhau. Chú giải ở ⋯ dùng `detail` sẵn có. Tên bản («v2») lấy từ `ver_list`. Ca 6 giữ câu hỏi thay tệp đang có, vốn đã nói «nội dung khác».
- `role_code` chỉ thêm ở nhánh Chương của `LibDocPlaceGetRes`; nhánh bản thảo giữ nguyên.
- [P-F70](P-F70-tim-ra-chuc-nang-va-tro-giup.md) (#1588) sửa cùng `StudioPage.svelte`, `command-palette/`: bên gộp sau lấy `main`.
- Ca 8: `revision_id` nằm trong phần so lượt gửi lại ở `import_export.rs`.
- Biên nhận xuất trả bản đã dùng (`revision_id`) cho **từng** Chương trong tệp, không chỉ khi xuất một Chương: [P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md) ca 10 cần.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; chuột, bàn phím.
- **Ngoài miền:** xuất bản dịch; bản thảo rời.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi định dạng Markdown.

## Bàn giao

Điền trước khi mở PR.
