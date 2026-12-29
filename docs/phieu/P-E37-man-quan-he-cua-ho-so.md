# P-E37 · Tab Quan hệ của hồ sơ, cây gia đình, cấp bậc và nơi chốn

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** trang hồ sơ Wiki.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 11. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`.

- **Làn** B · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-D08](P-D08-du-lieu-mau-the-gioi-dot-4.md) ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), [P-M71](P-M71-cay-gia-dinh-va-xung-ho.md) đã gộp); **Mở khóa** [P-E38](P-E38-noi-man-quan-he.md)

## Mục lục đọc

**5 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E37`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A18-Quan-he-Wiki.md` | dòng 22–59 | 22–59 | 585 |
| 2 | `docs/thiet-ke/van-ban/A18-Quan-he-Wiki.md` | dòng 60–122 | 60–122 | 411 |
| 3 | `docs/thiet-ke/van-ban/A9-Ho-so-Wiki.md` | dòng 1–60 | 1–60 | 555 |
| 4 | `crates/lilikan-core/src/contracts/rel.rs` | dòng 1–142 | 1–142 | 538 |
| 5 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | dòng 35–74 | 35–74 | 631 |

## Mục tiêu

Mở hồ sơ Hạnh › Quan hệ: năm quan hệ, thái độ hai phía với Ông Sáu khác nhau. Xem cây gia đình với xưng hô, xem Hạnh ở bậc nào tại Chương «Cầu Bến Gió» (Phụ chèo), ai đang ở Bến Gió. Thêm một quan hệ bằng cách chọn thẳng loại.

## Phạm vi sửa

`app/src/lib/features/relations/` (mới), `app/tests/relations.spec.js` (mới), một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`, `workspace.json`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `relations` (`tab`), nhận `?profile=<id>`. Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `relations.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm trong `sample.ts`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Chỉ mức Cơ bản** của A18 mục 1: quanh một hồ sơ, thái độ hai nửa cạnh, cây gia đình và xưng hô, thang bậc, cây kỹ năng tổng, cây nơi chốn, chọn thẳng loại. Cột Nâng cao không vẽ, ghi vào «Chỗ lệch bản sao».
- **Ô chọn mốc** theo Chương, cảnh, áp cho danh sách, cây và bậc (A18: có ở cả hai mức). Trục năm chờ Lịch, ghi Chỗ lệch.
- Xưng hô, bậc tại mốc, kỹ năng còn thiếu là dữ liệu tính sẵn trong mẫu, không viết lại luật.
- Sơ đồ kéo hai chiều, có nút phóng; cùng dữ liệu có dạng danh sách. Mỗi cạnh có chữ, không chỉ dựa vào màu.
- Gỡ quan hệ nêu cả hai chiều; Hoàn tác được. Cuối tab có mục thu gọn «Quan hệ đã gỡ», mỗi dòng có Lấy lại; hộp chọn loại có mục «Loại đã bỏ» tương tự. Lỗi chắc chắn sai (vòng, quá tối đa) hiện ngay ở hộp.
- Tình huống: `first`, `loading`, `read_only`, `off`, `many` (300 quan hệ, cây 80 người).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** mức Nâng cao; góc nhìn nhân vật; cạnh suy ra.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [ ] Cây 80 người và 300 quan hệ: kéo, phóng không giật thấy rõ.
- [ ] Không cuộn ngang trang ở 1.100 px.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Lệnh thật ([P-E38](P-E38-noi-man-quan-he.md)); mạng quan hệ toàn Truyện.

## Bàn giao

Điền trước khi mở PR.
