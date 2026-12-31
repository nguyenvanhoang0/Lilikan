# P-E90 · Nối lại hoặc dựng lại thư mục kho, báo sao lưu tạm dừng khi đang viết

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** màn 4c, thanh trạng thái, Cài đặt › Dữ liệu, [P-A93](P-A93-chuyen-thu-muc-kho.md).
- **Bản sửa của** Không có. Tách 29/12 (TL) từ [P-E76](P-E76-thu-muc-kho-vang-van-viet-duoc.md) theo mô phỏng [#1212](https://github.com/nguyenvanhoang0/Lilikan/pull/1212): phần này phải sửa lõi N1. TL sửa 30/12 theo mô phỏng [#1495](https://github.com/nguyenvanhoang0/Lilikan/pull/1495). TL sửa 30/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1930.md). TL chốt 30/12 theo mô phỏng vòng 2 [#1504](https://github.com/nguyenvanhoang0/Lilikan/pull/1504).

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Mô phỏng** #1504 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E76](P-E76-thu-muc-kho-vang-van-viet-duoc.md) đã gộp #1248) ([P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) đã gộp #1412); **Mở khóa** [P-A93](P-A93-chuyen-thu-muc-kho.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**14 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E90`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/folder.rs` | dòng 38–208 | 38–208 | 611 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 304–324 | 304–324 | 78 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/opening.rs` | dòng 264–328 | 264–328 | 155 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 223–365 | 223–365 | 493 |
| 5 | `src-tauri/src/vault/relink.rs` | dòng 1–96 | 1–96 | 277 |
| 6 | `src-tauri/src/backup.rs` | dòng 209–352 | 209–352 | 350 |
| 7 | `app/src/app/StudioStatus.svelte` | dòng 169–255 | 169–255 | 278 |
| 8 | `app/src/lib/features/settings/VaultFolderRecovery.svelte` | dòng 1–258 | 1–258 | 646 |
| 9 | `app/src/lib/bridge/tauri-backup.ts` | dòng 48–172 | 48–172 | 424 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 150–156 | 150–156 | 32 |
| 11 | `app/src/lib/features/settings/backup-text.ts` | dòng 145–170 | 145–170 | 59 |
| 12 | `src-tauri/src/tests/package_jobs.rs` | dòng 826–858 | 826–858 | 111 |
| 13 | `src-tauri/src/backup/automatic.rs` | dòng 315–370 | 315–370 | 195 |
| 14 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 155–180 | 155–180 | 122 |

## Mục tiêu

Tác giả dời thư mục kho sang ổ khác bằng Explorer rồi mở app, bấm «Chỉ chỗ mới…», chọn thư mục đã dời: sao lưu chạy tiếp ngay trong phiên đó. Đang viết khi ổ vắng thì thanh trạng thái nói rõ sao lưu đang tạm dừng.

## Bất biến

1. Nối lại, dựng lại lỗi hoặc bị ngắt giữa chừng thì đường dẫn cũ còn nguyên ở cả bản làm việc và sổ kho.
2. **Nối xong là dùng được ngay,** không phải đóng app. Nay kho giữ đích đầu tiên suốt đời đối tượng: nối lại trong cùng phiên vẫn báo «mất thư mục» (mô phỏng đã tái hiện).
3. Không ghi vào thư mục mang bộ tệp của kho khác.
4. Bấm ở thanh trạng thái không làm rời Soạn thảo.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, thư mục mất trước khi mở app | nối lại, màn hiện đường dẫn mới, một lượt sao lưu chạy |
| 2 | Thư mục mất khi app đang mở, nối lại không đóng app | như ca 1 |
| 3 | Thư mục mới chỉ có gói Truyện của cùng kho | nhận, khi ít nhất một thế hệ kiểm đạt và kê khai mang đúng `vault_id` |
| 4 | Thư mục của kho khác; chưa từng có bản sao lưu; thư mục con đúng tên mà rỗng | từ chối, câu đúng lý do, nút «Chọn thư mục khác…» là nút chính, không ghi gì |
| 5 | «Dựng lại thư mục…» vào thư mục trống | dựng xong thì đó là thư mục kho mới |
| 6 | Dựng lại vào thư mục có tệp | từ chối, nói rõ |
| 7 | Ngắt sau khi dựng, trước khi đổi đích; bấm lại | đích đã có gói Toàn Thư viện kiểm đạt của đúng `vault_id` thì bỏ bước dựng, đi thẳng tới nối; không báo «thư mục có tệp» |
| 8 | Đang viết, nơi lưu theo thư mục kho, thư mục kho vắng | thanh trạng thái ghi «Sao lưu tạm dừng · không thấy thư mục kho»; bấm mở một hộp tại chỗ có đúng các lối của màn 4c: «Chỉ chỗ mới…» (chính), «Dựng lại thư mục…», «Để sau» |
| 8b | Thư mục kho trên USB đã rút, nơi lưu riêng ở E: còn tốt | **vẫn tự sao lưu** vào E: đúng nhịp; thanh trạng thái không ghi «tạm dừng», Cài đặt › Dữ liệu ghi «Không thấy thư mục kho» kèm hai lối trên |
| 9 | Ổ khác có thư mục trùng tên, chỉ chứa bản sao lưu của kho khác | coi là mất thư mục |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (`rebuild/`, `backup/`, `storage/mod.rs`, `opening.rs`) và bộ thử (phiếu cho phép); `src-tauri/src/vault/relink.rs`, `backup.rs`, `backup/automatic.rs` và bộ thử; `app/src/app/VaultGate.svelte`, `App.svelte`, `StudioStatus.svelte`, `app/src/lib/features/resume/` (`StatusBar.svelte`, `vi.json`), `features/settings/` (`VaultFolderRecovery`, `SettingsPage` mục Kho, `backup-text.ts`), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`; mô tả hai lý do ở `docs/phat-trien/hop-dong/loi.toml` (phiếu cho phép); `app/tests/`; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- Nối thật `vault_folder_relink`, `vault_rebuild_folder` ở màn 4c và ở Cài đặt › Dữ liệu (chỉ khi thư mục đang mất); biên nhận thêm `vault_folder`, cập nhật sổ kho cùng lượt.
- Kho có hàm đổi đích trong phiên; nối xong cập nhật `vaultFolder`, trạng thái, rồi báo lượt sao lưu như lúc vừa mở.
- Dựng lại xong thì **lệnh ở adapter** gọi tiếp đường nối với cùng đích, chỉ khi thư mục cũ đã mất; không viết cách đổi đích thứ hai. Ca ở `package_jobs.rs` dựng lại khi thư mục cũ còn và đòi `conflict.state` ở lượt hai: đổi theo ca 7: giữ thư mục cũ ở lượt một (chỉ dựng, chưa nối), **xóa** nó rồi gọi lượt hai; thêm một đích khác có tệp lạ để giữ phép thử từ chối.
- **Nhận ra kho (ca 3, 4, 9):** một hàm chung ở `backup/` quét cả gói Toàn Thư viện lẫn gói Truyện. Lúc nối thì kiểm đủ một thế hệ; lúc mở app chỉ đọc kê khai, để ổ USB chậm không làm chậm việc mở kho. Kho mới tạo chưa có bản sao lưu nào thì vẫn là «còn thư mục» (bộ thử `storage/tests/opening.rs`): chỉ coi là mất khi thấy gói của kho khác mà không thấy gói nào của kho này.
- `VaultRebuildFolderReq` giữ `policy_version`, `config_version`; cầu TS truyền `1`, `1` như `vault_backup_now`.
- `reason_key` mới, trả trong `fields`: `no_backup` cho `io.unreadable`, `folder_not_empty` cho `conflict.state`; `backup-text.ts` cho cả hai lý do này ra «Chọn thư mục khác…», không phải «Xem trước lại».
- «Tạm dừng» chỉ hiện khi có nơi lưu, và nơi đó đang theo thư mục kho. Luật «mất thư mục kho thì ngừng tự sao lưu» có từ P-B61, trước khi P-E75 tách hai nơi: sửa ở `folder_available` của `automatic.rs`. `SettingsPage.svelte` cũng gộp «mất thư mục kho» vào «sao lưu tạm dừng» và tắt nút Sao lưu ngay: tách hai điều đó (ca 8b).
- Nhãn các nút ca 8 dùng khóa sẵn có của màn 4c, không thêm khóa mới.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md) cũng sửa `automatic.rs`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07, MHT-11.
- **Ngoài miền:** thư mục trống trùng tên ở ổ khác (không phân biệt được); ổ mạng; bộ tệp bị sửa từ bên ngoài.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca qua IPC thật; ca 2, 3, 5, 7, 8b đỏ trước khi sửa.
- [ ] **Người kiểm:** ca 1, 2, 8 với ổ USB; đầu đọc thẻ còn cắm mà rỗng.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1522 đã duyệt Đạt.

## Không làm

Chuyển kho khi thư mục cũ còn.

## Bàn giao

- **Trạng thái:** đủ Bảng ca, đã sửa hai lỗi Chặn của vòng 1, PR [#1522](https://github.com/nguyenvanhoang0/Lilikan/pull/1522). Đã đọc 14/14.
- **Lõi:** `backup/owner.rs` nhận ra kho theo gói Toàn Thư viện, Truyện và bản thảo độc lập; lúc nối kiểm đủ một thế hệ, lúc mở kho chỉ đọc kê khai và chỉ khi thấy gói của kho khác. Nối xong đổi luôn đích của lượt mở. «Thư mục cũ còn» xét như trạng thái kho.
- **Adapter:** dựng lại xong thì nối khi thư mục cũ đã mất, hoặc khi đích chính là đường dẫn cũ; đích đã có gói đạt thì bỏ bước dựng. Biên nhận có `vault_folder` chỉ khi đã nối. Nối xong, lượt báo `opened` tạo bù mọi phạm vi. Nơi lưu riêng không dừng theo thư mục kho; nơi lưu là thư mục kho đang mất thì lượt tự động dừng, lượt tay trả `conflict.state`, kể cả khi tác giả tự chọn đúng thư mục đó.
- **Giao diện:** màn 4c, hộp ba lối ở Soạn thảo và hàng ở Cài đặt dùng chung `VaultFolderRecovery`. Các màn nhận ra kho bằng thư mục lúc mở (`vaultKey`), nên nối lại không mất việc đang dở. Cài đặt đọc lại nơi lưu khi thư mục kho mất hoặc trở lại.
- **Bộ thử:** lõi `rebuild/tests/relink.rs`, IPC `package_jobs/automatic/recovery.rs`, giao diện `vault-recovery.spec.js`, `backup-b28.spec.js`. Ca 2–7, 8b, 9 và ba ca của vòng 1 đã chạy đỏ trên mã cũ.
- **Đổi bộ thử cũ:** ca «mất thư mục kho thì tạm dừng» của P-B61, P-E94 chuyển sang nơi lưu theo thư mục kho; `vault-gate.spec.js` đổi nút chính của 4c.
- **Ngoài phạm vi:** `vault/restore.rs` chỉ mở `same_folder` để dùng chung.
- **Chỗ lệch bản sao:** hộp ba lối và hàng ở Cài đặt không có mẫu. Nợ hình: [P-E90](../phat-trien/no-hinh/P-E90.md).
- **Câu hỏi cho TL:**
  1. Kho tạo cạnh bản sao lưu của kho khác và chỉ từng sao lưu ở nơi riêng: lần mở sau bị coi là mất thư mục. Vẫn viết, vẫn sao lưu được. Chấp nhận không? (Người duyệt đề xuất chấp nhận.)
  2. Tác giả tự chọn đúng thư mục kho làm nơi lưu, rồi nối kho sang chỗ mới: nơi lưu vẫn là đường dẫn cũ. Có nên đổi theo không?
- **Chưa làm:** ô Người kiểm (USB, đầu đọc thẻ rỗng trên Windows).
- **Tiêu hao:** 2 phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1522 đã gộp vào `main` qua PR ghép #1589. Câu 2 ở Bàn giao (nối kho sang chỗ mới mà nơi lưu là thư mục kho cũ): P-G59 ca 12.
