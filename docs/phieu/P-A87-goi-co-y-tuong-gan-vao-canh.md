# P-A87 · Gói có ý tưởng gắn vào cảnh phải phục hồi và nhập được

- **Tạo lúc** 2026-12-29 11:25 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, phục hồi, nhập gói; [P-E28](P-E28-noi-man-nhap-goi.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md).
- **Bản sửa của** Không có. Không có. Lỗi sẵn có trên `main`, người làm và người duyệt PR [#1082](https://github.com/nguyenvanhoang0/Lilikan/pull/1082) chạy thử thấy (TL 29/12). **Làm sớm:** bản sao lưu của Truyện có ý gắn vào cảnh không phục hồi được. [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1130.md), mục 4: TL chốt cách làm 29/12.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N10) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) đã gộp #1082); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**6 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A87`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/package.rs` | dòng 109–237 | 109–237 | 327 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/package/records.rs` | dòng 151–231 | 151–231 | 239 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 276–297 | 276–297 | 70 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/payload.rs` | dòng 80–104 | 80–104 | 88 |
| 5 | `docs/phat-trien/sqlite/workspace/m01_idea/0001_khoi_tao.sql` | dòng 30–60 | 30–60 | 174 |
| 6 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 281–305 | 281–305 | 84 |

## Mục tiêu

Ý «Lá thư» gắn vào cảnh «Đêm trên đò». Sao lưu, phục hồi vào kho trống; rồi nhập gói vào một máy khác. Cả hai lần đều vào đủ, mở ý vẫn thấy nơi dùng là cảnh đó. Hôm nay cả lượt dừng với `io.unreadable`, `Missing Idea usage target in the object registry`.

## Bất biến

1. Mọi gói mà app chụp được từ một kho lành thì phục hồi và nhập được.
2. **Nơi dùng được nạp sau khi mọi mô-đun đã nạp,** không phụ thuộc thứ tự tên mô-đun. Nay lô nạp theo tên: `m01_idea` trước `m04_tl`, nên cảnh chưa có trong sổ đối tượng, và `idea_uses` có khóa ngoại tới sổ đó.
3. Gói thiếu đích thật sự thì vẫn bị từ chối, không ghi nửa chừng.
4. Ngắt giữa lô rồi chạy tiếp ra cùng kết quả.
5. Nơi dùng ở Chương, bản thảo không đổi hành vi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu: phục hồi vào kho trống | đủ ý, cảnh, nơi dùng; chụp lại ra gói giống từng byte ở phần Ý tưởng |
| 2 | Nhập vào kho trống; nhập lần hai cùng gói | như ca 1; lần hai không thêm gì |
| 3 | Sao chép cả Truyện có ý đó; Sao chép riêng ý, Giữ Truyện | nơi dùng trỏ cảnh mới; trỏ cảnh ở máy |
| 4 | Cảnh đang ở Lưu trữ; cảnh đã xóa vĩnh viễn | nơi dùng còn, đúng trạng thái đích |
| 5 | Mốc gieo, thu hoạch trỏ cảnh (bộ thử dựng) | nạp được |
| 6 | Ngắt sau lô `m01_idea`, và ngắt giữa bước nạp nơi dùng, rồi chạy tiếp | như ca 1, đủ nơi dùng, không hàng thừa |
| 7 | Gói bị sửa tay: nơi dùng trỏ một cảnh không có trong gói lẫn trong kho | `io.unreadable`, kho không đổi một byte |
| 8 | Ý của Thư viện dùng ở Truyện, Truyện được Sao chép vào kho **chưa có** Truyện đó | nhập được, ý không có nơi dùng ấy vì ngữ cảnh gốc không tồn tại ở kho này; phục hồi vẫn kiểm chặt |
| 9 | Nơi dùng ở Chương, bản thảo (hồi quy) | như nay |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/package.rs`, `package/` và bộ thử; `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs`, `n1_vault/rebuild/payload.rs`, `n1_vault/package/codecs.rs` (phiếu cho phép, chỉ cho Bất biến 2); bộ thử nhập và phục hồi. Không migration, không đổi định dạng gói.

## Hợp đồng

- **Kiểm đích trước, nạp nơi dùng sau** (TL 29/12). Đường nhập chốt riêng từng lô, nên kiểm ở cuối thì chữ, ý, cảnh đã nằm trong kho.
  - Lúc đọc gói, trước lô đầu: nơi dùng không khai `external_target` thì đích phải có bản ghi đúng loại trong gói; thiếu thì dừng, kho chưa đổi gì.
  - Nơi dùng nạp ở một **bước riêng sau khi mọi lô mô-đun đã xong**, có biên nhận riêng, duyệt mọi ý của gói, kể cả ý đã có biên nhận từ lượt trước bị ngắt.
  - `verify_import` của M1 chạy ngay trong lô của M1, lúc nơi dùng chưa có: phần nơi dùng chuyển sang kiểm ở bước sau.
- **Phiên đầu chỉ nộp kế hoạch:** chỗ đặt bước sau ở đường nhập và đường phục hồi, biên nhận của nó.
- [P-K11](P-K11-sao-chep-rieng-y-co-noi-dung.md) và [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) cũng sửa codec Ý tưởng: **phiếu này gộp trước**, hai phiếu kia lấy `main`.
- Rà các codec khác có cùng lỗi (khóa ngoại tới bản ghi của mô-đun nạp sau): liệt kê ở kế hoạch, chỉ sửa ở đây nếu cùng một cách là đủ.
- Đường nhập và đường phục hồi dùng chung cách làm. Phục hồi thử của sao lưu cũng đi qua đường này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 5.000 ý, 3.000 Chương, 10.000 cảnh.
- **Ngoài miền:** gói từ bản app mới hơn.

## Tiến độ

- [ ] Kế hoạch
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 2, 3, 5, 8 đỏ trước khi sửa.
- [ ] Bộ thử gói của M1, M2, M4, bộ thử nhập và phục hồi của N1 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; đổi định dạng gói.

## Bàn giao

Điền trước khi mở PR.

## Bàn giao

Điền trước khi mở PR.
