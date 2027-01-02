# P-F29 · Hồ sơ cho biết được nhắc tới ở Chương nào, bấm thì tới đúng chỗ

- **Tạo lúc** 2026-12-30 02:50 (UTC+07:00)
- **Ảnh hưởng đến** hồ sơ Wiki.
- **Bản sửa của** Không có. Tách 30/12 từ [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) theo mô phỏng [#1303](https://github.com/nguyenvanhoang0/Lilikan/pull/1303). Nguồn: đối chiếu mục đích 29/12 23:15. TL sửa 30/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0330.md), mục 11. TL sửa 31/12 theo [đối chiếu mục đích 0:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0011-ten-trong-ban-van.md). TL sửa 31/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0030.md). TL sửa 31/12 theo mô phỏng [#1673](https://github.com/nguyenvanhoang0/Lilikan/pull/1673). TL sửa 31/12 theo mô phỏng [#1683](https://github.com/nguyenvanhoang0/Lilikan/pull/1683). TL sửa 1/1 theo [đối chiếu mục đích 1:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0117-ten-trong-ban-van.md). TL sửa 1/1 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0230.md). TL sửa 1/1 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0430.md).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Mô phỏng** #1683 đã duyệt 31/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-F26](P-F26-timeline-canh-nam-dung-chuong.md) đã gộp #1424) ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đã gộp #1475); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F29`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/text_links/reader.rs` | dòng 92–212 | 92–212 | 434 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 190–225 | 190–225 | 136 |
| 3 | `app/src/lib/features/wiki-browse/PlaceGroups.svelte` | dòng 1–149 | 1–149 | 387 |
| 4 | `app/src/lib/shell/registry.ts` | dòng 10–35 | 10–35 | 124 |
| 5 | `app/src/app/StudioPage.svelte` | dòng 1060–1100 | 1060–1100 | 185 |
| 6 | `app/src/app/StudioPage.svelte` | dòng 2205–2240 | 2205–2240 | 104 |
| 7 | `app/src/app/DocPane.svelte` | dòng 560–615 | 560–615 | 238 |
| 8 | `app/src/lib/features/wiki-browse/WikiProfile.svelte` | dòng 40–275 | 40–275 | 706 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/candidates.rs` | dòng 150–278 | 150–278 | 432 |
| 10 | `app/src/lib/features/wiki-browse/WikiProfileView.svelte` | dòng 25–60 | 25–60 | 163 |
| 11 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 735–745 | 735–745 | 30 |

## Mục tiêu

Mở hồ sơ Ông Sáu thấy «Nhắc tới ở 8 Chương · gần nhất Chương 15» (Chương cuối theo thứ tự kể); bấm ra danh sách, bấm một Chương thì tới đúng chỗ đầu tiên. Nay phải tìm chữ rồi tự lọc người trùng tên.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hồ sơ có ở 40 Chương, một Chương ở Lưu trữ, một bản thảo | theo thứ tự kể; Lưu trữ không tính; bản thảo ở danh sách riêng |
| 2 | Hồ sơ đã gộp; hồ sơ Dùng chung có ở hai Truyện | gồm liên kết của hồ sơ đã gộp; nhóm theo Truyện; Truyện tắt Wiki thì bỏ khỏi danh sách, Truyện kia vẫn hiện |
| 2b | Viết tới Chương 40, mới duyệt tới Chương 15 | «Nhắc tới ở 8 Chương · gần nhất Chương 15 · 25 Chương chưa duyệt tên»: không để tác giả tưởng 25 Chương không nhắc. Bấm vế cuối thì mở Duyệt Wiki ở Chương chưa duyệt kế tiếp (MD-209) |
| 2c | Lập dàn 40 Chương, mới viết 15, đã duyệt cả 15 | không có vế cuối: 25 Chương chưa có chữ không tính |
| 2d | Nhập 40 Chương từ Word ([P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md)), chưa mở Chương nào | «40 Chương chưa duyệt tên» |
| 3 | Chưa có liên kết nào; Wiki tắt | không hiện dòng |
| 4 | Bấm một Chương | gọi lại lệnh kèm Doc đó, chỉ đọc một bản văn, mở tới chỗ đầu tiên |
| 4b | Hồ sơ mở cạnh Chương 15, bấm Chương 3 | Chương 3 mở ở tab của nó, tới đúng chỗ; tab Chương 15 còn nguyên |
| 5 | Ngoại truyện 1 | ghi «Ngoại truyện 1», không phải «Chương 1»; [P-F13](P-F13-ngoai-truyen-so-rieng.md) chưa gộp thì để ca này cho bên gộp sau |
| 6 | Chương có bản dịch | chỉ đếm Doc chính và phần của Chương |
| 7 | 3.000 Chương, 5.000 liên kết của một hồ sơ | danh sách không đọc bản văn nào; số câu SQL cố định |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (một đường đọc) và bộ thử; `src-tauri/src/wiki.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh đọc, phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/features/wiki-browse/`, `app/src/lib/shell/`, `app/src/app/` (mở tới vùng chữ), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- Lệnh `wiki_profile_mentions`, `doc_id` tùy chọn. Không có `doc_id`: theo Truyện, mỗi Chương có `chapter_id`, `kind_id`, số, tên, số chỗ; bản thảo riêng. Có `doc_id`: thêm vùng của chỗ đầu tiên.
- Ca 2b: chỉ đếm Chương **chưa duyệt lần nào** (không có dòng ở `wiki_chapter_reviews`), không đọc bản văn nào, chỉ xét Doc chính. Chương chưa có chữ thì bỏ qua: nhận ra bằng việc mọi bản lưu của nó đều có `is_content_write` bằng 0 (cột đang đánh dấu bản trắng mới tạo). Chương đã duyệt rồi sửa chính tả không tính, nếu không thì sửa 30 Chương sẽ thành «30 Chương chưa duyệt tên» (MD-315). Không gọi `wiki_review_next`, vì hàm đó đọc bản văn. Nguồn là phần đã làm ở `wiki_review_next` của [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md) (đã gộp). Lệnh trả số này ngay. [P-E48](P-E48-man-duyet-wiki-sau-chuong.md) chưa gộp thì màn chưa hiện vế cuối, vì bấm vào chưa có nơi tới; E48 gộp thì nối.
- «8 Chương» không gồm bản thảo; Chương có nhiều phần tính là một, số chỗ cộng dồn.
- Chỉ đếm liên kết **đã xác nhận** và còn chỗ (17 §6.9); đọc từ neo, không lưu bảng thứ hai. Chữ trên màn là «Nhắc tới ở … Chương», không gọi là «có mặt».
- **Mở tới đúng chỗ:** lối của P-F26 (`OpenedScene`) chỉ nhận mã cảnh và chỉ chạy khi màn ở trang riêng. Mở rộng đúng lối đó để nhận thêm một vùng chữ (đoạn đầu, đoạn cuối, độ lệch), dùng được cả khi hồ sơ mở cạnh bài; không viết lối thứ hai. [P-K20](P-K20-nguon-cua-ho-so.md) dùng lại. Tô và cuộn tới vùng chữ làm ở `DocPane.svelte` (đã nhận độ lệch khi mở từ Tìm kiếm); không sửa `scene-forms/`, nơi chỉ tô cả đoạn. Ca 4b: thêm một lối mở tài liệu vào `beside` của `WikiProfileView`, `StudioPage` tới tab đang mở Chương đó, chưa có thì `openFrameInNewTab`; không dùng `placeDoc`, vốn đè khung Chính. Độ lệch của neo đếm theo ký tự Unicode, đổi sang UTF-16 trước khi tô: có ca emoji đứng trước tên. Danh sách dùng `wiki-browse/PlaceGroups.svelte` sẵn có, thêm kiểu bấm được.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** Có mặt, Được nhắc, Góc nhìn theo cảnh (chờ chủ dự án).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đỏ trước khi sửa.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Gắn lại liên kết ([P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md)).

## Bàn giao

Điền trước khi mở PR.
