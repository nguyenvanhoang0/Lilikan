# P-M82 · Gộp hồ sơ giữ được giá trị theo mốc của quan hệ trùng

- **Tạo lúc** 2026-12-25 21:27 (UTC+07:00)
- **Ảnh hưởng đến** điểm nối gộp hồ sơ, `m03_rel`, `m07_facts`; đọc quan hệ tại mốc của [P-M68](P-M68-quan-he-tai-moc.md); 9-7.
- **Bản sửa của** Không có. Câu 1 của lượt duyệt #861, người duyệt đã chạy thử đúng ca. chủ dự án đồng ý 25/12 21:22. Bổ sung cho [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md) đã gộp #731, [P-M68](P-M68-quan-he-tai-moc.md) đã gộp #861); **Mở khóa** 9-7, phiếu nối gộp hồ sơ (dự kiến)

## Mục lục đọc

**9 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M82`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–28 | 1–28 | 148 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 8–95 | 8–95 | 264 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 100–185 | 100–185 | 260 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 186–225 | 186–225 | 143 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 44–262 | 44–262 | 663 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 100–150 | 100–150 | 139 |
| 7 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 84–132 | 84–132 | 166 |
| 8 | `docs/phat-trien/sqlite/workspace/m07_moc/0001_khoi_tao.sql` | dòng 46–67 | 46–67 | 149 |
| 9 | `docs/phieu/P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md` | dòng 34–46 | 34–46 | 550 |


## Mục tiêu

Ông Sáu và Hạnh cùng «trung thành với» Cha Hạnh, Chương 9 đến 13. Chỉ quan hệ của Ông Sáu có giá trị «cất trong áo». Gộp Ông Sáu vào Hạnh: hai quan hệ trùng nhau nên một bị Lưu trữ, và tra ở Chương 10 **vẫn** ra «cất trong áo». Hoàn tác gộp thì giá trị về lại quan hệ của Ông Sáu.

Hiện nay tra ra ô trống, không có lời báo nào; hàng giá trị còn trong kho nhưng gắn với quan hệ đã Lưu trữ.

## Bất biến

1. **Không giá trị nào bị khuất.** Quan hệ bị Lưu trữ **vì trùng** thì mọi giá trị theo mốc của nó chuyển sang quan hệ được giữ, trong cùng giao dịch gộp.
2. **Không sửa giá trị.** Chỉ đổi quan hệ mà hàng thuộc về; chữ, biên và căn cứ giữ nguyên.
3. **Trùng hẳn thì bỏ qua:** hàng có cùng giá trị và cùng khoảng với hàng sẵn có ở quan hệ được giữ thì để yên ở quan hệ cũ, như cách gộp dữ kiện của P-M57.
4. **Khác nhau thì giữ cả hai.** Đọc ra «Cần đối chiếu» theo luật sẵn có, và quan hệ được giữ có trong `needs_review`.
5. **Hoàn tác trả đúng hàng.** Hàng đã đổi sau khi gộp thì `conflict.state`, quay lui cả lượt, như các phần khác.
6. **Không phụ thuộc thứ tự điểm nối** mà adapter truyền. Nhật ký gộp cũ, không có phần mới, vẫn hoàn tác được.
7. Quan hệ bị Lưu trữ vì tự trỏ chính nó thì không có quan hệ được giữ: giá trị ở yên cùng quan hệ đó.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Cả hai quan hệ có giá trị, khoảng rời nhau | quan hệ được giữ có đủ hai |
| 3 | Cả hai có giá trị khác nhau, khoảng chồng nhau | «Cần đối chiếu»; có trong `needs_review` |
| 4 | Cả hai có giá trị giống hệt | một giá trị; hoàn tác đúng như đầu |
| 5 | Quan hệ không trùng, chỉ đổi đầu | giá trị đi theo quan hệ, không hàng nào bị ghi |
| 6 | Quan hệ thành tự trỏ | giá trị ở yên; khôi phục khi hoàn tác |
| 7 | Quan hệ không hướng, trùng theo chiều ngược | như ca 1 |
| 8 | Hai ngữ cảnh | mỗi ngữ cảnh một quan hệ được giữ, không lẫn |
| 9 | Đổi thứ tự điểm nối | cùng kết quả |
| 10 | Sửa giá trị vừa chuyển rồi hoàn tác | `conflict.state`, không gì đổi |
| 11 | Gộp nối tiếp A vào B, B vào C, rồi hoàn tác ngược lại | như đầu |
| 12 | Hoàn tác lượt gộp ghi trước phiếu này | như hiện nay |

## Phạm vi sửa

`crates/lilikan-core/src/contracts/profile_merge.rs` (ngoại lệ làn TL, phiếu cho phép), `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs`, `crates/lilikan-core/src/modules/m07_facts/merge.rs`, `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` và bộ thử; `crates/lilikan-core/tests/profile_merge.rs`. Không migration, không lệnh Tauri.

## Hợp đồng

- M3 biết cặp (quan hệ được giữ, quan hệ bị Lưu trữ), M7 là chủ ghi giá trị; hai mô-đun không import nhau, nên cặp này đi qua hợp đồng gộp. **Hướng TL nghiêng:** `MergePart` trả thêm danh sách cặp; điểm nối có thêm một bước thứ hai, mặc định không làm gì, chạy sau khi **mọi** phần đã xong bước một và nhận toàn bộ cặp. Người làm được chọn cách khác nếu giữ đủ Bất biến, nêu ở kế hoạch.
- Có nhiều quan hệ trùng để giữ thì chọn theo quy tắc cố định, không theo thứ tự SQLite trả về; nêu ở kế hoạch.
- Phần nhật ký của M7 giữ dạng mảng như nay: `older_merge_log_still_undoes` phải đạt.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 200 quan hệ mỗi hồ sơ, 1.000 giá trị.
- Ngoài miền: sửa các lượt gộp đã làm trước phiếu; biên theo sự kiện, thời gian thế giới.

## Tiến độ

- [ ] Kế hoạch: bất biến → ca đỏ, hình dạng hợp đồng
- [ ] Ca đỏ theo Bảng ca
- [ ] Hợp đồng, M3, M7
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười hai ca của Bảng ca đạt; ca 1, 2, 3, 7, 8 đỏ trước khi sửa.
- [ ] Bộ thử gộp của M2, M3, M6, M7 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri và hộp gộp hồ sơ; đổi luật đọc quan hệ tại mốc.

## Bàn giao
