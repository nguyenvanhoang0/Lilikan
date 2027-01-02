# P-G73 · Lên bản app mới: giữ một bản của kho trước khi đổi định dạng

- **Tạo lúc** 2026-12-31 22:00 (UTC+07:00)
- **Ảnh hưởng đến** mở kho, cập nhật app.
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 21:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2121-giu-ban-thao.md), MD-300. Bản beta đầu chưa cần; phải có trước bản thứ hai gửi ra ngoài. TL sửa 1/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1030.md). TL sửa 1/1 theo mô phỏng [#1852](https://github.com/nguyenvanhoang0/Lilikan/pull/1852). TL sửa 1/1 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1630.md). TL sửa 1/1 theo mô phỏng [#1860](https://github.com/nguyenvanhoang0/Lilikan/pull/1860). TL sửa 1/1 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1830.md). [đối chiếu mục đích 1/1 23:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/2322-giu-ban-thao.md), MD-385.

- **Làn** A · **Bước** Đợt 5 (sau bản beta đầu) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng, UI/UX · **Mô phỏng** #1860 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) đã gộp #1689); **Mở khóa** —

## Mục lục đọc

**12 mục · khoảng 4.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G73`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs` | dòng 150–262 | 150–262 | 364 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 650–660 | 650–660 | 567 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 302–406 | 302–406 | 405 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/opening.rs` | dòng 29–242 | 29–242 | 932 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 203–302 | 203–302 | 321 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 896–996 | 896–996 | 451 |
| 7 | `src-tauri/src/vault/replaced.rs` | dòng 1–55 | 1–55 | 237 |
| 8 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 605–715 | 605–715 | 261 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/replace.rs` | dòng 20–45 | 20–45 | 184 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/storage/probe.rs` | dòng 195–218 | 195–218 | 113 |
| 11 | `src-tauri/src/jobs.rs` | dòng 262–332 | 262–332 | 247 |
| 12 | `src-tauri/src/state.rs` | dòng 186–200 | 186–200 | 49 |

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
| 7 | Nâng cấp xong, kho mở được nhưng dữ liệu sai; muốn quay về | — | «Quay về bản trước khi cập nhật…» ở Cài đặt › Dữ liệu và ở màn lỗi nâng cấp: cất bản đang dùng, đặt bản giữ vào chỗ **mà không mở**, rồi đóng app. Hộp nhắc cài lại đúng **bản app đã dùng trước lúc nâng cấp** (số ở biên nhận), và nói chữ viết sau lúc cập nhật nằm ở bản vừa cất |
| 7b | Quay về rồi lại mở bằng app mới | — | nâng cấp như lần đầu, có bản giữ mới; không lặp, không mất bản đã cất |
| 7c | Cập nhật xong viết ba ngày rồi quay về; bảy Chương, hai bản thảo đã sửa sau lúc cập nhật | xuất Markdown bị ngắt hay lỗi | trước khi cất, xuất các bài đó ra Markdown bằng hàm chung của [P-U03](P-U03-thay-kho-hong-lay-lai-chu-moi-hon.md) (phiếu nào gộp trước thì viết hàm), để cạnh bản cất; hộp nêu «7 Chương, 2 bản thảo sửa sau khi cập nhật» kèm nút mở thư mục. Xuất không được thì nói rõ, vẫn cho quay về. Không có bước này thì bản app cũ không mở được bản đã cất, còn bản mới không đụng tới nó |
| 7d | Chép xong thì bị ngắt, hay đã quay về; viết tiếp hai tuần bằng app cũ rồi cập nhật lại | — | chép bản giữ **mới**: bản cũ thiếu hai tuần chữ |
| 7e | Nâng cấp xong bản văn, ngắt trước khi xong nhật ký; mở lại | giữa hai tệp | làm nốt, **không** chép đè bản giữ bằng kho đã đổi một nửa |
| 8 | Hai tiến trình cùng mở kho | — | một bên chép và nâng cấp, bên kia theo luật khóa sẵn có |
| 9 | Kho 20 triệu từ | — | ghi thời gian, cỡ; màn mở kho nói đang làm gì |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/storage/`, `opening.rs` và bộ thử; `src-tauri/src/vault.rs`, `vault/`, `jobs.rs`, `state.rs`, `main.rs`; `n1_vault/backup/support.rs` (tách phép đo chỗ trống và phép chép); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh ở Hợp đồng, phiếu cho phép); `app/src/app/VaultGate.svelte`, `app/src/lib/features/settings/SettingsPage.svelte` (một lối ở khối Kho của Dữ liệu), `app/src/app/App.svelte`, `app/src/lib/bridge/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`, `app/src/lib/i18n/vi.json`, `app/tests/`; `docs/phat-trien/sqlite/danh_muc_ma.toml`, `docs/phat-trien/hop-dong/loi.toml` nếu cần một mã lỗi (phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Thứ tự:** dưới khóa tiến trình sẵn có, xét bước chưa chạy của **cả** `workspace.sqlite3` và `journal.sqlite3`; chép và kiểm cả hai; ghi biên nhận; rồi mới gọi `open_database` cho tệp nào. Nay `Vault::open` nâng cấp xong tệp thứ nhất mới mở tệp thứ hai.
- **Bản giữ phải ở chế độ WAL:** `VACUUM INTO` cho ra tệp chế độ `DELETE`, mà `validate_file` từ chối tệp như vậy bằng `io.unreadable`. Đặt WAL, đóng sạch, rồi mới `quick_check` và ghi biên nhận.
- **Chỗ để:** `<dữ liệu app>/pre-upgrade/<vault_id>/`, đưa vào lõi bằng một hàm mở kho nhận thêm đường dẫn đó và một hàm báo pha. Mọi chỗ mở một kho **có trong sổ** phải dùng hàm này: `vault.rs`, `vault/known.rs`, `jobs.rs` (hai chỗ); có ca thử cho từng chỗ. Kho vừa dựng ở vùng tạm (`backup.rs`, `vault/restore.rs`) và bộ thử lõi giữ `Vault::open`.
- **Biên nhận** ghi nguyên tử cạnh bản giữ: `vault_id`, giờ, và với từng tệp nguồn là danh sách (chủ, số lớn nhất) của `schema_migrations`: sổ này có nhiều chủ, khóa là (`owner`, `seq`), nên một «dòng cuối» sẽ sót bước của chủ khác. Thêm `commit_seq` của bản văn và trạng thái «đang nâng cấp» cho tới khi xong cả hai tệp. Chưa bắt đầu nâng cấp: chỉ dùng lại bản giữ của bản văn khi cả danh sách lẫn `commit_seq` đều khớp; nhật ký luôn chép lại. Đang nâng cấp dở: không thay bản giữ, chỉ làm nốt. Bản app để nhắc cài lại là bản **mở kho gần nhất**: sổ kho trên máy nhớ số đó, biên nhận chép lại. Chưa có (kho mở lần đầu sau phiếu này) thì ghi «bản 0.1.0 trở lên, trước bản đang dùng», lấy từ sổ nâng cấp. Bản mới dựng ở thư mục tạm, kiểm đạt rồi mới thay bản cũ.
- **Hai lệnh**, cả hai nhận `vault_folder` không bắt buộc (như `vault_workspace_check`; trống là kho đang mở), vì ở ca 3 và màn lỗi nâng cấp chưa có kho nào mở: `vault_upgrade_copy_get` (đọc) trả hai phần độc lập, `copy` (giờ, `app_version`) và `needed_bytes`; `vault_upgrade_revert` (ghi, có `op_id`) cất bản đang dùng, đặt bản giữ, rồi app tự thoát. `needed_bytes` giữ trong `AppState` theo kho, xóa ở lượt mở kế; không ghi ra đĩa vì đĩa đang đầy. Lỗi vẫn là `io.disk_full`, không thêm trường vào `AppError`.
- **Ca 7:** hộp xác nhận nêu đủ (số bản app, chỗ cất) **trước** khi bấm; bấm rồi là làm và thoát, không hỏi lần hai. Trình tự: `close_vault`, `wait_closed`, `move_workspace` (dời cả thư mục, kèm `-wal`, `-shm`; tên theo `vault/replaced.rs`), dựng thư mục mới chỉ có hai tệp của bản giữ (không có `index.sqlite3`, bản cũ tự dựng lại), thoát app. Bản giữ nằm tới lần nâng cấp sau, không có nút xóa.
- **Ca 9:** sự kiện Tauri `lilikan://vault-open-phase`, nội dung là một trong ba chuỗi `copying`, `checking`, `upgrading`; khai trong mô tả của `vault_open`.
- **Đo chỗ trống** tính cả hai tệp và WAL của chúng; `check_space` nay chỉ tính tệp thứ nhất. Tách phép đo và phép chép ra hàm dùng chung. Đọc lại tệp WAL đã đóng thì dùng `probe_file`, để không bỏ lại `-wal`, `-shm` rỗng.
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
