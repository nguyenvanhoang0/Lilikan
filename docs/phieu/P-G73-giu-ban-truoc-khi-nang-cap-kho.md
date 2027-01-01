# P-G73 · Lên bản app mới: giữ một bản của kho trước khi đổi định dạng

- **Tạo lúc** 2026-12-31 22:00 (UTC+07:00)
- **Ảnh hưởng đến** mở kho, cập nhật app.
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 21:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2121-giu-ban-thao.md), MD-300. Bản beta đầu chưa cần; phải có trước bản thứ hai gửi ra ngoài. TL sửa 1/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1030.md). TL sửa 1/1 theo mô phỏng [#1852](https://github.com/nguyenvanhoang0/Lilikan/pull/1852). TL sửa 1/1 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1630.md). TL sửa 31/12 theo mô phỏng [#1852](https://github.com/nguyenvanhoang0/Lilikan/pull/1852).

- **Làn** A · **Bước** Đợt 5 (sau bản beta đầu) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng, UI/UX · **Mô phỏng** #1852 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) đã gộp #1689); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G73`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs` | dòng 150–262 | 150–262 | 364 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 650–660 | 650–660 | 567 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 302–406 | 302–406 | 410 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/opening.rs` | dòng 29–242 | 29–242 | 932 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 203–302 | 203–302 | 322 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 896–996 | 896–996 | 389 |
| 7 | `src-tauri/src/vault/replaced.rs` | dòng 1–55 | 1–55 | 237 |
| 8 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 605–715 | 605–715 | 219 |

## Mục tiêu

Cài bản app mới, mở kho: app chép kho sang một chỗ riêng rồi mới đổi định dạng. Bản mới làm sai thứ gì thì còn bản cũ để quay lui. Nay app đổi định dạng ngay trên tệp đang dùng; bước nào chạy xong mà sai thì chỉ còn gói sao lưu của buổi trước, và cài lại bản app cũ thì không mở được kho.

## Bất biến

1. Chưa có bản giữ đã kiểm đọc được thì chưa bước nâng cấp nào chạy.
2. Kho đang dùng không đổi trong lúc chép.
3. Mỗi kho chỉ giữ **một** bản, của lần nâng cấp gần nhất.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Kho có dữ liệu, còn bước chưa chạy | — | có bản giữ của `workspace.sqlite3`, `journal.sqlite3`, rồi mới nâng cấp |
| 2 | Không có bước nào mới; kho trống | — | không chép gì, mở nhanh như nay |
| 3 | Thiếu chỗ trên ổ; chép xong mà kiểm không đạt | — | chưa nâng cấp, nói cần bao nhiêu chỗ, có Thử lại; kho còn nguyên định dạng cũ |
| 4 | Ngắt | giữa lúc chép; sau khi chép, trước khi nâng cấp | chép lại từ đầu, dọn phần dở; bản giữ đã kiểm đạt thì dùng lại, không chép lần hai |
| 5 | Một bước nâng cấp báo lỗi | giữa giao dịch | quay lui hết như nay, bản giữ còn |
| 6 | Nâng cấp lần sau thành công | — | bản giữ cũ bị thay, sau khi bản mới đã kiểm |
| 7 | Nâng cấp xong, kho mở được nhưng dữ liệu sai; muốn quay về | — | «Quay về bản trước khi cập nhật…» ở Cài đặt › Dữ liệu và ở màn lỗi nâng cấp: cất bản đang dùng, đặt bản giữ vào chỗ **mà không mở**, rồi đóng app. Hộp nhắc cài lại đúng **bản app đã dùng trước lúc nâng cấp** (`app_version` ở dòng cuối sổ nâng cấp của bản giữ), và nói chữ viết sau lúc cập nhật nằm ở bản vừa cất |
| 7b | Quay về rồi lại mở bằng app mới | — | nâng cấp như lần đầu, có bản giữ mới; không lặp, không mất bản đã cất |
| 8 | Hai tiến trình cùng mở kho | — | một bên chép và nâng cấp, bên kia theo luật khóa sẵn có |
| 9 | Kho 20 triệu từ | — | ghi thời gian, cỡ; màn mở kho nói đang làm gì |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/storage/`, `opening.rs` và bộ thử; `src-tauri/src/vault.rs`, `vault/`, `main.rs`; `n1_vault/backup/support.rs` (chỉ nới phạm vi gọi của phép đo chỗ trống và phép chép); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh ở Hợp đồng, phiếu cho phép); `app/src/app/VaultGate.svelte`, `app/src/lib/features/settings/SettingsPage.svelte` (một lối ở khối Kho của Dữ liệu), `app/src/app/App.svelte`, `app/src/lib/bridge/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`, `app/src/lib/i18n/vi.json`, `app/tests/`; `docs/phat-trien/sqlite/danh_muc_ma.toml`, `docs/phat-trien/hop-dong/loi.toml` nếu cần một mã lỗi (phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Thứ tự:** dưới khóa tiến trình sẵn có, xét bước chưa chạy của **cả** `workspace.sqlite3` và `journal.sqlite3`; chép và kiểm cả hai; ghi biên nhận; rồi mới gọi `open_database` cho tệp nào. Nay `Vault::open` nâng cấp xong tệp thứ nhất mới mở tệp thứ hai.
- **Bản giữ phải ở chế độ WAL:** `VACUUM INTO` cho ra tệp chế độ `DELETE`, mà `validate_file` từ chối tệp như vậy bằng `io.unreadable`. Đặt WAL, đóng sạch, rồi mới `quick_check` và ghi biên nhận.
- **Chỗ để:** `<dữ liệu app>/pre-upgrade/<vault_id>/`, đưa vào lõi bằng tham số lúc mở kho. Mọi chỗ mở kho ở `src-tauri/` phải truyền, kể cả `vault/known.rs`; có ca thử cho từng chỗ. Bộ thử lõi truyền `None`.
- **Biên nhận** ghi nguyên tử cạnh bản giữ: `vault_id`, dòng cuối sổ nâng cấp của từng tệp nguồn, giờ. Ca 4 chỉ dùng lại bản giữ khi hai dòng cuối đó khớp tệp đang mở. Bản mới dựng ở thư mục tạm, kiểm đạt rồi mới thay bản cũ.
- **Hai lệnh:** `vault_upgrade_copy_get` (đọc) trả có bản giữ không, giờ, `app_version`, và `needed_bytes` khi lượt vừa rồi thiếu chỗ (ca 3; lỗi vẫn là `io.disk_full`, không thêm trường vào `AppError`); `vault_upgrade_revert` (ghi, có `op_id`) cất bản đang dùng, đặt bản giữ, rồi app tự thoát.
- **Ca 7:** đóng kho, thả khóa rồi mới đổi tên. Cất theo quy ước của `src-tauri/src/vault/replaced.rs` (P-G11), cất cả `-wal`, `-shm`; xóa `index.sqlite3` để bản cũ tự dựng lại. Bản giữ nằm tới lần nâng cấp sau, không có nút xóa.
- **Ca 9:** sự kiện Tauri `lilikan://vault-open-phase` với ba mã `copying`, `checking`, `upgrading`, khuôn của `lilikan://backup-changed`.
- Chép bằng `VACUUM INTO` rồi `quick_check` như `backup/support.rs` đang làm với nhật ký; đặt ở vùng dữ liệu của app, cạnh sổ kho, không ở thư mục kho.
- Chỉ mục Tìm kiếm không chép: dựng lại được.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-07.
- **Ngoài miền:** hạ định dạng kho đang dùng về bản cũ; tự cập nhật app.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Bộ thử migration của N1 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bộ cập nhật; giữ nhiều bản.

## Bàn giao

Điền trước khi mở PR.
