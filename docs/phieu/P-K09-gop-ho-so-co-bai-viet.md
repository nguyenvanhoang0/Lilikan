# P-K09 · Gộp hai hồ sơ Wiki đều có bài viết, và hoàn tác

- **Tạo lúc** 2026-12-29 07:00 (UTC+07:00)
- **Ảnh hưởng đến** gộp hồ sơ ([P-E30](P-E30-noi-gop-ho-so-wiki.md)).
- **Bản sửa của** Không có. Tách 29/12 (TL) từ [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) theo mô phỏng [#1076](https://github.com/nguyenvanhoang0/Lilikan/pull/1076). **Bản đầu**: TL kiểm lại số dòng và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1530.md), mục 3, 4 (TL 29/12). TL sửa 30/12 theo mô phỏng [#1395](https://github.com/nguyenvanhoang0/Lilikan/pull/1395). TL chốt 30/12 theo mô phỏng vòng 2 [#1404](https://github.com/nguyenvanhoang0/Lilikan/pull/1404). TL sửa 30/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1330.md).

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Mô phỏng** #1404 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) đã gộp #1314); **Mở khóa** [P-K22](P-K22-gop-ho-so-giu-du-truong.md)

## Mục lục đọc

**12 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K09`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 31–263 | 31–263 | 714 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 289–393 | 289–393 | 418 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/section.rs` | dòng 237–256 | 237–256 | 52 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/section.rs` | dòng 360–369 | 360–369 | 41 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/copies.rs` | dòng 166–240 | 166–240 | 256 |
| 6 | `docs/phieu/P-K07-bai-viet-cua-muc-wiki.md` | dòng 36–86 | 36–86 | 1.164 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 150–175 | 150–175 | 89 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 62–80 | 62–80 | 45 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 190–226 | 190–226 | 150 |
| 10 | `crates/lilikan-core/src/foundation/n3_editor/empty_drafts.rs` | dòng 1–36 | 1–36 | 134 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 118–128 | 118–128 | 26 |
| 12 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 350–366 | 350–366 | 47 |

## Mục tiêu

«Sáu lái đò» có bài ở «Tổng quan» và «Ngoại hình»; «Ông Sáu» có bài ở «Tổng quan». Gộp «Sáu lái đò» vào «Ông Sáu»: bài Ngoại hình sang thẳng, bài Tổng quan của «Sáu lái đò» thành mục nhỏ «Từ hồ sơ Sáu lái đò» dưới Tổng quan. Trước và sau đều đủ ba bài. Hoàn tác thì hai hồ sơ như cũ.

## Bất biến

1. **Gộp không bỏ chữ.** Số Doc có chữ trước và sau bằng nhau. Không tự nối hai bài.
2. **Mục chỉ có bài ở hồ sơ nguồn:** bài chuyển sang mục cùng mã của hồ sơ đích; đích chưa có mục đó thì thêm mục trong cùng lượt.
3. **Mục lớn mà cả hai có bài:** bài nguồn thành một mục nhỏ dưới mục đó, tên «Từ hồ sơ <tên nguồn>», trùng tên dưới cùng cha thì thêm số.
4. **Mục nhỏ mà cả hai có bài** (hai bản sao của một hồ sơ Dùng chung có mã mục nhỏ giống nhau): Wiki chỉ có hai cấp mục, nên mục mới đặt **cùng cấp**, dưới cùng mục lớn, ngay sau mục trùng.
5. **Cờ ẩn:** không đổi cờ của mục sẵn có ở đích. Đích chưa có mục thì thêm mục mang cờ của nguồn. Nguồn đang ẩn mà đích đang hiện mục cùng mã: bài nguồn thành mục nhỏ «Từ hồ sơ …» **ở trạng thái ẩn**, kể cả khi đích chưa có bài. **Không làm lộ chữ đang ẩn:** mục nhỏ của nguồn đang khuất vì mục lớn cha ẩn thì sang đích cũng ở trạng thái ẩn, dù mục lớn ở đích đang hiện.
6. **Mục nhỏ chỉ có ở nguồn:** giữ mã; thiếu mục lớn thì thêm mục lớn trước; trùng tên dưới cùng cha thì thêm số; giữ cờ ẩn.
7. **Bài rỗng** là bài **chưa từng** có chữ, không ghi chú, neo hay liên kết tên. Dùng một hàm mới của N3, `is_empty_body_doc`: tên trống, không `doc_notes`, không `text_anchors`, `has_empty_history` đúng. **Không** dùng `is_empty_doc`: hàm đó coi mọi Doc có mô-đun trỏ tới là không rỗng, mà bài của mục luôn có `wiki_sections` trỏ tới. Từng viết rồi xóa trắng thì vẫn là «có bài», để không giấu lịch sử. Đích rỗng thì dùng bài nguồn, không thêm mục nhỏ. Nguồn rỗng, hoặc cả hai rỗng: không chuyển gì.
8. **Hoàn tác** xét từ mục nhỏ lên mục lớn; chỉ đổi ẩn, gập, vị trí thì chưa tính là có gì mới. Gỡ mục đã thêm **nếu mục đó không có gì mới**; nay đã có trường, mục nhỏ hay bài mới thì chỉ trả bài cũ về nguồn và giữ mục ở đích (trường, mục nhỏ chỉ giữ mã mục, gỡ mục là chúng không còn hiện ở đâu). Trả từng bài về đúng hồ sơ, đúng mục, cả bài rỗng của đích. **Bài đã sửa sau khi gộp vẫn hoàn tác được,** về hồ sơ cũ kèm phần vừa sửa, không mất chữ; luật từ chối của trường (dữ liệu khác đã đổi) giữ như nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, rồi hoàn tác | như Mục tiêu |
| 2 | Nguồn có mục lớn mà đích chưa có | thêm mục, bài sang thẳng; hoàn tác thì mục đó mất |
| 3 | Hai hồ sơ có cùng mã mục nhỏ, đều có bài | mục mới cùng cấp, ngay sau; đủ hai bài |
| 4 | Dưới mục đó đã có «Từ hồ sơ Sáu lái đò» | tên thêm số |
| 5 | Bài đích rỗng; bài nguồn rỗng | dùng bài có chữ; hoàn tác trả đúng con trỏ cũ |
| 6 | Mục nguồn đang ẩn có bài: đích chưa có mục; đích hiện mục đó, chưa có bài; trùng ở mục nhỏ | thêm mục ẩn; thành mục nhỏ ẩn, mục của đích vẫn hiện; mục mới cùng cấp, ẩn |
| 7 | Thêm 20 tiếng vào bài đã chuyển, sửa cả bài vốn của đích, rồi hoàn tác | bài về hồ sơ nguồn kèm 20 tiếng; bài của đích giữ phần sửa của nó |
| 8 | Gộp, Sao chép cả Truyện, hoàn tác ở bản sao | như ca 1 trên bản sao, bản gốc không đổi |
| 9 | Gộp nối tiếp A vào B, B vào C, hoàn tác từ lượt mới nhất | mỗi lượt trả đúng |
| 10 | Lỗi giữa chừng | kho không đổi |
| 11 | Sau khi gộp, thêm một trường vào mục đã thêm; thêm mục nhỏ có bài; rồi hoàn tác | bài cũ về nguồn, mục ở lại đích với phần mới |
| 12 | Nguồn có bài Ngoại hình **đang hiện**; đích đang **ẩn** mục Ngoại hình, chưa có bài hoặc đã có bài | mục của đích vẫn ẩn, bài vào đúng chỗ theo Bất biến 2, 3; kết quả gộp nêu số bài và mục đang ẩn, để màn nói ra |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` gồm `lifecycle.rs`, `lifecycle/`, `section.rs`, `package/copies.rs`, `package/capture.rs`, `package/records.rs`, `profile.rs`, `lifecycle/purge.rs` và bộ thử. Không migration (nhật ký gộp là JSON), không lệnh mới. Thêm `n3_editor/empty_drafts.rs`, `n3_editor/mod.rs` (chỉ hàm trên, `is_empty_doc` gọi lại phần chung).

## Hợp đồng

- Bỏ chỗ từ chối gộp của P-K07.
- Nhật ký gộp ghi thêm: từng Doc đã chuyển, mục nguồn, mục đích, mục đã thêm, con trỏ bài rỗng của đích, không cần dấu nội dung vì bài đã sửa vẫn hoàn tác được.
- `copies.rs` dựng lại nhật ký từ một danh sách khóa cố định: phải mang khóa mới, nếu không ca 8 mất bài.
- Gỡ con trỏ ở nguồn trước khi gán cho đích, vì `body_doc_id` có chỉ mục duy nhất.
- Lượt gộp cũ không có khóa mới: hoàn tác như nay.
- **Bài rỗng của đích bị gỡ con trỏ** chỉ còn trong nhật ký gộp: sao lưu, Lưu trữ, khôi phục, xóa vĩnh viễn hồ sơ đích phải thu cả bài đó khi lượt gộp chưa hoàn tác, không để mồ côi.
- `copies.rs` phải **đổi ID** của Doc trong nhật ký (`remapped_id`), chép nguyên khóa thì ca 8 trỏ về bản gốc. Trường mới của nhật ký có giá trị mặc định khi thiếu.
- Mã mục nhỏ mới sinh từ mã lượt gộp và mã mục cũ, để làm lại vẫn ra cùng mã. Trùng tên thì «(2)», «(3)». Mục nhỏ trùng mã nằm ở mục lớn khác: đặt dưới mục lớn đang chứa nó ở đích.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hai hồ sơ 18 mục, mỗi mục một bài.
- **Ngoài miền:** trộn hai bài thành một; chọn bài nào giữ ngay lúc gộp.

## Tiến độ

- [x] Kế hoạch (bỏ qua theo lam-tu-dong.md mục 4, viết mã ngay)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử gộp, hoàn tác sẵn có đạt, không sửa kỳ vọng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1488 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1488 đã duyệt Đạt.

## Không làm

Giao diện; lệnh xem trước ([P-E30](P-E30-noi-gop-ho-so-wiki.md)).

## Chủ dự án đã chốt

29/12 07:07: bài đã sửa sau khi gộp thì **vẫn hoàn tác được**, bài về hồ sơ cũ kèm phần vừa sửa.

## Bàn giao

- **Đã đọc** 12/12. Đọc thêm: `section/body.rs`, `edit.rs` (hàm dùng lại); `package/load.rs`, `incoming.rs`, `mod.rs` và `n1_vault/import/reconcile/copies.rs` (Doc nào đi theo bản sao); `n1_vault/archive.rs` (mục đi cùng một lượt Lưu trữ).
- **Đã làm.** Gộp mang mọi bài có chữ sang đích, hoàn tác trả đúng mục cũ kể cả bài đã sửa. Phần chính ở `lifecycle/bodies.rs`. Nhật ký thêm `moved_bodies`, `added_sections`; không có bài chuyển thì không ghi khóa nào, nhật ký cũ hoàn tác như trước.
- **Kết quả gộp** có thêm `hidden_bodies`: mã mục đang ẩn ở đích và số bài vốn hiện ở nguồn nay bị khuất. Gửi lại cùng lượt ra cùng kết quả. Lệnh và màn chưa dùng.
- **Bài rỗng nhường chỗ** đi theo hồ sơ đích qua sao lưu, Lưu trữ, khôi phục, xóa vĩnh viễn, kể cả khi đích đã gộp tiếp vào hồ sơ khác. `purge.rs` không phải sửa: N1 xóa đúng các mục của lượt Lưu trữ.
- **Chỉ chép hồ sơ nguồn lúc nhập gói:** bài vẫn ở đích gốc, nên hoàn tác ở bản sao không lấy bài nào.
- **Ca cũ phải bỏ:** `merging_a_profile_with_a_body_is_refused` của P-K07, vì ca này chốt đúng chỗ từ chối mà phiếu yêu cầu bỏ.
- **Ca đỏ:** 17 ca mới đều đỏ khi trả lại chỗ từ chối cũ. Vì mọi ca cùng đỏ ở một chỗ, đã gài thêm chín lỗi riêng, lỗi nào cũng bị bắt.
- **Chỗ lệch:** danh mục mục không có «Ngoại hình» (đó là một trường), bộ thử dùng `status` thay. Hoàn tác giữ đúng thứ tự mục, nhưng số `position` có thể được đánh lại liền nhau.
- **Kiểm tại máy** (Linux, đã lấy `main` 30/12): fmt, clippy, bộ kiểm tài liệu và ranh giới đạt. `cargo test` chỉ đỏ ba ca `p_c13` khi chạy bằng root; ba ca này xanh khi chạy bằng tài khoản thường. Windows chưa chạy, chờ CI.
- **Vòng 2** (Quyết định TL 30/12 17:14, lấy `main` có [P-G32](P-G32-xem-truoc-va-gop-ho-so-lenh.md)):
  - Giữ phép kiểm dấu xem trước; bỏ lý do chặn `source_has_body` ở mã, kiểu sinh và mô tả trong `loi.toml`, `lenh_nen_v0.toml`.
  - Xem trước đếm bằng đúng luật của lượt gộp: bài chưa từng có chữ không đếm; bài khuất tính cả mục lớn đang ẩn. Mọi ca gộp của phiếu nay so số xem trước với số bài thật chuyển.
  - Kiểm lại toàn bộ trên Linux: kết quả như vòng 1, vẫn chỉ ba ca `p_c13` cần tài khoản thường.
  - Hoàn tác kiểm đích đã nhả bài rồi mới ghi nguồn: ca nhập gói chỉ Sao chép hồ sơ đích trả `conflict.state`, không đổi gì. Lượt gộp đó vẫn chưa hoàn tác được; làm cho hoàn tác được thì để [P-K22](P-K22-gop-ho-so-giu-du-truong.md).
- **Tiêu hao:** hai phiên; không đo được % hạn mức và ngữ cảnh.

**Câu hỏi cho TL**

1. Mục «Từ hồ sơ …» được tác giả **đổi tên** rồi mới hoàn tác: đang gỡ mục, vì Bất biến 8 chỉ kể trường, mục nhỏ, bài mới. Có muốn giữ mục lại không?
2. Hồ sơ nguồn chỉ có chữ ở trường thì trường không sang đích, đúng như trước; để [P-K22](P-K22-gop-ho-so-giu-du-truong.md).
3. `wiki_profile_merge` trả số bài bị khuất nhưng chưa trả **mục nào** đang ẩn; lõi đã có ở `hidden_bodies`. Nút «Hiện mục» của [P-E30](P-E30-noi-gop-ho-so-wiki.md) cần mã mục: thêm trường đó vào lệnh ở P-E30?

**Đóng phiếu (TL, 30/12):** PR #1488 đã gộp vào `main` qua PR ghép #1589. Ca bài đã ẩn sẵn ở hồ sơ nguồn: P-F77.
