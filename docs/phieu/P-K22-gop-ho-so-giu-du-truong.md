# P-K22 · Gộp hai hồ sơ: một bên có thì bổ sung, hai bên khác nhau thì tác giả chọn (lõi và hộp Gộp)

- **Tạo lúc** 2026-12-30 10:45 (UTC+07:00)
- **Ảnh hưởng đến** Wiki.
- **Bản sửa của** Không có. Gộp P-F64 vào phiếu này 30/12 17:00 để làm trong một PR (chủ dự án 30/12 16:50). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. [Đối chiếu giao diện 30/12 10:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1010-wiki-dung.md), HD-164. TL đã đọc `merge_profiles_with_hooks`: chỉ chuyển giá trị **trỏ tới** hồ sơ, `field_choices` luôn ghi `{}`; trường của chính hồ sơ bị gộp ở lại đó. TL sửa 30/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1130.md). TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md). TL sửa 30/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1330.md). TL trả lời câu của lượt duyệt vòng 2 ở #1568 (P-E30) 31/12. TL sửa 31/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1530.md). TL sửa 31/12 theo [đối chiếu giao diện 31/12 18:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1810-wiki-danh-sach.md), HD-379, HD-380. TL sửa 31/12 theo [đối chiếu giao diện 31/12 20:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/2010-wiki-dung.md), HD-391 đến HD-394. TL sửa 31/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2130.md). TL sửa 1/1 theo mô phỏng [#1708](https://github.com/nguyenvanhoang0/Lilikan/pull/1708). TL sửa 1/1 theo mô phỏng [#1718](https://github.com/nguyenvanhoang0/Lilikan/pull/1718). TL sửa 1/1 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0130.md). TL sửa 1/1 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0230.md). Ca 11 của phần màn từ [đối chiếu mục đích 1/1 15:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1516-luu-tru-xoa.md) (MD-367).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N0), Hợp đồng, UI/UX · **Mô phỏng** #1718 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md) đã gộp) ([P-G32](P-G32-xem-truoc-va-gop-ho-so-lenh.md) đã gộp #1473) ([P-K09](P-K09-gop-ho-so-co-bai-viet.md) đã gộp #1488) ([P-E30](P-E30-noi-gop-ho-so-wiki.md) đã gộp #1568); **Mở khóa** [P-K25](P-K25-viec-can-xem-sau-khi-gop-ho-so.md)

## Mục lục đọc

**10 mục · khoảng 3.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K22`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 43–100 | 43–100 | 249 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 160–319 | 160–319 | 457 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 347–439 | 347–439 | 324 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle/bodies.rs` | dòng 113–156 | 113–156 | 205 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/commands/merge.rs` | dòng 1–120 | 1–120 | 484 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/read_model.rs` | dòng 426–470 | 426–470 | 149 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 80–95 | 80–95 | 31 |
| 8 | `app/src/lib/features/wiki-browse/merge.ts` | dòng 121–265 | 121–265 | 577 |
| 9 | `app/src/lib/features/wiki-browse/MergeDialog.svelte` | dòng 1–190 | 1–190 | 752 |
| 10 | `docs/thiet-ke/van-ban/F7-Xoa-Quyen-gop-ho-so.md` | dòng 193–202 | 193–202 | 412 |

## Mục tiêu

Hồ sơ «Ông lái đò» ghi Tuổi 61, Nghề «Lái đò»; hồ sơ «Ông Sáu» ghi Tuổi 58, chưa có Nghề. Gộp vào «Ông Sáu»: Nghề được bổ sung, Tuổi thì tác giả chọn 58, 61 hay giữ cả hai. Nay gộp xong thì Nghề và 61 biến khỏi trang «Ông Sáu», tưởng như mất.

## Bất biến

1. Không trường nào mất: mỗi giá trị của hồ sơ bị gộp hoặc sang hồ sơ giữ lại, hoặc nằm trong nhật ký gộp để hoàn tác.
2. Hoàn tác trả đủ cả hai bên như trước lúc gộp; trường đã sửa sau khi gộp thì `conflict.state`, không đổi gì.
3. Hai bên khác nhau mà không có lựa chọn thì không gộp; lõi không tự chọn thay.
4. Giá trị có mốc thời gian giữ nguyên mốc.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, chọn 61 | Nghề «Lái đò», Tuổi 61; hoàn tác trả hai hồ sơ như cũ |
| 2 | Hai bên giống hệt nhau (sau khi bỏ khoảng trắng đầu cuối) | giữ một, không hỏi |
| 3 | Trường **trỏ tới hồ sơ khác** (danh sách) | gộp lại, bỏ trùng, không hỏi. Bí danh **không** chép: tên cũ đã đọc qua chuyển hướng |
| 4 | Khác nhau, chọn «Giữ cả hai» | có ở **mọi** trường khác nhau (F7): giá trị thứ hai thành trường riêng «Tuổi (từ Ông lái đò)» như ca 7. |
| 4b | Trường có cờ «nhiều điều» ([P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md)): Sức khỏe «yếu tim» và «mù một mắt» | giữ cả hai điều trong **cùng trường**, bỏ trùng, không hỏi, như ca 3 |
| 5 | Thiếu lựa chọn cho một trường khác nhau | từ chối, nêu các trường còn thiếu |
| 6 | Trạng thái theo mốc (M7) | giữ như nay: khác mốc nối chuỗi, mâu thuẫn vào Cần đối chiếu ([P-K12](P-K12-loai-cua-muc-can-xem-khi-gop.md)); không bắt chọn lúc gộp |
| 6b | Tóm tắt, ảnh đại diện | bên trống thì bổ sung. Hai bên khác nhau: cả hai chỉ chọn một, vì tóm tắt chỉ nhận một dòng 200 ký tự. Bên không chọn nằm ở `dropped` để hoàn tác |
| 6c | Loại của hồ sơ | gộp lại, bỏ trùng; hoàn tác trả đúng. Giữ «Ông Sáu» chưa có loại, gộp «Ông lái đò» loại Nhân vật có hai kỹ năng: hai kỹ năng theo về «Ông Sáu». **Tag** không chép: đọc qua chuyển hướng như [P-F17](P-F17-tag-cua-ho-so-wiki.md) ca 7 |
| 7 | Trường tự tạo cùng tên khác kiểu; mục và trường đang ẩn | thành hai trường, tên kèm «(từ Ông lái đò)»; trường ẩn vẫn chuyển |
| 7b | «Nghề: Lái đò» có nguồn ở Chương 12 ([P-K20](P-K20-nguon-cua-ho-so.md)); gộp vào Ông Sáu | nguồn hiện đúng ở trường Nghề của Ông Sáu, kể cả ở «Tuổi (từ Ông lái đò)». Trường không được chọn thì nguồn hiện ở cấp hồ sơ |
| 7c | «Kẻ lạ mặt» có tag «Nghi phạm», gộp vào Ông Sáu; bấm bỏ tag đó ở Ông Sáu | bỏ được, có Hoàn tác; hoàn tác lượt gộp sau đó thì tag vẫn ở trạng thái đã bỏ. Nay không có nút, lệnh báo thành công mà không đổi gì |
| 8 | Trường trỏ tới hồ sơ thứ ba; trỏ tới chính hồ sơ kia | chuyển như nay; tự trỏ thì vào Cần đối chiếu |
| 9 | Gộp A vào B, B vào C, hoàn tác | theo thứ tự của [P-M83](P-M83-hoan-tac-gop-moi-nhat-truoc.md) |
| 10 | Gửi lại cùng `op_id`; nhật ký gộp cũ có `field_choices` rỗng | một lượt; hoàn tác lượt cũ vẫn chạy như nay |
| 11 | Sao lưu, phục hồi, nhập gói sau khi gộp | đủ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` và bộ thử. Cột `field_choices`, `dropped` của `wiki_merges` đã có: không migration. `src-tauri/src/wiki.rs`: tham số lựa chọn của `wiki_profile_merge` và danh sách trường ở `wiki_merge_preview` (hai lệnh của P-G32). `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả hai lệnh đó, phiếu cho phép); tệp sinh. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): dạng của `field_choices` và `dropped` (khớp `package/records.rs`), cách ghép với bài viết của P-K09.
- **«Giữ cả hai»** (ca 4, 7): tạo một trường tự tạo «Tuổi (từ Ông lái đò)» bằng đúng đường tạo trường của trang soạn, nên nó có mặt ở danh sách trường của Truyện như mọi trường tự tạo. Không thêm cột, không migration. Hoàn tác thì gỡ, trừ khi hồ sơ khác đã dùng.
- Nhận diện trường bằng mục cộng mã trường; một bên có nhiều dòng cùng mã thì so cả nhóm. Ca 7: hai trường tự tạo khác mã mà cùng tên cũng thành trường «(từ …)».
- Tên «Tuổi (từ Ông lái đò)» đã có thì thêm số như `free_name` ở `lifecycle/bodies.rs`. Trường kiểu chọn thì chép cả danh sách lựa chọn; hoàn tác gỡ lựa chọn trước, định nghĩa sau.
- `hidden_section` của nhật ký chuyển bài đổi sang nhiều mục, nhật ký cũ vẫn đọc được.
- Hàng 10 của Phần 2: `rel_list` cần ngữ cảnh của Truyện, lấy qua `libStoryGet`; hồ sơ Dùng chung thì không hỏi theo quan hệ.
- Ca 7b: nhật ký gộp nhớ trường nào sang trường nào, lúc đọc mới đổi chỗ hiện; không dời hàng nguồn. Ca 7c: lệnh gỡ tag của P-F17, gọi trên hồ sơ giữ lại, gỡ cả liên kết ở các hồ sơ đã gộp vào nó.
- `unrelated`, `fields_left` giữ trong kiểu trả về, màn thôi dùng.
- Hàm gộp nhận danh sách lựa chọn theo mã trường; thêm một hàm **chỉ đọc** trả trường bổ sung, trường khác nhau để [P-E30](P-E30-noi-gop-ho-so-wiki.md) hiện ở xem trước.
- Lõi dùng hàm đọc trường sẵn có, không tự đọc thẳng bảng.
- **Phần 2 (bảng chọn) phải đi cùng PR:** thiếu nó thì mọi cặp hồ sơ có trường khác nhau bị từ chối mà không có chỗ chọn.
- `wiki_merge_preview`, `wiki_profile_merge` trả thêm `hidden_bodies`, nêu **đủ** mọi mục phải mở cho mỗi bài (mục lớn và mục nhỏ), để màn bỏ phần tự tìm (`covering` ở `wiki-browse/merge.ts`; `covering` ở `lifecycle/bodies.rs` nay dừng ở mục ẩn đầu tiên, phải sửa). Kèm ca mục lớn và mục nhỏ cùng ẩn, và một ca so cầu mẫu với lõi thật.
- Gộp **loại** của hồ sơ trước khi gọi các mô-đun, vì phần Quan hệ xét theo loại đang có; xem trước đếm theo loại đã gộp; hoàn tác gỡ loại sau cùng.

- Việc ở Cần xử lý sau khi gộp là của [P-K25](P-K25-viec-can-xem-sau-khi-gop-ho-so.md). P-K20 (#1584), P-F17 (#1569) sửa cùng `m02_wiki/`, `wiki-browse/`, đang vào `main` ở #1680: bắt đầu sau đó.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06; hồ sơ 200 trường.
- **Ngoài miền:** gộp ba hồ sơ một lượt; điểm độ khớp.

## Phần 2 · Hộp Gộp hồ sơ: chọn trường khi hai bên khác nhau (từ P-F64 cũ)

### Mục tiêu

Gộp «Ông lái đò» vào «Ông Sáu»: hộp kể Nghề sẽ được bổ sung, còn Tuổi khác nhau, 58 và 61, thì chọn một ngay tại đó rồi mới gộp.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | nhóm «Bổ sung» chỉ đọc; nhóm «Khác nhau» mỗi trường hai lựa chọn kèm tên hồ sơ, trường nào cũng có thêm «Giữ cả hai», trừ tóm tắt và ảnh đại diện |
| 2 | Còn trường chưa chọn | nút Gộp mờ, ghi «Còn 2 trường chưa chọn»; bấm thì tới trường đầu tiên chưa chọn |
| 3 | «Đổi bên giữ lại» | lựa chọn giữ theo giá trị, không theo bên |
| 4 | Không có trường nào khác nhau | không hiện nhóm này, gộp được ngay |
| 5 | 40 trường khác nhau; giá trị dài | nhóm cuộn riêng, có «Lấy hết của «Ông Sáu»»; giá trị cắt ba dòng, bấm thì mở đủ |
| 6 | Hồ sơ đổi trong lúc hộp mở | xem trước lại, lựa chọn của trường không đổi còn nguyên |
| 7 | Hồ sơ khác nhãn vẫn chọn được, bị chặn rồi vẫn hiện chiều gộp và năm nhóm số 0 (HD-379) | trong danh sách thì mờ kèm lý do; khi bị chặn chỉ còn ô chọn và dải lý do |
| 8 | Focus về `body` khi: «Thử lại» xong; «Đổi bên giữ lại» lúc lượt đếm còn chạy; bấm Gộp mà hai hồ sơ đã đổi; «Xem trước lại» xong. Gộp xong ở bên giữ thì focus ở ⋯ (HD-380, HD-394) | về ô chọn; ở lại nút đó; vào «Xem trước lại»; về ô chọn. Gộp xong luôn vào tên hồ sơ |
| 9 | Hai hồ sơ cùng tên «Ông Sáu»: hai dòng để chọn và câu «Giữ «Ông Sáu»…» giống hệt nhau (HD-391) | mỗi dòng, mỗi bên có thêm tóm tắt, không có thì «3 trường · 9 chỗ dùng»; bên đang mở ghi «hồ sơ đang mở». Cùng cách với hàng 21 của [P-F54](P-F54-danh-sach-wiki-tim-lai-duoc.md) |
| 10 | Ông Sáu và Sáu Bé, quan hệ «anh em»: gộp ngay, không hỏi (HD-392) | có quan hệ nối thẳng thì hiện dải ngay khi chọn và hỏi lần hai: ««Ông Sáu» và «Sáu Bé» là anh em nên có thể là hai người.», tên quan hệ đọc bằng `rel_list`, còn nữa thì «và 2 quan hệ khác»; Tên không chung từ nào vẫn là lý do; bỏ lý do «không có quan hệ». TL sửa ca 13 của P-E30, vốn viết ngược với F7 |
| 11 | Ba câu ở hộp Gộp nói quan hệ tự trỏ «vào Lưu trữ», mà trang Lưu trữ không có | «… quan hệ giữa hai hồ sơ không còn hiện; Hoàn tác gộp thì trở lại.» |

### Phạm vi sửa

`app/src/lib/features/wiki-browse/` (hộp Gộp thật: `MergeDialog.svelte`, `merge.ts`, `vi.json`; hộp cũ ở `wiki-usage/` không đụng), `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

### Hợp đồng

- Danh sách trường lấy từ `wiki_merge_preview`; giao diện không tự so.
- Tóm tắt, ảnh đại diện nằm cùng nhóm này.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** sửa giá trị ngay trong hộp.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Phần 2
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3 đỏ trước khi sửa.
- [x] Phần 2: Mọi ca của Bảng ca. Riêng ca 9, xem câu hỏi 1 ở Bàn giao.
- [ ] Phần 2: **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Gộp bài viết của mục (P-K09).

## Bàn giao

- **Đã đọc** 10/10. Đọc thêm `lifecycle/preview.rs`, `lifecycle/purge.rs`, `citations/reader.rs`, `value.rs`, `definition.rs`, `package/copies.rs`, `package/load.rs` vì nhật ký gộp đi qua các chỗ đó.
- **Cách làm.** Gộp **chép** trường sang hồ sơ giữ lại, hàng của hồ sơ cũ ở yên. `moved_links.profile` nhớ hàng nào sang hàng nào, trường đã tạo, loại đã thêm; `field_choices` là `{"choices": […]}`; `dropped` giữ giá trị không được chọn của cả hai bên. Nhật ký cũ vẫn hoàn tác.
- **Chạm ngoài Phạm vi, phiếu cần mới làm được:** `contracts/profile_merge.rs` (loại sau khi gộp cho xem trước, `uses_field`, loại mục `self_field`); `m03_rel/direct/merge/survey.rs` (đếm kỹ năng theo loại đã gộp); `m07_facts/merge.rs` (không gỡ trường đang có dữ kiện); `ui/overlay/Dropdown.svelte`, `choice.ts` (lựa chọn mờ); `src-tauri/src/tests/`, `tools/ci_scope.sh` (một dòng cho tệp mẫu).
- **Ca cũ đổi kỳ vọng** vì phiếu đổi hành vi: `tests/tags.rs`, `tests/text_links/citations.rs`, `tests/lifecycle.rs`, `wiki-merge.spec.js`, `wiki-tags.spec.js`. Bỏ ca «chỉ nêu số bài»: lõi nay nêu đủ mục.
- **Chỗ lệch bản sao:** F7 không vẽ «Lấy hết của…», nút mở giá trị dài, dải nhắc quan hệ.
- **Câu hỏi cho TL:** không còn. Ba câu cũ TL đã trả lời 02/01: ô chọn không cần số; trường ở mục ẩn để vậy; nghĩa mới của `fields_left` được.
- **Sửa vòng 1:** nhận bản của gói mà trường do lượt gộp chép đổi giá trị hay bị gỡ thì hoàn tác trả `conflict.state`, như sửa tay (`package/incoming.rs`, `package/load/fields.rs`; so lựa chọn sau khi đổi về ID ở máy). Ca đỏ trên mã cũ: `taking_an_edit_of_a_merged_field_blocks_undo`, `a_merged_field_edited_and_put_back_by_imports_still_blocks_undo`; ca kề `taking_a_profile_whose_merged_fields_are_unchanged_keeps_undo`. Nhiều hàng cùng trường giữ thứ tự của nguồn: `several_rows_of_one_field_keep_their_order`, đỏ trên mã cũ. Chạy: `cargo test -p lilikan-core --lib -- merged_fields merge_fields`.
- **Giới hạn đã biết:** hai hồ sơ cùng trỏ tới một người, trong đó một chỗ đến từ lượt gộp khác; hoàn tác riêng lượt kia thì tên cũ chỉ hiện lại ở hồ sơ giữ lại sau khi hoàn tác cả lượt này. Không mất dữ liệu. Nhiều hàng cùng trường chép vào giữa trang thì có thể xen với trường đứng ngay sau, vì lượt gộp không dời trường khác.
