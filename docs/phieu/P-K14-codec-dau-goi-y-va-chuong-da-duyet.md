# P-K14 · Gói sao lưu mang dấu «Để sau» và Chương đã duyệt Wiki

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói; [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md).
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1144](https://github.com/nguyenvanhoang0/Lilikan/pull/1144). P-M34 để hai bảng cho «phiếu codec sau», P-K04 không nhận. TL sửa 30/12 theo mô phỏng [#1482](https://github.com/nguyenvanhoang0/Lilikan/pull/1482). TL chốt 30/12 theo mô phỏng vòng 2 [#1491](https://github.com/nguyenvanhoang0/Lilikan/pull/1491).

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Mô phỏng** #1491 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) đã gộp #1386); **Mở khóa** [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md)

## Mục lục đọc

**7 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K14`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 128–148 | 128–148 | 116 |
| 2 | `docs/phieu/P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md` | dòng 30–85 | 30–85 | 1.049 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 150–240 | 150–240 | 259 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/package/placed.rs` | dòng 28–200 | 28–200 | 625 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/mod.rs` | dòng 50–182 | 50–182 | 348 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 280–312 | 280–312 | 123 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/package/placed.rs` | dòng 290–305 | 290–305 | 48 |

## Mục tiêu

Tác giả để «Lan» lại sau ở Chương 20 và đã duyệt Chương 19. Sao lưu rồi phục hồi: Lan vẫn ở phần để sau, Chương 19 vẫn là đã duyệt.

## Bất biến

1. Phục hồi vào kho trống rồi chụp lại ra gói giống từng byte ở hai bảng.
2. Hai bảng đi theo **quyết định của Doc**: Giữ Doc thì giữ dấu của máy; Lấy thì theo gói; Sao chép thì ID ngữ cảnh, Doc, hồ sơ, revision đều đổi theo bản sao.
3. Dấu trỏ hồ sơ không có ở kho đích sau khi áp quyết định: bỏ dấu đó, không làm hỏng lượt nhập.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Nhập lại cùng gói | không nhân đôi, không báo khác |
| 3 | Lấy Chương 20, Giữ Chương 20 | dấu theo gói; dấu của máy còn nguyên |
| 4 | Sao chép cả Truyện | khóa dấu và revision trỏ vào bản sao |
| 5 | Revision đã duyệt không còn trong gói vì đã dọn lịch sử | **bỏ hàng duyệt đó**, không trỏ sang bản khác: thà để «Chưa duyệt» còn hơn báo sai; nêu ở kết quả nhập |
| 6 | Gói cũ không có phần này | nhập như trước |
| 7 | Hồ sơ của dấu đã gộp | giữ ID gốc trong khóa; [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md) đi theo chuyển hướng lúc đọc |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/package/`, `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs`, `n1_vault/package/codecs.rs` (chỉ chỗ ở Hợp đồng, phiếu cho phép) và bộ thử. Không migration, không lệnh.

## Hợp đồng

- Theo khuôn liên kết tên của P-K04. Khóa dấu là `cand:<profile_id>`: đổi ID phải đổi cả phần ID trong chuỗi khóa.
- Bảng dấu không có cột `source`, `mark` chỉ nhận `dismissed`, `later`: theo đúng DDL. Khóa **không** bắt đầu bằng `cand:` (phần «Bỏ qua» của [P-E48](P-E48-man-duyet-wiki-sau-chuong.md)) mang nguyên theo Doc, không tách ID, không áp Bất biến 3.
- `id` của bản ghi trong gói là UUID băm từ khóa chính ghép, như `catalog_id` ở `capture.rs`; kèm `origin_id` để nhận ra bản Sao chép. Kiểm «đã có» theo khóa chính thật.
- **Ca 5 và Bất biến 3 khi mục cha là mới hay bản sao:** N1 nay báo `internal.bug` khi bỏ một bản ghi con. Thêm vào `RestoreCodec` một phương thức có sẵn giá trị «không cho», M2 chỉ cho hai loại bản ghi này; `import/apply/modules.rs` hỏi phương thức đó, không ghi tên bản ghi của M2 vào N1. Biên nhận ghi `keep_local`, `target_id` trống như P-K04, không đặt mã mới. Ca `skipping_a_child_of_a_new_parent_is_still_a_bug` giữ nguyên.
- Không khai hồ sơ của dấu vào `required_targets`: khai thì gói bị từ chối trước khi kịp bỏ dấu theo Bất biến 3.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương, 5.000 dấu.
- **Ngoài miền:** gói từ bản app mới hơn.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa trừ ca 6 (dữ liệu dựng bằng SQL trong bộ thử, vì chưa mã nào ghi hai bảng).
- [ ] Bộ thử gói của M2 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Ghi hai bảng (P-K05); giao diện.

## Bàn giao

Điền trước khi mở PR.
