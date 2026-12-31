# P-G43 · Phục hồi bản sao lưu cạnh kho đang mở; mở kho khác, đổi qua lại

- **Tạo lúc** 2026-12-30 21:10 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu, [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md), [P-F70](P-F70-tim-ra-chuc-nang-va-tro-giup.md).
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 20:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/2018-giu-ban-thao.md), MD-190 (mức đỏ, TL đã đọc `check_restore` ở `restore.rs` xác nhận) và MD-191. TL sửa 30/12 theo mô phỏng [#1503](https://github.com/nguyenvanhoang0/Lilikan/pull/1503). TL sửa 30/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2130.md). TL chốt 30/12 theo mô phỏng vòng 2 [#1519](https://github.com/nguyenvanhoang0/Lilikan/pull/1519).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Mô phỏng** #1519 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md) đã gộp #1283) ([P-E76](P-E76-thu-muc-kho-vang-van-viet-duoc.md) đã gộp #1248); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**13 mục · khoảng 6.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G43`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault/restore.rs` | dòng 100–294 | 100–294 | 614 |
| 2 | `docs/phieu/P-E71-mo-kho-nhan-ra-ban-sao-luu.md` | dòng 44–95 | 44–95 | 1.172 |
| 3 | `app/src/lib/bridge/sample-backup.ts` | dòng 380–410 | 380–410 | 136 |
| 4 | `src-tauri/src/vault/restore.rs` | dòng 1–99 | 1–99 | 318 |
| 5 | `src-tauri/src/vault.rs` | dòng 42–205 | 42–205 | 660 |
| 6 | `src-tauri/src/vault.rs` | dòng 402–520 | 402–520 | 530 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/restore.rs` | dòng 80–220 | 80–220 | 647 |
| 8 | `src-tauri/src/vault/desktop.rs` | dòng 1–103 | 1–103 | 292 |
| 9 | `app/src/app/App.svelte` | dòng 1335–1515 | 1335–1515 | 826 |
| 10 | `app/src/app/VaultQuestion.svelte` | dòng 1–143 | 1–143 | 382 |
| 11 | `app/src/lib/features/settings/VaultRestore.svelte` | dòng 1–120 | 1–120 | 474 |
| 12 | `app/src/lib/features/settings/backup-text.ts` | dòng 95–206 | 95–206 | 395 |
| 13 | `app/src/app/App.svelte` | dòng 1812–1838 | 1812–1838 | 105 |

## Mục tiêu

Tối qua lỡ xóa vĩnh viễn Chương 14. Sáng nay vào Cài đặt › Dữ liệu, chọn bản sao lưu chiều qua, chọn một thư mục trống: Lilikan dựng xong một kho thứ hai. Mở kho đó, chép Chương 14, rồi quay lại kho đang viết. Nay lần nào cũng báo «Chưa làm được việc này ở trạng thái hiện tại.», và app không có chỗ nào để đổi kho.

## Bất biến

1. Kho đang mở và bản sao lưu nguồn **không đổi một byte nào**.
2. Hai kho trên cùng máy không bao giờ chung mã kho, bản làm việc hay thư mục kho.
3. Bản sao mang mã kho **mới**; ID Truyện, Chương, phiên bản, mốc giữ nguyên.
4. Kho bản sao tự sao lưu vào thư mục của nó, không ghi vào chỗ của kho gốc.
5. Đổi kho đi qua cổng kết phiên sẵn có: chữ chưa lưu thì hỏi trước.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, sao lưu và phục hồi **trên cùng vùng dữ liệu**, qua lệnh thật | kho mới, mã mới, đủ Truyện; Chương 14 đọc được |
| 2 | Phục hồi hai lần từ cùng một gói vào hai thư mục | hai kho, hai mã |
| 3 | Gửi lại cùng việc; app tắt giữa chừng rồi mở lại | một kho; làm nốt hoặc dọn, như nay |
| 4 | Thư mục đích có tệp, trùng thư mục của một kho có sẵn, nằm trong nơi đồng bộ | từ chối trước khi đọc cả gói, câu nói đúng lý do, nút «Chọn thư mục khác…» |
| 4b | Gửi lại đúng việc cũ khi kho đã dựng xong, thư mục nay có tệp | trả kết quả cũ, không báo «thư mục có tệp» |
| 5 | Mã kho của gói đã có trên máy nhưng kho đó hỏng hay mất bản làm việc | `conflict.state` như nay, không cấp mã mới: theo [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) |
| 6 | Phục hồi trên máy chưa có kho của gói | giữ mã kho của gói, như nay |
| 7 | Chọn nơi đặt kho mới | tác giả chọn thư mục **cha**; ô «Tên thư mục kho mới» điền sẵn, kèm ngày giờ của bản sao lưu, sửa được; app tạo thư mục con. Hộp chọn của Windows không nhận tên gợi ý |
| 8 | Xong, bấm «Mở kho mới» rồi muốn về | Cài đặt › Dữ liệu, mục Kho có danh sách các kho trên máy: tên thư mục, lần mở cuối, «Mở»; kho đang mở có dấu |
| 8b | Đang ở kho bản sao | một dải ở đầu Thư viện và ở Soạn thảo: «Đây là bản sao từ bản sao lưu 29/12 17:40.», nút «Về kho đang viết»; ⋯ của dải có «Dùng kho này làm kho chính», bấm thì dải mất |
| 8c | Đóng app khi đang ở kho bản sao, sáng sau mở lại | vào **kho chính**, trừ khi đã bấm «Dùng kho này làm kho chính» |
| 9 | Bấm «Mở kho khác…», chỉ vào thư mục chép từ máy cũ, trên máy đã có một kho | nhận ra bản sao lưu, hỏi và phục hồi, đúng hộp của P-E71 |
| 9b | Như ca 9 nhưng bản sao lưu là của chính một kho đang có trên máy | nút chính vẫn là «Mở kho đang có»; thêm nút phụ «Phục hồi thành kho mới…» |
| 10 | Kho trong danh sách có thư mục đang mất, hoặc tiến trình khác đang giữ | theo màn 4c, theo `vault.locked` như nay |
| 10b | Kho gốc sao lưu ra `E:\Sao luu` | kho bản sao **không** ghi vào đó, không hỏi «Dùng tiếp»; chỉ mang theo thiết lập hiển thị |
| 11 | Bản sao lưu của kho khác nằm cùng thư mục cha | không trộn vào danh sách gói của kho đang mở |
| 12 | Kho mẫu của bộ thử màn | từ chối và cho phép đúng luật của lõi, không luôn thành công |

## Phạm vi sửa

`src-tauri/src/vault/` (`restore.rs`, sổ kho), `src-tauri/src/vault.rs`, `backup.rs`, `main.rs` và bộ thử; `crates/lilikan-core/src/foundation/n1_vault/` (phần phục hồi) và bộ thử; `app/src/lib/features/settings/`, `app/src/app/` (`App.svelte`, `VaultGate.svelte`), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh ở Hợp đồng, phiếu cho phép), `loi.toml` (hai lý do ở Hợp đồng, phiếu cho phép); đặc tả 17 §7 (một câu, giữ nguyên số dòng); tệp sinh; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không migration.

## Hợp đồng

- Sổ đã có mã kho của gói và kho đó mở được thì cấp mã mới, như đường của gói không có mã đang chạy ở `reserve`. Lõi đang chặn đúng ca này ở `rebuild/restore.rs`: gỡ phép so `source_vault_id` với mã kho mới, sửa chú thích của `RestoreRegistry`.
- **«Mở được»:** kho đang mở trong chính tiến trình này thì là được; kho khác thì mở thử chỉ đọc. Không được thì theo ca 5.
- **Kiểm đích trước khi đọc gói:** chỉ đọc `manifest.json` để tính mã băm và tra việc cũ (ca 4b; cùng `op_id` mà gói khác thì vẫn `conflict.state`), rồi mới kiểm thư mục: có tệp, trùng kho đang có trong sổ, nơi đồng bộ. Lý do trả trong `fields`, `reason_key` là, dưới `conflict.state` với trường `vault_folder`, `folder_not_empty` (dùng chung với [P-E90](P-E90-noi-lai-thu-muc-kho.md)) và `folder_in_use`; `backup-text.ts` cho cả hai ra «Chọn thư mục khác…».
- **Ca 7:** lõi đang đòi thư mục đích đã có sẵn (`rebuild/restore.rs`): đổi thành kiểm thư mục cha, qua hết phép kiểm mới tạo thư mục con.
- **Dấu bản sao** ở sổ kho: mã kho gốc và giờ của bản sao lưu. `vault_registry_list` trả kèm `is_current` và `copy_of` { `source_vault_id`, `source_folder`, `backup_utc_ms` }. Lệnh `vault_registry_set_primary` { `op_id`, `vault_folder` } bỏ dấu đó. «Về kho đang viết» mở kho gốc; gốc không còn trong sổ thì mở kho mở gần nhất không mang dấu. Lúc mở app chọn kho mở gần nhất **không** mang dấu; chỉ còn kho mang dấu thì mở nó. Mã kho gốc không còn trong sổ thì bỏ dấu; ổ USB tạm rút thì **không** bỏ.
- `App.svelte` chỉ gắn `VaultRestore` khi chưa vào app: gắn cả khi đang ở trong app, nếu không ca 9 bấm mà không có gì.
- Lệnh đọc mới `vault_registry_list`: các kho đã dựng xong trong sổ, thư mục, lần mở cuối, thư mục còn hay không. Không đọc nội dung kho nào.
- «Mở kho khác…» dùng lại hộp chọn và hộp hỏi của P-E71, không dựng hộp thứ hai. Hai câu «Kho mới đã thêm vào danh sách chọn kho» đổi thành «Kho mới nằm ở Cài đặt › Dữ liệu › Kho.».
- 17 §7: «Dùng cùng ID và mốc theo manifest» thêm vế «phục hồi cạnh kho gốc trên cùng máy thì mã kho là mã mới».
- Khung tạm: P10 (tab Kho và sao lưu), A19 mục 4; danh sách kho và dải ca 8b chưa có trong bản thiết kế, ghi Chỗ lệch.
- [P-F74](P-F74-ctrl-z-hoan-tac-luot-cau-truc.md) nhớ lượt hoàn tác theo Truyện: đổi kho thì danh sách nhớ phải trống, vì hai kho dùng chung ID Truyện.
- [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md), [P-E90](P-E90-noi-lai-thu-muc-kho.md) cùng sửa sổ kho: bên gộp sau lấy `main`. Lối «Đổi sang máy khác» ở Trợ giúp ([P-F70](P-F70-tim-ra-chuc-nang-va-tro-giup.md)) và menu ⋯ của Thư viện ([P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md)) dẫn về mục Kho này.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06, MHT-07; đường dẫn có dấu tiếng Việt; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** mở chỉ đọc kho người khác chia sẻ; ghép hai kho; mở hai kho cùng lúc; đặt tên riêng cho kho.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Lõi và lệnh: ca 1 đến 6, 11
- [x] Màn: ca 7 đến 10, 12
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4, 8c, 9 đỏ trước khi sửa. Ca 1 qua IPC thật, so từng byte kho gốc và gói nguồn trước, sau.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1545 đã duyệt Đạt).
- [ ] **Người kiểm:** trên Windows, đi hết Mục tiêu với kho thật của mình.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1545 đã duyệt Đạt.

## Không làm

Quay kho đang mở về một bản sao lưu cũ; lấy riêng một Truyện từ gói ([P-E28](P-E28-noi-man-nhap-goi.md)).

## Bàn giao

Đã đọc 13/13, thêm dòng «TL báo · bổ sung» trên PR #1545. Phiên 301723-8270, sửa vòng 1 302323-31775, sửa vòng 2 310222-20819.

**Đã có**

- Lõi (`rebuild/restore.rs`): đọc riêng `manifest.json`, tra việc cũ, kiểm đích, rồi mới đọc cả gói; tạo thư mục con sau khi qua hết phép kiểm, lượt hỏng thì bỏ thư mục vừa tạo. `Vault::is_usable` (`storage/probe.rs`) thử kho mà không để lại tệp nào.
- Sổ kho: `copy_of`, `replaced_by`. Kho chính là kho không mang dấu; lúc mở app chọn kho chính mở gần nhất.
- `vault/known.rs`: `vault_registry_list` (thêm `primary_folder`) và `vault_registry_set_primary`.
- Màn: `VaultList.svelte` ở Cài đặt › Dữ liệu › Kho, `VaultCopyStrip.svelte` ở Thư viện và Soạn thảo, bước đặt tên kho mới ở `RestoreDialog.svelte`. Cầu mẫu theo luật của lõi.
- **TL bổ sung 30/12:** đổi kho chính thì dấu chuyển sang kho cũ («Đây là kho cũ, kho chính là …»). Kho cũ có nơi sao lưu riêng thì lệnh trả `ask_backup`, chưa đổi gì cho tới khi tác giả chọn; `take_backup_destination` mang câu trả lời.

**Bộ thử:** `src-tauri/src/tests/side_vault.rs` (ca 1 đến 5, 8 đến 8c, 10b, 11 và phần bổ sung, qua IPC), `storage/probe.rs`, `app/tests/vault-list.spec.js` (ca 4, 7, 8, 8b, 9, 9b, 12). Ca 6 (`a_copied_vault_folder_is_recognized_then_restored`) và ca 10 là ca có sẵn. Ca 1 so từng byte khi kho gốc đóng; khi mở thì so gói nguồn và nội dung.

**Sau duyệt vòng 1:** ca `probing_never_changes_the_workspace` không đọc tệp khóa và `-shm` (Windows khóa cứng khi kho mở; chỉ CI xác nhận được). Hộp chọn không mở được thì báo lỗi; dải mất thì focus về trang.

**Sau duyệt vòng 2:** ca `a_copy_interrupted_before_the_rename_is_finished_on_reopen` chờ lượt dựng chỉ mục rồi thử đổi tên có hạn (Windows không cho đổi tên thư mục còn tệp mở; chỉ CI xác nhận được). Lấy `main` có P-E90, P-F28: màn lỗi mở kho dùng chung `VaultGate`; ca 8b của P-E90 nay thấy đường dẫn mới ở cả dòng thư mục và danh sách kho.

**Chỗ lệch bản sao:** P10 và A19 mục 4 chưa vẽ danh sách kho, dải, hai trường đặt chỗ; ghi ở [nợ hình](../phat-trien/no-hinh/P-G43.md).

**Đổi hành vi cần biết:** thư mục có sẵn bản sao lưu không còn nhận làm thư mục kho mới (ca 4). Ca có sẵn ở `catch_up/restored.rs`, `empty_items/rebuild.rs` đổi đích theo.

**Ngoài Phạm vi sửa:** `package/reader.rs` (tách phần đọc kê khai), `backup/publications.rs` (đọc giờ công bố), `storage/probe.rs`: lõi N1, cần cho thứ tự kiểm đích và ca 5.

**Câu hỏi cho TL:** nơi đặt kho mới nằm trong thư mục chép từ máy cũ, hay trong thư mục của kho đang mở, đều được nhận. Có cần nhắc hoặc từ chối không? Nay chỉ hiện đường dẫn ở bước xem lại.

**Tiêu hao:** 3 phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 31/12):** PR #1545 đã gộp vào `main` qua PR ghép #1612. Mục Nên sửa còn lại nằm ở P-F88.
