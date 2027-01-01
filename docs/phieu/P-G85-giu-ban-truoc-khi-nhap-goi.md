# P-G85 · Nhập gói thay hồ sơ, ý tưởng: tự giữ một bản của Truyện trước, lấy lại được

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói, Cài đặt › Dữ liệu.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 53 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). HD-435. Trước mắt [P-F98](P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md) nói rõ trên màn.

- **Làn** A · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N4), Hợp đồng, UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md) ([P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md) đã gộp #1698) ([P-F98](P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md) đã gộp #1836); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G85`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/import_export.rs` | dòng 300–400 | 300–400 | 357 |
| 2 | `docs/phieu/P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md` | dòng 24–55 | 24–55 | 467 |
| 3 | `docs/phieu/P-A90-xuat-mot-truyen-thanh-goi-zip.md` | dòng 25–70 | 25–70 | 838 |
| 4 | `docs/phieu/P-G73-giu-ban-truoc-khi-nang-cap-kho.md` | dòng 25–70 | 25–70 | 1.233 |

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
| 2 | Lượt nhập chỉ có mục mới, mục giữ bản máy này, bản sao, Chương | — | không tạo bản giữ, không chậm thêm |
| 3 | Mục bị thay thuộc hai Truyện; có hồ sơ Dùng chung | — | mỗi Truyện một gói; phần Dùng chung một gói Toàn Thư viện |
| 4 | Hết chỗ trên ổ; gói giữ không kiểm được | — | chưa nhập, nói cần bao nhiêu chỗ; «Thử lại» và «Nhập mà không giữ» |
| 5 | Hủy giữa lúc tạo bản giữ | — | chưa nhập, dọn phần dở |
| 6 | Ngắt | sau khi giữ, trước khi nhập; giữa lượt nhập | nối tiếp lượt nhập như nay, không giữ lần hai |
| 7 | Nhập năm lần | — | giữ ba bản gần nhất của mỗi Truyện, dọn bản cũ hơn sau khi lượt mới xong |
| 8 | Lấy lại sau khi hồ sơ đã sửa tiếp | — | qua màn nhập như mọi gói: thấy hai bản khác nhau, tác giả chọn |
| 9 | Chưa đặt nơi sao lưu; nơi sao lưu đang vắng | — | vẫn giữ được, vì bản giữ nằm ở vùng dữ liệu của app |
| 10 | Kho chỉ đọc | — | không nhập được, như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (hàm cho biết mục nào sẽ bị thay hẳn), `n1_vault/package/` hoặc phần xuất gói của P-A90 và bộ thử; `src-tauri/src/import_export.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `vault_import`, một lệnh liệt kê; phiếu cho phép); `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (số bản giữ); `app/src/lib/features/transfer/`, `app/src/lib/features/settings/`, `app/src/lib/i18n/vi.json`, `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt (`lam-tu-dong.md` §4).** Bản giữ là gói .zip thường của [P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md), đặt ở vùng dữ liệu của app, cạnh bản giữ của [P-G73](P-G73-giu-ban-truoc-khi-nang-cap-kho.md).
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
