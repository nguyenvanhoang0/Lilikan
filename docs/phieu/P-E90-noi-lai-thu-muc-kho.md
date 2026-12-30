# P-E90 · Nối lại hoặc dựng lại thư mục kho, báo sao lưu tạm dừng khi đang viết

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** màn 4c, thanh trạng thái, Cài đặt › Dữ liệu, [P-A93](P-A93-chuyen-thu-muc-kho.md).
- **Bản sửa của** Không có. Tách 29/12 (TL) từ [P-E76](P-E76-thu-muc-kho-vang-van-viet-duoc.md) theo mô phỏng [#1212](https://github.com/nguyenvanhoang0/Lilikan/pull/1212): phần này phải sửa lõi N1.

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E76](P-E76-thu-muc-kho-vang-van-viet-duoc.md) đã gộp #1248) ([P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) đã gộp #1412); **Mở khóa** [P-A93](P-A93-chuyen-thu-muc-kho.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**9 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E90`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/folder.rs` | dòng 38–185 | 38–185 | 522 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 304–324 | 304–324 | 78 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/opening.rs` | dòng 264–306 | 264–306 | 107 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 245–287 | 245–287 | 122 |
| 5 | `src-tauri/src/vault/relink.rs` | dòng 1–96 | 1–96 | 277 |
| 6 | `src-tauri/src/backup.rs` | dòng 209–352 | 209–352 | 350 |
| 7 | `app/src/app/StudioStatus.svelte` | dòng 169–237 | 169–237 | 219 |
| 8 | `app/src/lib/features/settings/VaultFolderRecovery.svelte` | dòng 1–258 | 1–258 | 646 |
| 9 | `app/src/lib/bridge/tauri-backup.ts` | dòng 47–163 | 47–163 | 387 |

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
| 4 | Thư mục của kho khác; chưa từng có bản sao lưu; thư mục con đúng tên mà rỗng | từ chối, câu đúng lý do, nút «Chọn thư mục khác…», không ghi gì |
| 5 | «Dựng lại thư mục…» vào thư mục trống | dựng xong thì đó là thư mục kho mới |
| 6 | Dựng lại vào thư mục có tệp | từ chối, nói rõ |
| 7 | Ngắt sau khi dựng, trước khi đổi đích; bấm lại | làm tiếp được, không báo «thư mục có tệp» |
| 8 | Đang viết, có nơi lưu, thư mục kho vắng | thanh trạng thái ghi «Sao lưu tạm dừng · không thấy thư mục kho»; bấm mở một hộp tại chỗ với ba lựa chọn |
| 9 | Ổ khác có thư mục trùng tên, chỉ chứa bản sao lưu của kho khác | coi là mất thư mục |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (`rebuild/`, `backup/`, `storage/mod.rs`, `opening.rs`) và bộ thử (phiếu cho phép); `src-tauri/src/vault/relink.rs`, `backup.rs` và bộ thử; `app/src/app/VaultGate.svelte`, `App.svelte`, `StudioStatus.svelte`, `app/src/lib/features/resume/StatusBar.svelte`, `features/settings/` (`VaultFolderRecovery`, `SettingsPage` mục Kho, `backup-text.ts`), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`; mô tả hai lý do ở `docs/phat-trien/hop-dong/loi.toml` (phiếu cho phép); `app/tests/`; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- Nối thật `vault_folder_relink`, `vault_rebuild_folder` ở màn 4c và ở Cài đặt › Dữ liệu (chỉ khi thư mục đang mất); biên nhận thêm `vault_folder`, cập nhật sổ kho cùng lượt.
- Kho có hàm đổi đích trong phiên; nối xong cập nhật `vaultFolder`, trạng thái, rồi báo lượt sao lưu như lúc vừa mở.
- Dựng lại xong thì gọi tiếp đường nối với cùng đích, không viết cách đổi đích thứ hai.
- `reason_key` mới: `no_backup` cho `io.unreadable`, `folder_not_empty` cho `conflict.state`.
- «Tạm dừng» chỉ hiện khi có nơi lưu (Bất biến 6 của P-B61).

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07, MHT-11.
- **Ngoài miền:** thư mục trống trùng tên ở ổ khác (không phân biệt được); ổ mạng; bộ tệp bị sửa từ bên ngoài.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [ ] Mọi ca của Bảng ca qua IPC thật; ca 2, 3, 5, 7 đỏ trước khi sửa.
- [ ] **Người kiểm:** ca 1, 2, 8 với ổ USB; đầu đọc thẻ còn cắm mà rỗng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Chuyển kho khi thư mục cũ còn.

## Bàn giao

Điền trước khi mở PR.
