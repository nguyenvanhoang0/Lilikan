# P-G55 · Dời Chương mà điều dùng trong đó khác trước thì có một việc cho cả Chương

- **Tạo lúc** 2026-12-31 08:30 (UTC+07:00)
- **Ảnh hưởng đến** Dữ kiện theo mốc, Quan hệ, Cần xử lý.
- **Bản sửa của** Không có. Chủ dự án chốt 31/12 08:03, câu 34 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md). TL sửa 31/12 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1030.md). TL sửa 1/1 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0430.md). TL sửa 1/1 theo mô phỏng [#1909](https://github.com/nguyenvanhoang0/Lilikan/pull/1909). TL sửa 1/1 theo mô phỏng [#1919](https://github.com/nguyenvanhoang0/Lilikan/pull/1919).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng · **Mô phỏng** #1919 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md) ([P-G62](P-G62-diem-goi-truoc-khi-doi-chuong.md) đã gộp #1649) ([P-G13](P-G13-chuyen-nguoi-giu-va-bao-khi-doi-chuong.md) đã gộp #1786) ([P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md) đã gộp #1821); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G55`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 1–140 | 1–140 | 394 |
| 2 | `app/src/lib/features/review-queue/live-row.ts` | dòng 1–93 | 1–93 | 328 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 1–325 | 1–325 | 1.199 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 277–364 | 277–364 | 364 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 55–137 | 55–137 | 394 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 191–247 | 191–247 | 204 |
| 7 | `crates/lilikan-core/src/contracts/rel.rs` | dòng 145–164 | 145–164 | 74 |

## Mục tiêu

Hạnh nhận con dao của cha ở Chương 14 và dùng nó ở Chương 18. Tác giả dời Chương 18 lên trước Chương 12. Cần xử lý có **một** dòng: «Chương 12 (trước là 18): 2 điều khác trước», mở ra thấy «Hạnh chưa có con dao của cha», «Ông Sáu còn sống». Nay không câu nào báo.

## Bất biến

1. Không chặn lượt dời, không sửa dữ kiện hay quan hệ nào.
2. Mỗi Chương bị dời tối đa một việc, dù khác bao nhiêu điều.
3. Chỉ xét hồ sơ có tên **đã xác nhận** liên kết trong Chương đó.
4. Việc đang mở hay đã bỏ qua thì so với **giá trị gốc** lúc mở việc; việc đã xong thì so với ngay trước lượt dời. Về đúng giá trị gốc thì việc tự đóng. Tác giả sửa dữ kiện nào thì điều đó rời việc; quan hệ, bậc thì xét lại ở lượt dời sau và khi tính lại.
5. Đã bỏ qua mà lý do như cũ thì không mở lại. Cùng giao dịch với lượt dời.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; rồi Hoàn tác lượt dời | một việc hai điều; việc đóng |
| 1b | Dời hai lần liền, lần sau không đổi thêm gì; dời hai bước rồi về chỗ cũ | việc còn nguyên; việc đóng |
| 2 | Hồ sơ có tên trong Chương mà liên kết chưa xác nhận; không có tên | không xét |
| 3 | Dời ba Chương một lượt; dời mọi Chương của một Quyển bằng `lib_chapters_move`; đổi chỗ Quyển | mỗi Chương có khác biệt một việc; đổi chỗ Quyển không đổi mạch kể nên không xét |
| 4 | Chương **không** bị dời nhưng đọc khác đi, vì Chương ghi mốc bị dời (dời Chương 14 ra sau Chương 18) | Chương 18 có một việc |
| 5 | Giá trị trước và sau đều «Chưa xác định» | không báo |
| 6 | Quan hệ «đang giữ», «đang ở», bậc: người giữ khác trước | vào cùng việc của Chương |
| 7 | Chính bản ghi bắt đầu ở Chương bị dời | theo việc sẵn có của P-M69, không báo hai lần |
| 8 | Trường không có bản ghi theo mốc nào (không xét dấu `time_varying` cũ); hồ sơ ở Lưu trữ (`linked_profiles` không tự lọc) | không xét |
| 8b | Tắt Wiki; tắt Thời gian thế giới; tắt Quan hệ | tắt Wiki thì không xét gì; hai trường hợp kia chỉ bỏ phần đó. Không bao giờ làm hỏng lượt dời |
| 9 | Mở từ Cần xử lý | dòng việc mở ra danh sách điều khác trước **ngay tại Cần xử lý**, mỗi điều mở được hồ sơ, quá 20 điều có «Xem cả 25 điều»; nút mở Chương tới đúng Chương đó |
| 10 | 3.000 Chương, dời 50 Chương từ đầu xuống cuối mạch kể, 200 hồ sơ | số câu SQL không theo số Chương; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/`, `crates/lilikan-core/src/modules/m03_rel/` (chỉ hàm trả giá trị tại Chương), `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` (một hàm đọc nhiều Chương một lượt) và bộ thử; `crates/lilikan-core/src/contracts/`; `crates/lilikan-core/src/foundation/n2_library/review.rs` (một loại việc); `src-tauri/src/module_hooks.rs`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại việc, phiếu cho phép); `app/src/lib/features/review-queue/` (câu và lối mở), `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Giá trị **trước** lượt dời đọc ở điểm gọi của [P-G62](P-G62-diem-goi-truoc-khi-doi-chuong.md).
- Ca 4 chỉ xét các Chương nằm giữa chỗ cũ và chỗ mới của mốc.
- Đọc giá trị theo luật hiện hành của `moc.v1`, kể cả Chương hồi tưởng khi [P-K01](P-K01-du-kien-theo-moc-the-gioi.md) Phần 2 đã gộp.
- Tên đã xác nhận đọc qua hợp đồng đọc của Wiki, không đọc bảng của M2. `linked_profiles` chỉ nhận một bài mỗi lần: thêm hàm nhận nhiều bài, trả kèm trạng thái Lưu trữ. `RelationProvider` thêm một hàm đọc «đang giữ», «đang ở», bậc ở nhiều Chương. Hai hàm mới có cài đặt mặc định để bộ thử của mô-đun khác không vỡ.
- Mã việc `moc_chapter_changed`, khóa chống trùng `chapter_diff:<chapter_id>`. `Facts::refresh` đang lọc theo `$.attribute_code` của mọi việc `m07_moc`: thêm lọc theo loại việc.
- Danh sách ở cạnh Soạn thảo không thuộc phiếu này.
- `payload` giữ giá trị gốc của **mọi** điều (hồ sơ, trường, dấu băm); 20 điều chỉ là phần hiện ra, kèm tổng số.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** hiểu chữ trong bài («rút con dao ra»); báo trước khi đang kéo.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4 đỏ trước khi sửa.
- [ ] Bộ thử của P-M69, P-G13 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Tự sửa mốc.

## Bàn giao

Điền trước khi mở PR.
