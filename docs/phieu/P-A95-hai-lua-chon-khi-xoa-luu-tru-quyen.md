# P-A95 · Xóa Quyển trên kho thật; xóa, lưu trữ Quyển có hai lựa chọn: nâng mức công cụ, cho hồ sơ và ý tưởng đi theo

- **Tạo lúc** 2026-12-29 20:10 (UTC+07:00)
- **Ảnh hưởng đến** hộp Xóa Quyển, hộp Lưu trữ cả Quyển.
- **Bản sửa của** Không có. Gộp P-E66 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL viết 29/12 theo A20 mục 1, đặc tả 02/12 §3 (chốt 25/12, chép vào repo ở [#849](https://github.com/nguyenvanhoang0/Lilikan/pull/849)). Bất biến 4 của [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) đang luôn chuyển các mục này về Truyện. Chủ dự án chốt 30/12 14:09 theo đề xuất. TL sửa 30/12 theo [đối chiếu giao diện 20:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2013-luu-tru.md). TL sửa 31/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0030.md). TL sửa 31/12 theo [đối chiếu giao diện 5:09](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0509-quyen.md). TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2230.md). TL sửa 1/1 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0030.md). TL sửa 31/12 theo mô phỏng [#1784](https://github.com/nguyenvanhoang0/Lilikan/pull/1784). TL sửa 31/12 theo mô phỏng [#1791](https://github.com/nguyenvanhoang0/Lilikan/pull/1791). TL sửa 1/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0930.md). TL sửa 1/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1730.md). TL sửa 2/1 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1630.md), mục 9.

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N6), UI/UX · **Mô phỏng** #1791 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M87](P-M87-ho-so-wiki-theo-quyen.md) đã gộp #1197) ([P-E33](P-E33-luu-tru-tu-trang-truyen.md) đã gộp #1247) ([P-G33](P-G33-lay-lai-quyen-du-moi-thu.md) đã gộp #1458); **Mở khóa** —

## Mục lục đọc

**17 mục · khoảng 9.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A95`; không mở cả tệp. Đọc đủ 17/17 mục trước khi sửa, ghi "Đã đọc 17/17" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A60-luu-tru-chuong-va-bao-mo-dun.md` | dòng 36–62 | 36–62 | 563 |
| 2 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 58–89 | 58–89 | 418 |
| 3 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 54–74 | 54–74 | 487 |
| 4 | `app/src/lib/features/archive/UngroupDialog.svelte` | dòng 1–90 | 1–90 | 279 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 60–425 | 60–425 | 1.407 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 171–321 | 171–321 | 442 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/archive_preview.rs` | dòng 1–213 | 1–213 | 806 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 1–121 | 1–121 | 585 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/volume_lifecycle.rs` | dòng 1–100 | 1–100 | 335 |
| 10 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 115–155 | 115–155 | 184 |
| 11 | `crates/lilikan-core/src/modules/m01_idea/placement.rs` | dòng 90–140 | 90–140 | 194 |
| 12 | `crates/lilikan-core/src/modules/m02_wiki/placement.rs` | dòng 140–195 | 140–195 | 252 |
| 13 | `app/src/lib/features/library/VolumePage.svelte` | dòng 140–195 | 140–195 | 197 |
| 14 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 35–55 | 35–55 | 2.171 |
| 15 | `crates/lilikan-core/src/foundation/n2_library/volume_undo.rs` | dòng 1–147 | 1–147 | 496 |
| 16 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tools.rs` | dòng 115–269 | 115–269 | 572 |
| 17 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 140–182 | 140–182 | 489 |

## Mục tiêu

Quyển 3 có 2 hồ sơ, 3 ý tưởng, 1 cảnh dự kiến riêng. Lưu trữ cả Quyển, tick «Cho hồ sơ, ý tưởng, cảnh dự kiến đi theo Quyển»: chúng vào Lưu trữ cùng Quyển, khôi phục Quyển thì về lại Quyển. Xóa Quyển đang bật Timeline Nâng cao trong Truyện ở Cơ bản, tick «Nâng Timeline của Truyện lên Nâng cao»: không dữ kiện nào bị ẩn.

## Bất biến

1. **Bỏ trống cả hai thì như trước phiếu này,** từng hàng; trước đó P-G33 đã cho hồ sơ, ý, cảnh dự kiến về lại Quyển khi lấy lại.
2. Chọn và phần còn lại của lượt nằm trong một giao dịch; Hoàn tác, khôi phục trả lại đủ, kể cả mức công cụ khi Hoàn tác ngay.
3. Mục nào đi theo Quyển thì chỉ về cùng Quyển; mục đã Lưu trữ riêng trước đó vẫn ở Lưu trữ.
4. Chỉ nâng mức hoặc bật, không bao giờ hạ hay tắt công cụ của Truyện.
5. Ô không có dữ liệu liên quan thì không hiện.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hai ca ở Mục tiêu | như Mục tiêu |
| 2 | Bỏ trống cả hai | như trước phiếu này |
| 3 | Lưu trữ kèm mục đi theo; Hoàn tác ngay; khôi phục từ trang Lưu trữ | về đúng Quyển, giữ liên kết, tên, thẻ |
| 3b | Chọn cả ô «đi theo Quyển» lẫn ô của lượt mệnh đề, rồi Hoàn tác | mục về đúng Quyển, lượt hiện lại; một lần bấm |
| 4 | Hồ sơ của Quyển đang được Chương ở Quyển khác nhắc tới | đi theo được; bản xem trước nêu số chỗ đang nhắc |
| 4b | Quyển 3 có 30 cảnh đã viết và 1 cảnh chưa có bản văn | hộp ghi «1 cảnh dự kiến»: chỉ cảnh **chưa có bản văn** được đếm và đi theo, đúng điều kiện của `read_planned` |
| 4c | Một Chương đã dời từ Quyển 3 sang Quyển 4, cất Quyển 3 có chọn «đi theo» | cảnh của Chương đó còn nguyên trên Timeline: cảnh đã có bản văn theo Chương của nó |
| 5 | Nâng mức rồi Hoàn tác khi tác giả đã tự đổi mức | Quyển về như cũ; **cả** phần công cụ của lượt đó giữ nguyên như hiện tại, màn nói rõ |
| 5b | Cất Quyển 3, bật Timeline cho Truyện, thêm 50 cảnh ở Quyển 4; vài tháng sau lấy Quyển 3 **từ trang Lưu trữ** | **không** đổi công cụ của Truyện; 50 cảnh còn nguyên chỗ |
| 5c | Hoàn tác ngay ở thông báo, mà Truyện đã có dữ liệu mới cần công cụ đó; lượt đổi công cụ đã quá 90 ngày | giữ công cụ, màn nói rõ; Quyển vẫn về, không lỗi |
| 6 | Hai công cụ cùng ở mức cao hơn | mỗi công cụ một ô |
| 6b | Truyện **tắt** Timeline, Quyển 3 bật riêng, xóa Quyển | ô «Bật Timeline ở Truyện để không ẩn 12 cảnh»; bỏ trống thì cảnh ẩn, không mất. Bật kèm công cụ gốc nếu cần; Hoàn tác trả về tắt |
| 6c | Mở trang Lưu trữ, xem một hồ sơ, ý hay cảnh đã đi theo Quyển 3 | hàng ghi «Cất cùng Quyển 3», nút «Khôi phục Quyển 3» như Chương đang có. Nay hàng đứng riêng, không nút, không lý do |
| 7 | Số ở bản xem trước đổi giữa lúc hộp mở và lúc bấm | đọc lại, hỏi lại, không ghi |
| 7b | Cất Quyển, bấm «Xem trong Lưu trữ», bấm Lùi; tải lại trang Quyển đang ở Lưu trữ (HD-307) | khối «Quyển 3 đang ở Lưu trữ.» kèm «Xem trong Lưu trữ», giữ «← Mùa gió chướng» và tên Quyển: Truyện đọc được mà thiếu Quyển thì hỏi `vault_archive_list` trước khi báo lỗi. Nay trang ghi «Có thể nó đã bị xóa» |
| 7c | Đọc số mục đi kèm lỗi, «Thử lại» bằng Enter (HD-308) | đọc xong focus về «Hủy» |
| 8 | Gửi lại cùng `op_id`; cùng `op_id` với lựa chọn khác | kết quả cũ; `conflict.state` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`, `crates/lilikan-core/src/foundation/n6_framework/configuration/` (tách hàm nhận giao dịch), điểm nối Quyển của `m01_idea/`, `m02_wiki/`, `m04_tl/`, và bộ thử; `src-tauri/src/library.rs`, `module_hooks.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả, phiếu cho phép); `app/src/lib/features/structure/`, `features/archive/` (hai hộp, danh sách ở trang Lưu trữ, `vi.json`), `features/library/VolumePage.svelte` (ca 7b), `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Cần migration thì nêu DDL ở kế hoạch. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Hai lệnh sẵn có thêm trường tùy chọn: danh sách công cụ cần nâng mức; cờ cho mục đi theo. Bản xem trước (`vault_archive_preview`) trả số hồ sơ, ý tưởng, cảnh dự kiến và công cụ ở mức cao hơn.
- Sửa kèm câu ở hộp Lưu trữ: bỏ vế «chuyển sang Neo cần gắn lại» ở `chapter_note_timeline`, `volume_note`, thay bằng «Cảnh trên Timeline giữ lại, khôi phục Chương thì trở về đúng chỗ.».
- Ca 6b: xem trước trả thêm công cụ «Truyện đang tắt, Quyển đang bật» kèm số mục; trường gửi lên nhận một mức hoặc «bật». Dưới ô có dòng «Quyển 1, Quyển 2 cũng sẽ có Timeline.», vì Quyển đang theo Truyện sẽ bật theo.
- Ca 6c: `vault_archive_list` trả thêm Quyển của lượt cất cho hồ sơ, ý, cảnh (`n2_library/archive_list.rs`). A20 chưa vẽ ca 6b: ghi Chỗ lệch.
- N2 không ghi bảng của M1, M2, M4: `VolumeLifecycleHook` thêm hai hàm có cách làm mặc định, một hàm đếm cho bản xem trước, một hàm trả các mục đi theo Quyển; bộ thử giả không phải sửa.
- N6: `cfg_module_set`, `change_tools` nay tự mở giao dịch. Tách phần lõi nhận `&Transaction`, lệnh cũ gọi lại; Bất biến 2 cần điều này.
- Ca 4: «số chỗ đang nhắc» đếm tên đã nối (chỉ hàng `confirmed`) và nguồn trích của M2, không hỏi mô-đun khác.
- Hộp Lưu trữ Quyển **đã có** ô «Ẩn luôn các lượt này» của [P-E42](P-E42-noi-man-menh-de.md): giữ nguyên, đứng dưới ô «đi theo Quyển». Chữ của ô đổi theo [P-F65](P-F65-trang-luu-tru-xem-duoc-chu.md) ca 13.
- **Hộp nào có ô nào:** Xóa Quyển chỉ có ô nâng mức hoặc bật công cụ. Lưu trữ có ô «đi theo Quyển»; ô nâng mức chỉ hiện khi **không** chọn đi theo mà còn mục về Truyện sẽ bị ẩn. Gửi sai cặp thì `input.invalid`.
- Chỉ **Hoàn tác ở thông báo** trả mức cũ của công cụ; lấy lại từ trang Lưu trữ thì không đụng tới (ca 5b). `notfound.object` của phần công cụ cũng coi là giữ nguyên.
- Ca 5: dùng nguyên luật của `change_tools`, tức hoàn tác cả lượt hoặc không. Phần công cụ trả `conflict.state` (luật đó kiểm trước khi ghi) thì bỏ qua phần ấy, vẫn hoàn tác Quyển và các mục đi theo, và `LibVolumeDeleteUndoRes` có cờ `tools_kept`. Không thêm luật giữ riêng từng dòng.
- Ca 6b: trường gửi lên là danh sách { công cụ, một mức hoặc «bật» }; công cụ gốc do N6 tự bật theo luật sẵn có.
- Ca 7: `vault_archive_preview` trả `stamp` (các số đếm và mức công cụ); lệnh xóa, cất nhận `stamp`, lệch thì `conflict.stale`, không ghi. Vắng `stamp` thì như nay.
- Ca 8: hai lựa chọn ghi vào phần `after` của lịch sử cấu trúc, để lượt gửi lại so được; so ở **cả** nhánh Lưu trữ của `previous_delete`, nay chỉ nhánh xóa so.
- `LibVolumeDeleteReq` thêm trường tùy chọn nên thôi `Copy`: được sửa chỗ dựng kiểu này ở bộ thử của mọi phần (khoảng 14 tệp), chỉ thêm trường trống.
- Menu ⋯ của Chương **không** thêm «Xóa»: «Lưu trữ» cho cùng kết quả và nói rõ hơn; phím Delete ở hàng Chương mở cùng lượt Lưu trữ. A20 vẽ «Xóa»: ghi Chỗ lệch (HD-250).
- Hộp Lưu trữ, xóa Quyển nêu số hồ sơ Wiki của Quyển sẽ về Truyện, khi có.
- Câu ở hộp có hai bản: chưa chọn thì mục của Quyển chuyển lên Truyện, đã chọn thì đi theo Quyển.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px.
- **Ngoài miền:** chọn từng mục đi theo; lưu trữ nhiều Quyển một lượt.

## Phần 2 · Xóa Quyển trên kho thật, nội dung ở lại Truyện (từ P-E66 cũ)

### Mục tiêu

Ở trang Quyển 2, tác giả bấm ⋯ › Xóa Quyển…. **Một** hộp nói chỉ bỏ nhóm Quyển, năm Chương ở lại. Bấm «Xóa Quyển, giữ nội dung»: Quyển 2 mất, năm Chương **giữ đúng số và vị trí kể**, nằm ngoài Quyển; thông báo có Hoàn tác. «Lưu trữ cả Quyển…» là nút phụ của hộp.

### Phạm vi sửa

`app/src/lib/features/archive/`, `features/library/VolumePage.svelte` (một mục menu), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`. Không sửa lõi.

### Hợp đồng

- Lệnh `lib_volume_delete`, chế độ dời lên Truyện ở nút chính, `archive` ở nút phụ; Hoàn tác bằng `lib_volume_delete_undo`, riêng nhánh lưu trữ thì `vault_restore` như bảng của [P-E33](P-E33-luu-tru-tu-trang-truyen.md).
- Hộp theo `UngroupDialog`; số Chương đọc bằng `vault_archive_preview`. Quyển trống: xóa ngay, không hộp, có Hoàn tác.
- Chọn lưu trữ thì mở hộp Lưu trữ; Hủy ở hộp đó thì **đóng hẳn** (chốt 25/12).
- Bản thảo của Quyển đi theo như chốt 24/12. Hai ô chọn làm ở Phần 1; nên làm Phần 2 trước.
- Xóa xong về trang Truyện, tiêu điểm vào khối vừa nhận Chương.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; Quyển 1.000 Chương.
- **Ngoài miền:** xóa Chương, xóa vĩnh viễn.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; bộ thử xóa, lưu trữ, khôi phục Quyển sẵn có đạt, không sửa kỳ vọng.
- [ ] **Người kiểm:** xem hai hộp trên Windows.
- [ ] Phần 2: Đi hết Mục tiêu và nhánh lưu trữ qua lệnh thật; Hoàn tác cả hai, Chương về đúng Quyển, đúng thứ tự.
- [ ] Phần 2: Hoàn tác khi Quyển khác đã đổi: có câu báo. Hết hạn chờ rồi bấm lại: thành công.
- [ ] Phần 2: Kho chỉ đọc: mục mờ.
- [ ] Phần 2: **Người kiểm:** thử trên Windows với kho thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật bản thảo đi theo Quyển.

## Bàn giao

Điền trước khi mở PR.
