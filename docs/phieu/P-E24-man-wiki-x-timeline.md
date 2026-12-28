# P-E24 · Màn Wiki × Timeline: dữ kiện của hồ sơ theo từng Chương

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** tab Wiki × Timeline; phiếu nối lệnh 9-7 về sau.
- **Bản sửa của** Không có. Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Phần hình của hàng 9-7, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), tách khỏi phần lệnh vì phần lệnh còn chờ [P-M85](P-M85-codec-goi-du-kien-theo-moc.md).

- **Làn** B · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), [P-D07](P-D07-du-lieu-mau-dot-4.md), [P-M59](P-M59-hop-dong-doc-moc-v1.md) đã gộp); **Mở khóa** 9-7 (lệnh và nối màn, dự kiến)

## Mục lục đọc

**8 mục · khoảng 5.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E24`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | dòng 35–74 | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 151–175 | 151–175 | 197 |
| 3 | `docs/thiet-ke/van-ban/A5-Wiki-x-Timeline.md` | dòng 50–140 | 50–140 | 1.907 |
| 4 | `docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` | dòng 462–466 | 462–466 | 687 |
| 5 | `crates/lilikan-core/src/contracts/facts.rs` | dòng 1–120 | 1–120 | 544 |
| 6 | `docs/phat-trien/hop-dong/doc/moc.v1.toml` | dòng 1–40 | 1–40 | 559 |
| 7 | `docs/phieu/P-D07-du-lieu-mau-dot-4.md` | dòng 29–52 | 29–52 | 594 |
| 8 | `docs/phieu/P-M63-giu-ban-ghi-da-go.md` | dòng 38–40 | 38–40 | 147 |

## Mục tiêu

Mở Wiki × Timeline của «Mùa gió chướng», tác giả thấy Ông Sáu, Hạnh, Đèn bão theo từng Chương. Nghề của Ông Sáu đổi ở Chương «Cầu Bến Gió»; nơi ở của Hạnh từ Chương đó là «Chưa xác định»; người giữ Đèn bão hiện «Cần đối chiếu» với cả hai bản ghi. Sửa một bản ghi, gỡ một bản ghi rồi Hoàn tác.

## Phạm vi sửa

`app/src/lib/features/facts-timeline/` (mới), `app/tests/facts-timeline.spec.js` (mới), một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`, `workspace.json`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

**A25 mục 4 là gốc cây khối** (`docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` dòng 462–466); A5 mục 4 và 6 cho ký hiệu và quy tắc. A5 rộng hơn phần lõi có: chỉ vẽ trục Được kể, lớp Trạng thái, góc nhìn Sự thật. Không vẽ trục Xảy ra, lớp Quan hệ và Người biết, góc nhìn Độc giả, POV, nhân vật, thử dời sự kiện; ghi vào «Chỗ lệch bản sao».

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `facts-timeline` (`tab`), nhận `?profile=<id>`, `?chapter=<id>` để mở đúng giao điểm. Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `facts_timeline.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm trong `sample.ts`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Lưới:** cột là Chương theo thứ tự kể, gom theo Quyển; mỗi hồ sơ một hàng đầu và các hàng trường có bản ghi. Các cột liền nhau cùng giá trị gộp thành một băng. Hàng đầu và cột tên giữ khi cuộn; lưới cuộn hai chiều trong khung.
- **Bốn cách hiện**, khác nhau bằng chữ hoặc nét chứ không chỉ màu: có giá trị; «Chưa xác định» (tác giả chưa quyết; do mất Chương làm biên, `boundary_missing`, thì ghi «Chưa xác định · mất Chương làm mốc» kèm lối Sửa bản ghi, và `sample.ts` có một bản ghi như vậy); ô trống (chưa có bản ghi); «Cần đối chiếu» (nhiều giá trị chồng nhau). Còn tiếp diễn thì có ▸ ở cột cuối; biên chưa rõ thì ghi chữ.
- **Chọn:** bấm tên hồ sơ giữ Chương, bấm số Chương giữ hồ sơ; dòng đọc giao điểm nói bằng câu. Bàn phím đi bốn chiều, Enter là «Xem tại mốc».
- **Khung Tại mốc:** giá trị, khoảng hiệu lực, căn cứ, biến chuyển trước và sau; «Cần đối chiếu» liệt kê đủ các bản ghi.
- **Ghi từ Chương này**, **Sửa bản ghi…** (Giá trị, Hiệu lực từ và đến; Căn cứ chỉ đọc «Tác giả xác lập»), **Gỡ bản ghi**. Trường và kiểu giá trị theo từ điển trường của M2; hồ sơ, Chương chọn bằng `Picker`. Gỡ không kéo dài bản ghi trước ([P-M63](P-M63-giu-ban-ghi-da-go.md) Bất biến 3, thắng A25): không còn bản ghi nào phủ thì nói «Từ Chương này chưa có giá trị», còn bản ghi khác thì nêu giá trị đó. Mỗi lượt có Hoàn tác.
- Kết quả tra tại mốc trong bản mẫu là bảng tính sẵn ở `sample.ts`, theo hình của `moc.v1`; lượt sửa mẫu hỗ trợ là đổi giá trị, gỡ, ghi mới ở Chương cuối. Không viết lại luật khoảng của lõi.
- **Lọc hồ sơ:** chọn nhiều bằng `Picker`; mặc định các hồ sơ có bản ghi.
- **Tình huống** (`?state=`): `first` (chưa bản ghi nào), `loading`, `no_match`, `read_only`, `off` (Timeline hoặc dữ kiện theo mốc tắt, nêu cái nào), `many` (100 hồ sơ, 300 Chương).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast` (`toast.ts`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Bộ chọn có ô lọc, nhóm, chọn nhiều: `app/src/lib/ui/overlay/Picker.svelte`. Dữ liệu mẫu đợt 4: [P-D07](P-D07-du-lieu-mau-dot-4.md) (đã gộp #986).

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; bản ghi neo theo cảnh hoặc giờ thế giới.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [ ] Sáu bản ghi của P-D07 hiện đúng băng; bốn cách hiện phân biệt được khi bỏ màu.
- [ ] `many`: cuộn không giật thấy rõ, chỉ vẽ phần đang thấy; ghi số đo.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp. Không có nút nào bấm mà không làm gì.
- [ ] Không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR, không commit; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Lệnh thật; các phần của A5 nêu ở Thiết kế; sửa hồ sơ Wiki.

## Bàn giao

Điền trước khi mở PR.
