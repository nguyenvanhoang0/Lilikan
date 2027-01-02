# P-K38 · Nhập gói: Chương của Quyển đã xóa và Chương mang nhãn «Sẵn sàng» không làm hỏng cả lượt

- **Tạo lúc** 2027-01-02 00:44 (UTC+07:00)
- **Ảnh hưởng đến** Người viết trên hai máy.
- **Bản sửa của** Không có. [#1866](https://github.com/nguyenvanhoang0/Lilikan/pull/1866): câu 1, 2 của báo cáo duyệt và mục Nên sửa thứ nhất. TL sửa 2/1 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0130.md). TL sửa 1/1 theo mô phỏng [#1929](https://github.com/nguyenvanhoang0/Lilikan/pull/1929). TL sửa 1/1 theo mô phỏng [#1937](https://github.com/nguyenvanhoang0/Lilikan/pull/1937).

- **Làn** A · **Bước** Đợt 4 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N2) · **Mô phỏng** #1937 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-C46](P-C46-nhap-goi-khong-quet-ca-kho.md) đã gộp #1866) ([P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md) đã gộp #1903); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K38`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 740–830 | 740–830 | 302 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 540–585 | 540–585 | 143 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 1342–1375 | 1342–1375 | 128 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 76–107 | 76–107 | 206 |
| 5 | `src-tauri/src/import_export.rs` | dòng 312–334 | 312–334 | 109 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 152–247 | 152–247 | 281 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/receipts.rs` | dòng 52–95 | 52–95 | 169 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/children.rs` | dòng 226–263 | 226–263 | 128 |

## Mục tiêu

Ở nhà xóa Quyển 2 và đưa các Chương lên Truyện. Trên máy xách tay viết thêm Chương 31 trong chính Quyển 2. Mang gói về nhập: Chương 31 vào Truyện, ngay sau Chương 30, có câu «Quyển 2 không còn ở máy này nên Chương 31 đứng ngoài Quyển». Nay cả lượt nhập báo `io.unreadable`, không nhập được gì và không có mục nào để chọn cho qua.

## Bất biến

1. Một Chương không nhập được thì không kéo hỏng cả lượt; điều gì bị bỏ hay đổi chỗ đều có tên trong kết quả.
2. Không dựng lại Quyển tác giả đã xóa.
3. Nhãn tiến độ đang có ở máy này không bị gói thay ([P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md), Bất biến 1).

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu, kể cả khi ở nhà còn Quyển 3 đứng sau | — | như Mục tiêu: giữ chỗ theo thứ tự kể của gói |
| 1b | Viết thêm một **bản thảo** trong Quyển 2 ở máy kia | — | bản thảo về cấp Truyện, có tên trong xem trước và kết quả; nay hỏng cả lượt như ca 1 |
| 1c | Ba Chương cùng Quyển đã xóa; Quyển đó chưa đặt tên | — | gộp một câu, kê đủ Chương theo thứ tự kể; «Một Quyển đã xóa…» khi không có tên |
| 2 | Quyển đang ở Lưu trữ, không phải xóa | — | như nay |
| 3 | Chương từ bản thảo, chọn Nhận, Quyển đã xóa | — | nhận được, như ca 1; nay xem trước nói được mà bấm thì hỏng |
| 4 | Bản thảo ở nhà đã thành Chương, sửa và đánh dấu «Sẵn sàng» ở máy kia; Nhận | — | nhãn đi theo: máy này chưa có Chương đó nên không có gì để giữ |
| 5 | Như 4, nhãn có nơi đăng (`pub_readiness`) | — | đi theo cùng; nay làm gãy lượt nhập |
| 5b | Chương **thường** nhận chữ mới từ gói, nhãn kèm nơi đăng gắn với chữ mới đó; ở máy này chưa có nhãn nào còn hiệu lực cho Chương và ngôn ngữ đó | — | nhãn và nơi đăng đi theo; đã có nhãn thì giữ nhãn của máy và bỏ nơi đăng đi kèm, nêu tên trong kết quả |
| 5c | Chương nhận chữ mới từ gói mà nhãn gắn với mốc cũ hơn mốc đang viết của gói | — | bỏ nhãn đó cùng nơi đăng đi kèm, nêu tên trong kết quả; nhãn không gắn mốc nào («Dự kiến», «Đang viết») thì vẫn nhận |
| 6 | Ngắt giữa lượt ghi rồi chạy tiếp; nhập lại cùng gói | giữa hai lô | không nhân đôi; Chương 31 và bản thảo ở ca 1b không hiện thành mục khác nhau chỉ vì gói còn ghi Quyển 2; nhãn, nơi đăng đã bỏ không hỏi lại |
| 7 | Xem trước | — | nêu Chương, bản thảo sẽ đứng ngoài Quyển trước khi bấm; màn kết quả nêu lại |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử; `crates/lilikan-core/tests/import_package/`; `src-tauri/src/import_export.rs`, `src-tauri/src/tests/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của xem trước và kết quả, phiếu cho phép); `app/src/lib/features/transfer/` (cả `vi.json` của nó), `app/src/lib/bridge/sample-import.ts`, `app/tests/`; tệp sinh. Không migration, không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Cùng cách P-M87 đã chọn cho hồ sơ của Quyển đã xóa.
- Xem trước và kết quả thêm `detached`: mỗi mục gồm loại, mã, tên, số Chương nếu có, mã và tên Quyển đã xóa, xếp sẵn theo thứ tự kể. Nhãn bị bỏ nằm ở trường riêng `dropped_labels` kèm lý do (`local_label_kept`, `older_revision`), không dùng `leftover_items` của [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md). Khóa thứ tự giữ nguyên của gói, chỉ bỏ Quyển, nên không phải tính khóa mới.
- Chương nhận từ gói có mốc **mới sinh** ở máy này: `work_progress.revision_id` phải trỏ sang mốc đó, kể cả khi chạy tiếp giữa hai lô; để nguyên mã của gói là vỡ khóa ngoại. Bỏ bản ghi mô-đun đi kèm nhãn ngay ở `apply/modules.rs`, không sửa `m09_pub/`.
- TL trả lời hai câu còn lại của #1866: bản ghi mô-đun gắn vào Chương mà tác giả Giữ thì vẫn từ chối và nêu tên Chương như nay; kho hỏng sẵn từ trước thì chấp nhận giới hạn đã ghi.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** gộp hai Quyển trùng tên.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4, 5 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi màn xem trước, màn kết quả ngoài các câu ở Bảng ca.

## Bàn giao

Điền trước khi mở PR.
