# P-G48 · Bậc và kỹ năng «Chỉ trong Chương này» (lõi)

- **Tạo lúc** 2026-12-31 04:05 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ: hệ bậc, cây kỹ năng.
- **Bản sửa của** Không có. Tách 31/12 từ Phần 2 của [P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md) (MD-217): phần này không cần dữ kiện theo mốc nên không phải chờ. TL viết 31/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0230.md). TL sửa 31/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0430.md). TL sửa 31/12 theo mô phỏng [#1626](https://github.com/nguyenvanhoang0/Lilikan/pull/1626).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Schema · **Mô phỏng** #1626 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M54](P-M54-thang-cap-bac.md), [P-M55](P-M55-cay-ky-nang.md) đã gộp) ([P-M96](P-M96-codec-goi-thang-bac-va-ky-nang.md) đã gộp #1399); **Mở khóa** [P-E62](P-E62-lenh-tauri-cap-bac-va-ky-nang.md)

## Mục lục đọc

**9 mục · khoảng 4.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G48`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m03_rel/0005_rank_holdings.sql` | dòng 1–32 | 1–32 | 184 |
| 2 | `docs/phat-trien/sqlite/workspace/m03_rel/0006_skill_learned.sql` | dòng 1–42 | 1–42 | 213 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/ranks/holdings.rs` | dòng 1–216 | 1–216 | 713 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/ranks/read.rs` | dòng 1–265 | 1–265 | 1.148 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/skills/learned.rs` | dòng 1–249 | 1–249 | 871 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/skills/read_model.rs` | dòng 1–238 | 1–238 | 910 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 239–359 | 239–359 | 377 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/package/progress_wire.rs` | dòng 56–105 | 56–105 | 90 |
| 9 | `crates/lilikan-core/src/modules/m03_rel/package/progress_wire.rs` | dòng 237–250 | 237–250 | 75 |

## Mục tiêu

Hạnh lên bậc 3 từ Chương 5. Chương 9 hồi tưởng ngày mới nhập môn: ghi bậc 1 và «chưa biết Kiếm khí» chỉ trong Chương 9, thì Chương 9 đọc ra đúng vậy, Chương 10 vẫn là bậc 3 và vẫn biết Kiếm khí. Nay mỗi mốc kéo dài tới mốc sau, nên ghi ở Chương 9 là các Chương sau tụt bậc theo.

## Bất biến

1. Hàng «chỉ trong Chương này» không đổi kết quả đọc ở bất kỳ Chương nào khác, kể cả Chương viết thêm sau đó.
2. Hàng thường đọc đúng như trước phiếu này; dữ liệu cũ, gói cũ không đổi kết quả.
3. Không hàng nào bị cắt, bị sửa vì một hàng «chỉ trong Chương này».
4. Kỹ năng có hàng «chỉ trong Chương này» không làm hỏng phép kiểm học, mất của chuỗi thường.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, với bậc và với kỹ năng | như Mục tiêu |
| 2 | Tra tại một **cảnh** trong Chương 9 | như Chương 9 |
| 3 | Hạnh lên bậc 3 đúng ở Chương 9, rồi ghi thêm «bậc 1 chỉ trong Chương 9» | nhận; Chương 9 đọc ra bậc 1, Chương 10 bậc 3 (nay `conflict.state` vì trùng mốc) |
| 4 | Kỹ năng: «chưa biết» trong Chương 9 khi đang biết; «đang biết» trong Chương 3 khi chưa học | nhận cả hai; các Chương khác theo chuỗi thường |
| 4b | Hạnh **học** Kiếm khí ở Chương 9, Chương đó có hàng «chưa biết Cầm kiếm» chỉ trong Chương 9; tra Chương 10 | không báo thiếu Cầm kiếm: điều kiện tại mốc học chỉ xét chuỗi thường; điều kiện tại Chương đang tra mới xét hàng có cờ |
| 4c | Đọc kỹ năng ở Chương có hàng «chưa biết» | trả «chưa học» (`NotLearned`), không phải «đã mất» |
| 5 | Hai hàng «chỉ trong Chương này» cùng người, cùng hệ hay cùng kỹ năng, cùng Chương | `conflict.state` |
| 6 | Mốc của hàng đó là cảnh, là giờ thế giới | `input.invalid`: chỉ nhận Chương |
| 7 | Viết thêm Chương mới ngay sau Chương 9; dời Chương 9 | Chương mới vẫn bậc 3; hàng đi theo Chương 9 |
| 8 | Chương 9 vào Lưu trữ rồi khôi phục; tra Chương 10, 50 trong lúc đó | hàng có cờ bị **bỏ qua**, không làm lượt tra nào thành «chưa chắc»; khôi phục thì có hiệu lực lại. Hàng thường theo luật sẵn có |
| 9 | Danh sách người giữ một bậc tại Chương 9 | tính theo hàng «chỉ trong Chương này» |
| 10 | Sửa một lần giữ thường ở Chương 9 khi cũng có hàng «chỉ trong Chương này» ở đó; và ngược lại | hàng kia giữ nguyên |
| 11 | Gộp hai hồ sơ cùng có hàng ở Chương 9 | theo cách P-M57 xử lý trùng mốc; Hoàn tác gộp trả đủ |
| 12 | Hoàn tác; gửi lại cùng `op_id`; sao lưu, phục hồi, nhập gói; gói cũ | gỡ một hàng; một kết quả; đủ; đọc như nay |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` (`ranks/`, `skills/`, `direct/merge.rs`, `package/`) và bộ thử; **một** migration ở `docs/phat-trien/sqlite/workspace/m03_rel/` theo quy ước số kế tiếp (nay là `0008`), cùng bộ kiểm; tệp sinh. Không lệnh Tauri: [P-E62](P-E62-lenh-tauri-cap-bac-va-ky-nang.md) mở `only_here` ra ngoài.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Một cột cờ ở mỗi bảng, mặc định 0, đưa vào chỉ mục duy nhất theo mốc đầu. Hàng có cờ thắng ở đúng Chương đó và mọi cảnh trong Chương; ở nơi khác thì bỏ qua.
- `hold_rank`, `edit_holding` và hàm ghi học, mất nhận `only_here`; `rank_history` trả cờ này. Hàm đọc lịch sử kỹ năng do [P-E62](P-E62-lenh-tauri-cap-bac-va-ky-nang.md) thêm.
- **Thứ tự thắng:** tính lớp thường trước, rồi hàng có cờ của đúng Chương chứa mốc đang tra đè lên, kể cả khi có hàng thường ở một cảnh trong Chương đó. Không dùng `moment_order` để phân thắng thua giữa hai loại.
- Ghi «chưa biết» chỉ trong một Chương không đòi phải đang biết: `can_lose` bỏ phép kiểm `not_learned` khi có cờ, chỉ chặn trùng mốc.
- Gói cũ thiếu cột cờ thì đọc là 0 (`progress_wire.rs`). Bảng có `CHECK` hàng có cờ thì mốc là Chương.
- Cùng nghĩa và cùng chữ với «Chỉ trong Chương này» của [P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 5.000 lần giữ.
- **Ngoài miền:** hàng áp cho nhiều Chương liền nhau; đọc Chương hồi tưởng theo giờ.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [x] Bộ thử của P-M54, P-M55, P-M57, P-M96 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1638 đã duyệt Đạt.

## Không làm

Lệnh, màn ([P-F24](P-F24-nhap-he-bac-va-ky-nang.md), [P-F30](P-F30-nhap-cay-ky-nang.md)).

## Bàn giao

- **Đã đọc:** 9/9. Đọc thêm: phần còn lại của `package/progress.rs`, `progress_wire.rs`, `load.rs`, `direct/merge.rs` và `merge/survey.rs`, vì cờ phải đi qua gói, gộp và xem trước lượt gộp.
- **Đã xong:** bậc và kỹ năng ghi được «Chỉ trong Chương này».
  - Migration `0008_chi_trong_chuong_nay.sql`: cột `only_here` ở `rel_rank_holdings`, `rel_skill_learned`, mặc định 0, `CHECK` chỉ mốc Chương; cờ nằm trong chỉ mục duy nhất theo mốc đầu.
  - `hold_rank`, `edit_holding`, `record_skill` nhận thêm tham số cuối `only_here`; `Holding` (`rank_history`) trả cờ. P-E62 nối vào các chữ ký này.
  - Đọc: tính hàng thường trước, hàng có cờ của đúng Chương chứa đơn vị tra đè lên. Nơi khác bỏ qua, kể cả khi Chương đó vào Lưu trữ.
  - Gói, gộp hồ sơ, xem trước lượt gộp, Hoàn tác gộp mang cờ; gói và nhật ký gộp cũ thiếu cờ thì đọc là 0.
- **Kiểm:** 18 bộ thử mới (15 ở `tests/direct/only_here.rs`, một migration, hai gói), thêm ca gói hỏng vào bộ sẵn có. Bộ kiểm đạt, trừ 3 ca chỉ mục chỉ đọc của N5 đỏ vì máy chạy bằng root (chạy bằng người dùng thường thì xanh). Chi tiết và bảng ca ↔ bộ thử ở thân PR.
- **Ngoài Phạm vi sửa:** `app/src/lib/samples/workspace.json` thêm `only_here: 0` cho 7 hàng, vì bộ thử P-D08 đòi mẫu đủ mọi cột (như P-G06 đã làm). Bộ thử cũ của P-M54, P-M55, P-M96, gộp hồ sơ chỉ thêm đối số mới, không đổi kỳ vọng.
- **Còn mở:** P-E62 mở `only_here` qua lệnh Tauri và thêm hàm đọc lịch sử kỹ năng.
- **Tiêu hao:** không đo được % hạn mức; 1 phiên.

**Câu hỏi cho TL** (đã chọn cách hẹp nhất):

1. «Đang biết» chỉ trong Chương 3 thì điều kiện còn thiếu tính theo Chương 3, gồm cả hàng có cờ khác của Chương đó. Ca 4b chỉ nói về hàng học thường.
2. Hàng thường mất vị trí vẫn báo «chưa chắc» ở Chương có hàng có cờ, dù kết quả ở đó đã chắc. Giữ luật sẵn có của hàng thường.

**Đóng phiếu (TL, 1/1):** PR #1638 đã gộp vào `main` qua PR ghép #1680. Bậc và kỹ năng ghi được «Chỉ trong Chương này» ở lõi.
