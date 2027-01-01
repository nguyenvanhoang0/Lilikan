# P-G73 · Lên bản app mới: giữ một bản của kho trước khi đổi định dạng

- **Tạo lúc** 2026-12-31 22:00 (UTC+07:00)
- **Ảnh hưởng đến** mở kho, cập nhật app.
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 21:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2121-giu-ban-thao.md), MD-300. Bản beta đầu chưa cần; phải có trước bản thứ hai gửi ra ngoài. TL sửa 1/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1030.md).

- **Làn** A · **Bước** Đợt 5 (sau bản beta đầu) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) đã gộp #1689); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G73`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs` | dòng 150–262 | 150–262 | 364 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/support.rs` | dòng 300–345 | 300–345 | 187 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/opening.rs` | dòng 150–225 | 150–225 | 268 |
| 4 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 650–660 | 650–660 | 567 |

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
| 7 | Nâng cấp xong, kho mở được nhưng dữ liệu sai; muốn quay về | — | «Quay về bản trước khi cập nhật…» ở Cài đặt › Dữ liệu và ở màn lỗi nâng cấp: cất bản đang dùng, đặt bản giữ vào chỗ **mà không mở**, rồi đóng app và nhắc cài lại bản app 0.1.0. Hộp nói chữ viết sau lúc cập nhật nằm ở bản vừa cất |
| 7b | Quay về rồi lại mở bằng app mới | — | nâng cấp như lần đầu, có bản giữ mới; không lặp, không mất bản đã cất |
| 8 | Hai tiến trình cùng mở kho | — | một bên chép và nâng cấp, bên kia theo luật khóa sẵn có |
| 9 | Kho 20 triệu từ | — | ghi thời gian, cỡ; màn mở kho nói đang làm gì |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/storage/`, `opening.rs` và bộ thử; `src-tauri/src/vault.rs`, `vault/`; `app/src/app/VaultGate.svelte`, `app/src/lib/features/settings-general/` (một lối ở Dữ liệu), `app/src/lib/i18n/vi.json`, `app/tests/`; `docs/phat-trien/sqlite/danh_muc_ma.toml`, `docs/phat-trien/hop-dong/loi.toml` nếu cần một mã lỗi (phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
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
