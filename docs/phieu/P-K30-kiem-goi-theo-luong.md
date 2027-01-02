# P-K30 · Kho rất lớn: kiểm gói sao lưu và gói nhập không chiếm hơn một GB bộ nhớ

- **Tạo lúc** 2027-01-01 21:31 (UTC+07:00)
- **Ảnh hưởng đến** Máy 8 GB RAM với kho hàng chục triệu tiếng.
- **Bản sửa của** Không có. Quyết định TL ở [#1698](https://github.com/nguyenvanhoang0/Lilikan/pull/1698) (P-A90 ca 9): lượt xuất đã kiểm theo luồng, sao lưu và nhập gói thì chưa. TL sửa 1/1 theo mô phỏng [#1900](https://github.com/nguyenvanhoang0/Lilikan/pull/1900). TL sửa 1/1 theo mô phỏng [#1908](https://github.com/nguyenvanhoang0/Lilikan/pull/1908).

- **Làn** A · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1908 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G72](P-G72-phuc-hoi-du-buoi-viet-cuoi.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md) ([P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md) đã gộp #1840) ([P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md) đã gộp #1679); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K30`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/archive.rs` | dòng 415–470 | 415–470 | 214 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/reader.rs` | dòng 27–140 | 27–140 | 397 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/reader.rs` | dòng 220–550 | 220–550 | 959 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/package/reader/references.rs` | dòng 1–322 | 1–322 | 898 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 539–582 | 539–582 | 183 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 30–172 | 30–172 | 418 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/package/revision_order.rs` | dòng 29–71 | 29–71 | 148 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/package/reader/identity.rs` | dòng 80–118 | 80–118 | 135 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/backup/tests/failures.rs` | dòng 20–82 | 20–82 | 179 |

## Mục tiêu

Kho 20 triệu tiếng: sao lưu xong, bước đọc lại để kiểm giữ mọi bản ghi trong bộ nhớ nên lên 1,26 GB. Sau phiếu này đỉnh dưới 250 MB, và phép kiểm vẫn bắt đủ các lỗi như nay.

## Bất biến

1. Gói nào nay bị từ chối thì vẫn bị từ chối, cùng mã lỗi, cùng tên tệp.
2. Gói chỉ được tính là đã sao lưu sau khi kiểm xong, như nay.
3. Kết quả nhập, phục hồi không đổi.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | ghi số đo đỉnh bộ nhớ, thời gian trước và sau; không chậm hơn nay quá 1,2 lần |
| 2 | Sửa một byte; thiếu tệp; thừa tệp; sai mã băm | — | bị từ chối như nay |
| 3 | Bản ghi trỏ tới mục không có trong gói (tham chiếu chéo), trùng ID | — | bị từ chối như nay, không bỏ phép kiểm này |
| 4 | Gói có phần của mô-đun lạ | — | đọc được phần đã biết, như nay |
| 5 | App tắt giữa lúc kiểm | giữa lượt | gói đó chưa tính là bản sao lưu; lượt sau chạy lại |
| 6 | Xem trước gói lớn; rồi nhập thật | — | xem trước dưới 250 MB ở kho ít mốc nặng; nhập thật ra cùng kết quả, chỉ ghi số đo |
| 7 | Mọi ca thử hiện có của gói | — | đạt, không sửa kỳ vọng |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/`, `n1_vault/import/`, `n1_vault/backup/` và bộ thử. Không migration, không đổi khuôn gói, không đổi giao diện.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): nêu phần nào của `VerifiedPackage` còn phải giữ trong bộ nhớ và vì sao.
- Phép kiểm tham chiếu chéo chỉ cần ID và đích, không cần cả bản ghi.
- **Không dùng `verify_files` của P-A90:** hàm đó chỉ đọc ZIP và không kiểm tham chiếu chéo. Sửa ngay `package/reader.rs`: mỗi tệp mở một lượt, giữ bảng tóm tắt ID và đích, bỏ cả `content` lẫn `records` khi bên gọi chỉ cần kiểm. Giữ nguyên `open_package` cho `rebuild/` và bộ thử, tách hàm kiểm riêng. Bỏ `records` vẫn phải kiểm đủ như `RevisionOrder::read`: bảng tóm tắt giữ thêm `doc_id`, `write_seq`, `saved_utc_ms`, mã mốc cha.
- **Phạm vi lượt này:** sao lưu và xem trước lượt nhập. `open_package_for_restore`, bước nhập thật và phục hồi vẫn nạp đủ như nay: chỉ ghi số đo ở Bàn giao để TL quyết phiếu sau.
- `verify_backup_package` trả kèm mã băm của bảng kê, để `publications.rs` không đọc lại lần hai. Giữ nguyên chữ của lỗi UTF-8, «Missing required content» và số lượt mở tệp mà `backup/tests/failures.rs` đang đếm.
- Đo bằng `VmHWM`, cả kho ít mốc mà mốc rất nặng lẫn kho nhiều mốc nhỏ. Xem trước vẫn cần `records`: ở kho nhiều mốc nhỏ mà vượt 250 MB thì ghi số đo, không đổi `preview.rs` trong phiếu này.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-07.
- **Ngoài miền:** nén lại gói; bớt thời gian ghi gói.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đo trên bản phát hành.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bỏ phép kiểm để chạy nhanh hơn.

## Bàn giao

Điền trước khi mở PR.
