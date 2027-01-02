# P-G85 · Nhập gói thay hồ sơ, ý tưởng: tự giữ một bản của Truyện trước, lấy lại được

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói, Cài đặt › Dữ liệu.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 53 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). HD-435. Trước mắt [P-F98](P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md) nói rõ trên màn. TL sửa 1/1 theo mô phỏng [#1938](https://github.com/nguyenvanhoang0/Lilikan/pull/1938). TL sửa 1/1 theo mô phỏng [#1942](https://github.com/nguyenvanhoang0/Lilikan/pull/1942).

- **Làn** A · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng, UI/UX · **Mô phỏng** #1942 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md) ([P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md) đã gộp #1698) ([P-F98](P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md) đã gộp #1836); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G85`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md` | dòng 24–55 | 24–55 | 467 |
| 2 | `docs/phieu/P-A90-xuat-mot-truyen-thanh-goi-zip.md` | dòng 25–70 | 25–70 | 838 |
| 3 | `docs/phieu/P-G73-giu-ban-truoc-khi-nang-cap-kho.md` | dòng 25–70 | 25–70 | 1.233 |
| 4 | `src-tauri/src/import_export.rs` | dòng 463–538 | 463–538 | 225 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/export/package_archive.rs` | dòng 40–172 | 40–172 | 452 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 48–83 | 48–83 | 235 |
| 7 | `src-tauri/src/jobs.rs` | dòng 62–67 | 62–67 | 13 |
| 8 | `src-tauri/src/import_export.rs` | dòng 248–314 | 248–314 | 179 |
| 9 | `src-tauri/src/jobs.rs` | dòng 96–218 | 96–218 | 397 |
| 10 | `docs/phieu/P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md` | dòng 75–86 | 75–86 | 180 |

## Mục tiêu

Nhập gói từ máy kia, chọn nhận bản trong gói cho «Ông Sáu». Hôm sau mới thấy bản ở máy này đầy đủ hơn. Mở Cài đặt › Dữ liệu › «Bản giữ trước khi nhập», chọn bản hôm qua, app mở màn nhập với Ông Sáu chọn sẵn «Nhận bản trong gói». Nay bản cũ mất hẳn.

## Bất biến

1. Có mục sẽ bị thay hẳn mà **chưa** có bản giữ đã kiểm đọc được thì lượt nhập chưa ghi gì.
2. Bản giữ là ảnh chụp **trước** lượt nhập, không lẫn dữ liệu của gói.
3. Bản giữ không thay, không xóa bản sao lưu nào của tác giả.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | như Mục tiêu |
| 2 | Lượt nhập chỉ có mục mới, mục giữ bản máy này, bản sao, Chương, bản thảo, mục bị khóa | — | không tạo bản giữ, không chậm thêm |
| 3 | Mục bị thay thuộc hai Truyện; có hồ sơ Dùng chung | — | mỗi Truyện một gói. Mục dùng ở đúng một Truyện thì vào gói Truyện đó; mục Dùng chung, mục chưa gắn Truyện nào thì vào một gói Toàn Thư viện. Thiết lập của Truyện, Quyển bị thay cũng tính |
| 4 | Hết chỗ trên ổ; gói giữ không kiểm được | — | chưa nhập, nói cần bao nhiêu chỗ; «Thử lại» và «Nhập mà không giữ» |
| 5 | Hủy giữa lúc tạo bản giữ | — | chưa nhập, dọn phần dở |
| 6 | Ngắt | sau khi giữ, trước khi nhập; giữa lượt nhập | nối tiếp lượt nhập như nay, không giữ lần hai: thấy biên nhận cùng `op_id` đã kiểm đạt thì bỏ qua bước giữ |
| 7 | Nhập năm lần | — | giữ ba bản gần nhất của mỗi Truyện và ba bản Toàn Thư viện, không tính vào số bản của sao lưu tự động, dọn bản cũ hơn sau khi lượt mới xong |
| 8 | Lấy lại sau khi hồ sơ đã sửa tiếp | — | qua màn nhập như mọi gói: thấy hai bản khác nhau, tác giả chọn |
| 9 | Chưa đặt nơi sao lưu; nơi sao lưu đang vắng | — | vẫn giữ được, vì bản giữ nằm ở vùng dữ liệu của app |
| 10 | Kho chỉ đọc | — | không nhập được, như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (hàm cho biết mục nào sẽ bị thay hẳn), `n1_vault/export/` (xuất cả gói Toàn Thư viện), `n1_vault/backup/support.rs` (phép đo chỗ trống) và bộ thử; `src-tauri/src/import_export.rs`, `jobs.rs`, `main.rs`; `app/src/app/App.svelte`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `vault_import`, `vault_import_preview`, `vault_job_status`, một lệnh liệt kê; phiếu cho phép); `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (số bản giữ); `app/src/lib/features/transfer/`, `app/src/lib/features/settings/`, `app/src/lib/i18n/vi.json`, `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt (`lam-tu-dong.md` §4).** Bản giữ là gói .zip thường của [P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md), đặt ở vùng dữ liệu của app, cạnh bản giữ của [P-G73](P-G73-giu-ban-truoc-khi-nang-cap-kho.md).
- `PackageExportRequest` nhận cả phạm vi Toàn Thư viện; nay chỉ nhận một Truyện. Nhập lại gói Toàn Thư viện của chính kho đó thì lõi đã cho.
- **Biên nhận** là tệp JSON cạnh gói giữ, ở `<dữ liệu app>/pre-import/<vault_id>/`: `op_id`, phạm vi, giờ, tên gói, và danh sách mục bị thay (mã, loại, tên) để mở lại thì chọn sẵn đúng các mục đó.
- Hết chỗ: `vault_job_status` trả `receipt: { needed_bytes }` cả khi việc hỏng (sửa `jobs.rs`, nay việc hỏng không kèm biên nhận), không thêm trường vào `AppError`. «Nhập mà không giữ» gửi `op_id` mới kèm `skip_keep: true`.
- Lệnh đọc `vault_pre_import_list` cho Cài đặt › Dữ liệu; mở một bản giữ thì vào màn nhập kèm mã bản giữ, không gửi đường dẫn: `vault_import_preview` và `vault_import` nhận `pre_import_id` không bắt buộc, lúc đó `package_path` để trống. `skip_keep`, `pre_import_id` nằm trong phép so «cùng `op_id`, cùng yêu cầu».
- Mỗi gói giữ một biên nhận riêng; lượt chạy tiếp đối chiếu theo (`op_id`, phạm vi), gói nào đã kiểm đạt thì bỏ qua gói đó.
- «Bị thay hẳn» là loại mục mà lõi ghi đè không tạo phiên bản, theo đúng bảng P-F98 đã lập ở Bàn giao; một hàm ở lõi trả lời, không liệt kê ở màn.
- Nằm trong cùng một việc với lượt nhập; biên nhận ghi tên các bản giữ để màn kết quả nói «Đã giữ bản trước khi nhập».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** lịch sử từng lần sửa của hồ sơ; Hoàn tác cả lượt nhập.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4, 6 chạy qua kho thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách lõi ghi khi nhận bản trong gói.

## Bàn giao

Điền trước khi mở PR.
