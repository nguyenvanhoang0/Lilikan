# P-F17 · Hồ sơ Wiki gắn được tag, danh sách lọc theo tag

- **Tạo lúc** 2026-12-29 23:10 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Thư viện.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2212-ho-so-wiki.md), MD-35; chủ dự án đồng ý 29/12 23:05: bản đầu có gắn và lọc, màu và trang quản lý để sau. Bảng `wiki_tags`, `wiki_tag_links` có từ migration đầu; sao chép hồ sơ và gói sao lưu đã mang theo tag. Còn thiếu ca dùng, lệnh và màn. TL sửa 30/12 theo mô phỏng [#1418](https://github.com/nguyenvanhoang0/Lilikan/pull/1418). TL sửa 30/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1330.md). TL chốt 30/12 theo mô phỏng vòng 2 [#1429](https://github.com/nguyenvanhoang0/Lilikan/pull/1429).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Mô phỏng** #1429 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã gộp #1249); **Mở khóa** —

## Mục lục đọc

**19 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F17`; không mở cả tệp. Đọc đủ 19/19 mục trước khi sửa, ghi "Đã đọc 19/19" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/tags.rs` | dòng 37–58 | 37–58 | 103 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/tags.rs` | dòng 113–151 | 113–151 | 155 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/tags.rs` | dòng 188–214 | 188–214 | 65 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 162–191 | 162–191 | 110 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/read_model.rs` | dòng 229–269 | 229–269 | 203 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 241–321 | 241–321 | 292 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/copy.rs` | dòng 182–219 | 182–219 | 163 |
| 8 | `app/src/lib/features/wiki-browse/WikiBrowse.svelte` | dòng 50–190 | 50–190 | 429 |
| 9 | `app/src/lib/features/ideas/IdeaDetail.svelte` | dòng 50–100 | 50–100 | 224 |
| 10 | `app/src/lib/features/ideas/IdeaDetail.svelte` | dòng 190–235 | 190–235 | 80 |
| 11 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 714–718 | 714–718 | 79 |
| 12 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 73–87 | 73–87 | 76 |
| 13 | `crates/lilikan-core/src/common/tag_name.rs` | dòng 1–12 | 1–12 | 41 |
| 14 | `app/src/lib/features/wiki-browse/browse.ts` | dòng 13–48 | 13–48 | 153 |
| 15 | `app/src/lib/features/wiki-browse/live.ts` | dòng 108–125 | 108–125 | 98 |
| 16 | `app/src/lib/features/wiki-browse/profile-writer.ts` | dòng 1–60 | 1–60 | 284 |
| 17 | `app/src/lib/features/ideas/IdeaDetail.svelte` | dòng 218–275 | 218–275 | 100 |
| 18 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 333–342 | 333–342 | 42 |
| 19 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 40–70 | 40–70 | 184 |

## Mục tiêu

Truyện có 200 nhân vật thuộc bốn phe. Mở hồ sơ Ông Sáu, bấm «Thêm tag…», chọn «Tạo tag mới…», gõ «Bến Gió», Enter. Ở hồ sơ kế tiếp, «Bến Gió» đã có sẵn trong menu. Về danh sách, chọn Tag «Bến Gió»: chỉ còn người của phe đó.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; đóng app mở lại | như Mục tiêu |
| 2 | Gõ «bến  gió» khi đã có «Bến Gió» | dùng lại tag cũ, giữ cách viết cũ |
| 3 | Tag trùng tên ở Truyện và ở Dùng chung | bộ lọc một mục, ra hồ sơ của cả hai nơi |
| 4 | Lọc Tag cùng lúc với Loại, Nguồn, ô tìm | giao của các điều kiện; quay lại từ hồ sơ thì bộ lọc còn |
| 5 | Bỏ tag khỏi hồ sơ cuối cùng đang mang nó | tag rời bộ lọc và gợi ý; đang lọc tag đó thì về «Mọi tag» |
| 6 | Vừa bỏ tag, bấm Hoàn tác | gắn lại |
| 7 | Gộp hồ sơ có tag | hồ sơ giữ lại hiện cả tag của hồ sơ đã gộp, mờ, ghi «từ hồ sơ đã gộp», lọc ra được; hoàn tác gộp thì về chỗ cũ |
| 8 | Hồ sơ ở Lưu trữ | xem được tag, không sửa; tag chỉ còn ở hồ sơ Lưu trữ thì không vào bộ lọc |
| 9 | Tên trống; có ký tự điều khiển | báo ở ô, chữ còn nguyên |
| 10 | Kho chỉ đọc; Wiki tắt | nút ghi mờ kèm lý do; vẫn xem và lọc |
| 11 | Hết hạn chờ rồi gửi lại cùng `op_id`; gắn hai lần | một tag, một liên kết, một sự kiện |
| 12 | Enter khi đang ghép Telex | không gửi |
| 13 | Truyện 5.000 hồ sơ, 100 tag | số câu SQL không tăng theo số hồ sơ; đổi bộ lọc không khựng |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (tệp mới `tags.rs`; sửa `mod.rs`, `read_model.rs`, `commands.rs`) và bộ thử; `src-tauri/src/wiki.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh mới và mô tả hai lệnh đọc, phiếu cho phép); `app/src/lib/bridge/`; `app/src/lib/features/wiki-browse/`; `app/tests/`; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- `wiki_profile_tag_set` { `op_id`, `profile_id`, `name`, `linked` }: gắn thì tìm tag cùng tên trong phạm vi của **hồ sơ**, chưa có thì tạo với ID là `op_id`, rồi liên kết trong cùng giao dịch; gỡ thì bỏ liên kết. So tên bằng `normalized_name` ở `common/tag_name.rs`. Kiểm quyền sửa và phát sự kiện như `set_profile_types`; không đổi gì thì không phát.
- `wiki_tag_list` { `scope_id` }: các tag đang có hồ sơ dùng trong phạm vi đó, xếp theo tên bỏ dấu.
- `wiki_profile_get` trả thêm `tags` (tên, có phải từ hồ sơ đã gộp không); mỗi hàng `wiki_profile_list` trả thêm tên các tag. Tag của hồ sơ đã gộp đọc theo lối của `read_other_names`, không ghi gì khi gộp; khác một chỗ: tag có ở **cả hai** hồ sơ thì tính là của hồ sơ giữ lại (`min(merged)`, không phải `max`), gỡ được.
- Danh sách lọc ở giao diện trên các hàng đã đọc, như Loại và Nguồn. Chưa có tag nào thì **không** hiện bộ lọc Tag.
- Trang hồ sơ: hàng «Tag» ngay dưới tên và loại; mỗi tag một chip có nút bỏ, tên nút «Bỏ tag …». Chưa có tag thì chỉ hiện «Thêm tag…». Bấm chữ trên chip thì về danh sách đã lọc theo tag đó.
- Màn ghi chữ **«Tag»** như ở Ý tưởng. Chép cách làm và chữ của Ý tưởng, không import chéo thư mục (`RG-06`), không dùng chung tag với Ý tưởng.
- Tag không còn ai dùng thì để yên trong kho, chỉ không hiện.
- **Tương tác** như Ý tưởng: menu các tag đang có, cuối menu là «Tạo tag mới…» mở hộp gõ tên (TL chọn, chủ dự án đổi được).
- Giao diện gộp và lọc tag theo khóa **giữ dấu** (gộp khoảng trắng, chữ thường, NFC, như `normalized_name`); không dùng `foldVi`, vì «Bến Gió» và «Bến Giò» là hai tag.
- Gỡ một tag chưa từng có: thành công, không tạo tag, không sự kiện. Cùng `op_id` mà khác tên: `conflict.state`, chỉ xét khi `linked` là đúng. Chặn mọi ký tự điều khiển, kể cả tab.
- `wiki_tag_list` gồm cả tag chỉ có ở hồ sơ đã gộp vào một hồ sơ đang dùng.
- #1398 sửa `wiki-browse/`, #1415 sửa `main.rs`: bên gộp sau lấy `main`.
- Khóa so tag chép công thức `tagKey` ở `ideas/sample.ts` dòng 187, **không** chép `ideas.ts` dòng 141, 157 (hai chỗ đó dùng `foldVi`).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 5.000 hồ sơ, 100 tag, 20 tag một hồ sơ.
- **Ngoài miền:** màu tag; đổi tên hay bỏ tag một lượt cho mọi hồ sơ; gắn cho nhiều hồ sơ cùng lúc; lọc nhiều tag; tìm theo tag ở màn Tìm kiếm; bộ tag mặc định của Thư viện.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Lõi và lệnh
- [x] Trang hồ sơ và bộ lọc
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 7, 11 qua lệnh thật.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1569 đã duyệt Đạt).
- [ ] Sao lưu, phục hồi và Sao chép Truyện giữ đủ tag vừa gắn (một ca, dùng codec sẵn có).
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1569 đã duyệt Đạt).
- [ ] **Người kiểm:** gắn, bỏ, lọc tag trên Windows bằng Unikey.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1569 đã duyệt Đạt.

## Không làm

Trang quản lý tag; đổi nhãn Loại của hồ sơ ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md)).

## Bàn giao

**Đã sửa theo góp ý vòng 1, chờ duyệt vòng 2.** Gắn, bỏ, lọc tag chạy qua hai lệnh mới. Đã đọc 19/19 và mô phỏng vòng 2.

**Mã ở đâu**

- Lõi `m02_wiki/tags.rs`: `set_profile_tag`, `list_tags`, `read_tags` (một câu SQL cho cả lô).
- Màn `wiki-browse/`: `ProfileTags.svelte`, `TagDialog.svelte`; bộ lọc ở `browse.ts`, `WikiBrowse.svelte`; ghi và Hoàn tác ở `profile-writer.ts`. Khóa so tên: `bridge/tag-key.ts`, dùng chung với cầu mẫu.

**Kiểm:** ca lõi ở `tests/tags.rs`, sao lưu và sao chép Truyện ở `package_tests/copies.rs`, ca 1, 7, 11 qua IPC ở `src-tauri/src/tests/wiki/tags.rs`, màn ở `wiki-tags.spec.js`. Bảng ca → bộ thử và kết quả ở thân PR.

**Sửa vòng 1**

- Chặn: dữ liệu ca «the 600th profile…» thiếu `tags`, đã thêm; `wiki-sharing.spec.js` từ `main` thiếu cùng trường, cũng đã thêm.
- Đã lấy `main` có P-F16 (#1581).
- Ca so cầu mẫu với lõi: 10 ca ở `docs/phat-trien/hop-dong/mau-tag-wiki/`, IPC trên kho thật và `sample-wiki.test.js` cùng đọc. Cầu mẫu lệch lõi bốn chỗ, đã sửa theo lõi (kể ở PR).
- Danh sách đọc dở vì lỗi thì giữ tag đang lọc, không về «Mọi tag».
- Cầu mẫu còn khác một chỗ: gỡ tag có ở cả hồ sơ đã gộp thì mất hẳn.

**Đã chọn khi phiếu chưa nói**

- `wiki_tag_list` trả tên, không trả ID, vì gắn theo tên.
- Gói cũ có thể để hai tag cùng khóa trong một phạm vi: hiện một viên, bỏ thì gỡ cả hai.
- Trùng `op_id` khác tên chỉ nhận ra khi lượt đầu đã tạo tag (ID tag là `op_id`); lượt đầu chỉ gắn tag có sẵn thì không có dấu để so.
- Tag của hồ sơ đã gộp vẫn có trong menu «Thêm tag…», để gắn thẳng cho hồ sơ giữ lại.
- Hồ sơ Lưu trữ và khung bên của Soạn thảo: tag chỉ là chữ, không có nút.
- Bấm tag thì các bộ lọc khác về mặc định, để hồ sơ vừa xem luôn có trong danh sách.

**Chạm ngoài Phạm vi sửa:** `features/command-palette/sample.ts` thêm `tags: []`, vì kiểu dòng danh sách có trường mới; `docs/phat-trien/hop-dong/mau-tag-wiki/` và một mục ở `hop-dong/README.md` cho ca so cầu mẫu với lõi.

**Nợ hình:** `docs/phat-trien/no-hinh/P-F17.md`.

**Chưa kiểm:** Unikey thật trên Windows (ô Người kiểm).

**Tiêu hao:** 2 phiên; phần trăm hạn mức không đọc được từ phiên tự động.

**Câu hỏi cho TL:** không có câu nào chặn.

**Đóng phiếu (TL, 1/1):** PR #1569 đã gộp vào `main` qua PR ghép #1680. Hồ sơ Wiki gắn được tag. Bộ dữ liệu mẫu của lượt gộp hồ sơ chưa mang tag: hàng 3 của P-F94.
