# P-K26 · Ghi hai nhân vật gọi nhau là gì, đổi được theo Chương (lõi và lệnh)

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** hồ sơ nhân vật, tra cứu lúc viết.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 49 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). MD-321. Màn thiết kế và viết phiếu riêng khi vào đợt 6. TL sửa 31/12 theo mô phỏng [#1803](https://github.com/nguyenvanhoang0/Lilikan/pull/1803). TL sửa 1/1 theo mô phỏng [#1826](https://github.com/nguyenvanhoang0/Lilikan/pull/1826). TL sửa 31/12 theo mô phỏng [#1826](https://github.com/nguyenvanhoang0/Lilikan/pull/1826).

- **Làn** D · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10), Hợp đồng · **Mô phỏng** #1826 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A99](P-A99-chia-chuong-loi.md), [P-G83](P-G83-qua-doi-thi-con-ho-hang.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K26`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m03_rel/0003_direct_relations.sql` | dòng 1–50 | 1–50 | 292 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 252–345 | 252–345 | 402 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/commands/relations.rs` | dòng 355–395 | 355–395 | 144 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 368–563 | 368–563 | 652 |
| 5 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 30–51 | 30–51 | 111 |
| 6 | `docs/phat-trien/sqlite/workspace/m03_rel/0008_chi_trong_chuong_nay.sql` | dòng 1–18 | 1–18 | 136 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/commands/read_models.rs` | dòng 173–185 | 173–185 | 75 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/package/progress.rs` | dòng 145–192 | 145–192 | 152 |

## Mục tiêu

Hạnh xưng «em», gọi Minh là «anh» từ đầu; giận nhau ở Chương 30 thì xưng «tôi», gọi «anh»; cưới ở Chương 60 thì xưng «em», gọi «mình». Ở Chương 35 hỏi «Hạnh nói với Minh thế nào» thì được «tôi · anh». Không ghi thì không ai hỏi.

## Bất biến

1. Không bắt buộc: không nhắc, không thành việc, không có trạng thái «thiếu».
2. Hạnh nói với Minh và Minh nói với Hạnh là **hai** điều riêng. Ghi một chiều không suy chiều kia.
3. Điều tác giả ghi luôn đứng trên từ app tự tính từ cây gia đình; app không ghi thay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, hỏi ở Chương 1, 30, 35, 60 | «em · anh», «tôi · anh», «tôi · anh», «em · mình» |
| 2 | Chỉ ghi cách gọi, để trống cách xưng | nhận; trống cả hai thì `input.invalid` |
| 3 | Chưa ghi, hai người có vai trong cây gia đình | trả trống, kèm **các** vai app tính được để màn hiện mờ; chưa chắc thứ bậc tuổi thì có thể nhiều vai; Chương hỏi đã cất hay Wiki tắt thì trống, không lỗi |
| 4 | Dời Chương 30 ra sau Chương 60 | tính lại theo thứ tự kể, không ghi lại gì |
| 5 | Chương mốc vào Lưu trữ; lấy lại | điều ghi từ Chương đó thôi có hiệu lực, vẫn còn trong danh sách kèm lý do; như cũ |
| 6 | Ghi lại ở đúng Chương đã có điều ghi; xóa một mốc; Hoàn tác | thay tại chỗ; đoạn trước kéo dài tới mốc kế; về giá trị cũ |
| 7 | Một người ở Dùng chung; cùng một người | từ chối như quan hệ; `input.invalid` |
| 8 | Gộp hồ sơ, bỏ gộp; hai bên cùng có mốc ở một Chương mà khác chữ | đi theo, cả phía nói lẫn phía nghe; giữ của hồ sơ nhận, bên kia vào danh sách cần xem; gộp thành tự nói với mình thì dòng ở lại hồ sơ nguồn và vào danh sách cần xem |
| 9 | Hồ sơ vào Lưu trữ, xóa vĩnh viễn | ẩn; không còn thấy và không vào gói, như lần giữ bậc (`package/progress.rs`), **không** như quan hệ (quan hệ vẫn vào gói) |
| 10 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện | đủ |
| 11 | Chia Chương ở đúng mốc ([P-A99](P-A99-chia-chuong-loi.md)) | ở lại Chương đầu |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` gồm phần gói, và bộ thử; `crates/lilikan-core/src/contracts/profile_merge.rs` (thêm một loại mục cần xem); **một** migration ở `docs/phat-trien/sqlite/workspace/m03_rel/`, `so_chu_so_huu.toml` (bảng mới của M3); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh, phiếu cho phép); `src-tauri/src/relation.rs`, `main.rs`; `app/src/lib/bridge/`; tệp sinh. Không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): tên lệnh, lược đồ, dạng trong gói.
- Bảng `rel_addresses`: ngữ cảnh, người nói, người nghe, Chương bắt đầu (trống là từ đầu Truyện), cách xưng, cách gọi, ghi chú; mỗi cặp một chiều chỉ có một dòng ở một Chương. Mỗi chữ tối đa 40 ký tự, đếm như các giới hạn khác, bỏ khoảng trắng hai đầu. Có mã riêng cho từng dòng; khóa duy nhất phải tính cả dòng «từ đầu Truyện» (`ifnull`, như `0008` của M3).
- Ba lệnh: đọc cả danh sách của một cặp hoặc giá trị ở một Chương; đặt; bỏ. Cả hai lệnh ghi có `seen` như `rel_spans_set`.
- **Bảng phẳng** như `rel_rank_holdings` (`0005`), không có dòng trong `objects`; cần xem dùng một loại mới của `ReviewKind`.
- Lệnh đọc chỉ kiểm `wiki.rel`; `wiki.prof` tắt thì phần vai gợi ý trống, không lỗi. Đừng gọi `require_features` chung, hàm đó chặn cả hai.
- Theo công tắc `wiki.rel`: tắt thì ba lệnh trả lỗi như lệnh quan hệ; gộp hồ sơ và gói vẫn chạy.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06.
- **Ngoài miền:** gộp hai Chương (chưa có phiếu); cách gọi trước mặt người thứ ba, theo từng cảnh; dò lời thoại sai xưng hô; xưng hô ở bản dịch.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 5, 8 chạy qua kho thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi bảng xưng hô tự tính.

## Bàn giao

Điền trước khi mở PR.
