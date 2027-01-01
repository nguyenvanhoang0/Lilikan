# P-K26 · Ghi hai nhân vật gọi nhau là gì, đổi được theo Chương (lõi và lệnh)

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** hồ sơ nhân vật, tra cứu lúc viết.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 49 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). MD-321. Màn thiết kế và viết phiếu riêng khi vào đợt 6.

- **Làn** D · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10), Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G83](P-G83-qua-doi-thi-con-ho-hang.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K26`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m03_rel/0003_direct_relations.sql` | dòng 1–50 | 1–50 | 292 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 368–510 | 368–510 | 463 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 252–345 | 252–345 | 402 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/commands/relations.rs` | dòng 355–395 | 355–395 | 144 |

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
| 3 | Chưa ghi, hai người có vai trong cây gia đình | trả trống, kèm vai app tính được để màn hiện mờ |
| 4 | Dời Chương 30 ra sau Chương 60 | tính lại theo thứ tự kể, không ghi lại gì |
| 5 | Chương mốc vào Lưu trữ; lấy lại | điều ghi từ Chương đó thôi có hiệu lực, vẫn còn trong danh sách kèm lý do; như cũ |
| 6 | Ghi lại ở đúng Chương đã có điều ghi; xóa một mốc; Hoàn tác | thay tại chỗ; đoạn trước kéo dài tới mốc kế; về giá trị cũ |
| 7 | Một người ở Dùng chung; cùng một người | từ chối như quan hệ; `input.invalid` |
| 8 | Gộp hồ sơ, bỏ gộp; hai bên cùng có mốc ở một Chương mà khác chữ | đi theo; giữ của hồ sơ nhận, bên kia vào danh sách cần xem |
| 9 | Hồ sơ vào Lưu trữ, xóa vĩnh viễn | ẩn; mất theo |
| 10 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện | đủ |
| 11 | Chia, gộp Chương ở đúng mốc ([P-A99](P-A99-chia-chuong-loi.md)) | ở lại Chương đầu |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` gồm phần gói, và bộ thử; **một** migration ở `docs/phat-trien/sqlite/workspace/m03_rel/`, `so_chu_so_huu.toml` (bảng mới của M3); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh, phiếu cho phép); `src-tauri/src/relation.rs`, `main.rs`; `app/src/lib/bridge/`; tệp sinh. Không màn.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch:** tên lệnh, lược đồ, dạng trong gói.
- Bảng `rel_addresses`: ngữ cảnh, người nói, người nghe, Chương bắt đầu (trống là từ đầu Truyện), cách xưng, cách gọi, ghi chú; mỗi cặp một chiều chỉ có một dòng ở một Chương. Mỗi chữ tối đa 40 ký tự.
- Ba lệnh: đọc cả danh sách của một cặp hoặc giá trị ở một Chương; đặt; bỏ. Cả hai lệnh ghi có `seen` như `rel_spans_set`.
- Theo công tắc `wiki.rel`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06.
- **Ngoài miền:** cách gọi trước mặt người thứ ba, theo từng cảnh; dò lời thoại sai xưng hô; xưng hô ở bản dịch.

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
