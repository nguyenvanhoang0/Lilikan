# P-E37 · Tab Quan hệ của hồ sơ: danh sách, mạng quan hệ, thêm và gỡ

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** trang hồ sơ Wiki.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 11. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa theo mô phỏng [#1169](https://github.com/nguyenvanhoang0/Lilikan/pull/1169) 29/12. TL sửa theo mô phỏng [#1188](https://github.com/nguyenvanhoang0/Lilikan/pull/1188) 29/12.

- **Làn** B · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1188 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp) ([P-D08](P-D08-du-lieu-mau-the-gioi-dot-4.md) đã gộp #1152); **Mở khóa** [P-E64](P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md), [P-E38](P-E38-noi-man-quan-he.md)

## Mục lục đọc

**9 mục · khoảng 5.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E37`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A18-Quan-he-Wiki.md` | dòng 22–59 | 22–59 | 585 |
| 2 | `crates/lilikan-core/src/contracts/rel.rs` | dòng 1–142 | 1–142 | 538 |
| 3 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | dòng 35–74 | 35–74 | 631 |
| 4 | `docs/thiet-ke/bang/A18-Quan-he-Wiki.dc.html` | dòng 1434–1486 | 1434–1486 | 2.113 |
| 5 | `docs/thiet-ke/bang/A18-Quan-he-Wiki.dc.html` | dòng 2033–2051 | 2033–2051 | 482 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/direct/removal.rs` | dòng 9–55 | 9–55 | 158 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 69–88 | 69–88 | 53 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 9–128 | 9–128 | 446 |
| 9 | `crates/lilikan-core/src/modules/m03_rel/direct/data.rs` | dòng 90–112 | 90–112 | 101 |

## Mục tiêu

Mở hồ sơ Hạnh › Quan hệ. Ở «Mọi lúc»: năm quan hệ, mỗi dòng kèm khoảng hiệu lực. Chọn «Cầu Bến Gió»: thái độ hai phía với Ông Sáu khác nhau. Thêm «đệ tử của · Ông Sáu» bằng cách chọn thẳng loại, mở hồ sơ Ông Sáu thấy «sư phụ của Hạnh»; gỡ một quan hệ rồi lấy lại.

## Phạm vi sửa

`app/src/lib/features/relations/` (mới), `app/tests/relations.spec.js` (mới), một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`, `workspace.json`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `relations` (`tab`), nhận `?id=<id>` như trang hồ sơ, `needsParams: true`. Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `relations.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm trong `sample.ts` (loại «sư phụ của», một loại đã bỏ, mốc cảnh, bộ 300 quan hệ). Loại quan hệ mang thêm loại hồ sơ hai đầu và biến thể, tên trường như `rel_type_list` của [P-E36](P-E36-lenh-tauri-quan-he.md). Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Chỉ mức Cơ bản** của A18 mục 1: quanh một hồ sơ, thái độ hai nửa cạnh, danh sách và mạng quan hệ, chọn thẳng loại. Gia đình, bậc, kỹ năng, nơi chốn ở [P-E64](P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md); chừa chỗ cho bốn cách xem đó.
- **Chọn loại:** danh sách hiện cả tên và tên ngược thành hai mục («cha/mẹ của», «con của»), nên thêm được từ cả hai chiều; thái độ có thêm ô «Ai với ai». **Loại có hướng mà không có tên ngược** (bảo hộ, đang giữ, sở hữu, xuất thân từ, đặt tại, đang ở, chế tác, sáng lập, thành viên của) cũng dùng ô đó khi nhập từ đầu kia: hai đầu khác loại hồ sơ thì chiều đã rõ, chỉ hiện câu xem trước «Ông Sáu đang giữ Đèn bão»; cùng loại thì cho chọn. Không bịa tên ngược. Ở Cơ bản cho chọn «đang giữ»; ẩn bảy loại A18 để ở Nâng cao (đường đi tới, là một với, chỉ huy trực tiếp, cai quản, khống chế ngầm, trung thành với, hứa/thề với). Quan hệ đã có thì loại nào cũng hiện.
- **Hộp thêm** có ô «Từ», mặc định theo mốc đang xem, ở «Mọi lúc» thì trống; ô «Kiểu» (ruột, nuôi) khi loại có biến thể, mặc định ruột. Sửa khoảng của quan hệ đã có để [P-E38](P-E38-noi-man-quan-he.md) nối `rel_spans_set`, ở đây vẽ cùng ô «Từ», «Đến» trong hộp sửa.
- Cột Nâng cao không vẽ, ghi vào «Chỗ lệch bản sao».
- **Ô chọn mốc:** mặc định «Mọi lúc»; chọn theo Chương, cảnh, áp cho danh sách và mạng. Mốc theo cảnh dựng thêm trong `sample.ts` vì cảnh của mẫu chưa có Chương. Trục năm chờ Lịch, ghi Chỗ lệch.
- Sơ đồ kéo hai chiều, có nút phóng; cùng dữ liệu có dạng danh sách. Mỗi cạnh có chữ, không chỉ dựa vào màu.
- Gỡ quan hệ nêu cả hai chiều, liệt kê **thái độ giữa hai người** và cho chọn gỡ kèm hay không; Hoàn tác được. Cuối tab có mục thu gọn «Quan hệ đã gỡ», mỗi dòng có Lấy lại; hộp chọn loại có mục «Loại đã bỏ» tương tự (mẫu dựng sẵn một loại đã bỏ; màn không có lối bỏ loại). Lỗi chắc chắn sai (vòng ở đích, quá tối đa ở loại) hiện ngay ở hộp: hàm kiểm nhận qua props, bản mẫu trả hai ca có thật trên dữ liệu mẫu: Hạnh «con của» người thứ ba (đã đủ hai cha mẹ), Hạnh «cha/mẹ của» Ông Sáu (vòng); **không viết lại luật** ở TypeScript.
- Tình huống: `first`, `loading`, `read_only`, `off`, `many` (300 quan hệ).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** mức Nâng cao; góc nhìn nhân vật; cạnh suy ra.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Hai ca lỗi: hộp ở lại, điều đã nhập còn nguyên. Gỡ «kính trọng» mà không gỡ kèm «nghi ngờ»: phía kia còn. Mở hồ sơ Đèn bão, thêm «đang giữ»: đúng đầu.
- [x] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [x] 300 quan hệ: kéo, phóng không giật thấy rõ.
- [x] Không cuộn ngang trang ở 1.100 px.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1211 đã duyệt Đạt.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Lệnh thật ([P-E38](P-E38-noi-man-quan-he.md)); mạng quan hệ toàn Truyện.

## Bàn giao

- **Đã đọc:** 9/9. Đọc thêm `m03_rel/direct/graph.rs` 140–205: quan hệ không có khoảng là luôn có, nên ô «Từ» để trống ghi «luôn có».
- **Đã xong:** tab `relations`, xem ở `#/p/relations?id=<id hồ sơ>`. P-E38 thay `sample.ts`, `sample-types.ts` và `RelationsSample.svelte`; `RelationsTab.svelte` nhận mọi thứ qua props (`oncheck`, `onadd`, `onspans`, `onremove`, `onrestore`, `onrestoretype`). P-E64 thêm cách xem vào `VIEWS`.
- **Mẫu:** Hạnh có đúng năm quan hệ; «Hạnh nghi ngờ Ông Sáu» đang Lưu trữ nên nằm sẵn ở «Quan hệ đã gỡ». Hai cảnh đầu gắn vào Chương thứ nhất, hai cảnh sau vào Chương thứ hai, chỉ trong `sample.ts`.
- **Kiểm:** 9 ca Node, 17 ca Playwright. Màn mới nên mọi ca đỏ trên mã cũ vì chưa có màn; để chắc từng ca bắt đúng lỗi, đã cài 9 lỗi vào mã, lỗi nào cũng làm ca của nó đỏ. Ba lỗi tự tìm ra (tên hồ sơ che nhãn cạnh, hộp còn mở khi đổi tình huống, sửa khoảng cha mẹ làm mất lỗi «đã đủ») có ca đỏ trước khi sửa. Dùng Chromium cài sẵn trên máy, không phải bản của gói; CI chạy đúng bản. `cargo test`: ba ca `p_c13_round_*` đỏ khi chạy bằng root (root bỏ qua quyền chỉ đọc), xanh khi chạy bằng người dùng thường; phiếu không chạm Rust.
- **Còn mở:** P-E38, P-E64. Người kiểm xem hình trên Windows.
- **Tiêu hao:** 1 phiên, vượt mốc 150k token (không đo được số chính xác).

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Cột Nâng cao, nút chuyển mức, góc nhìn | có | không vẽ | phiếu chốt |
| Trục năm, chip Mốc | trục và nút lùi, tới | dropdown Mốc: Mọi lúc, Chương, cảnh | trục năm chờ Lịch |
| Danh sách | chỉ ở khung phải | thêm cách xem Danh sách; ở Mạng vẫn có khung phải | phiếu đòi dạng danh sách |
| Thêm quan hệ | biểu mẫu trong khung phải | hộp riêng | phiếu gọi là hộp; dùng chung cho hai cách xem |
| Màu thái độ | mỗi loại một màu | một màu cho mỗi phía, kèm chữ | chưa có token màu theo loại |
| Mở nhanh hồ sơ | có | không vẽ | tên ở mỗi dòng đã là liên kết |
| Tên ở nửa trên sơ đồ | dưới vòng tròn | trên vòng tròn | để không che nhãn cạnh |

**Câu hỏi cho TL**

1. Khoảng có một biên «Chưa rõ»: ở mốc không kết luận được, dòng vẫn hiện kèm «Chưa rõ ở mốc này». Giữ, hay ẩn dòng?
2. Thái độ ở hộp gỡ mặc định **không** chọn. Đúng ý không?
3. Thêm trùng cặp đã có: lõi trả `existing` hoặc báo lỗi, bản mẫu chưa chặn vì phiếu chỉ nêu hai ca lỗi. Để P-E38 xử lý?

**Đóng phiếu (TL, 29/12):** PR #1211 đã gộp vào `main` qua PR ghép #1238. TL trả lời: câu 1 giữ dòng kèm nhãn; câu 2 đúng ý; câu 3 làm ở [P-E38](P-E38-noi-man-quan-he.md). Bốn mục Nên sửa làm ở [P-E64](P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md).
