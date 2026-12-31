# P-F29 · Hồ sơ cho biết được nhắc tới ở Chương nào, bấm thì tới đúng chỗ

- **Tạo lúc** 2026-12-30 02:50 (UTC+07:00)
- **Ảnh hưởng đến** hồ sơ Wiki.
- **Bản sửa của** Không có. Tách 30/12 từ [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) theo mô phỏng [#1303](https://github.com/nguyenvanhoang0/Lilikan/pull/1303). Nguồn: đối chiếu mục đích 29/12 23:15. TL sửa 30/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0330.md), mục 11. TL sửa 31/12 theo [đối chiếu mục đích 0:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0011-ten-trong-ban-van.md). TL sửa 31/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0030.md).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-F26](P-F26-timeline-canh-nam-dung-chuong.md) đã gộp #1424) ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đã gộp #1475); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F29`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/text_links/reader.rs` | dòng 92–212 | 92–212 | 433 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 223–280 | 223–280 | 204 |
| 3 | `app/src/lib/features/wiki-browse/WikiProfile.svelte` | dòng 103–172 | 103–172 | 224 |
| 4 | `app/src/lib/features/wiki-usage/PlaceGroups.svelte` | dòng 1–60 | 1–60 | 254 |

## Mục tiêu

Mở hồ sơ Ông Sáu thấy «Nhắc tới ở 8 Chương · gần nhất Chương 15» (Chương cuối theo thứ tự kể); bấm ra danh sách, bấm một Chương thì tới đúng chỗ đầu tiên. Nay phải tìm chữ rồi tự lọc người trùng tên.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Hồ sơ có ở 40 Chương, một Chương ở Lưu trữ, một bản thảo | theo thứ tự kể; Lưu trữ không tính; bản thảo ở danh sách riêng |
| 2 | Hồ sơ đã gộp; hồ sơ Dùng chung có ở hai Truyện | gồm liên kết của hồ sơ đã gộp; nhóm theo Truyện; Truyện tắt Wiki thì bỏ khỏi danh sách, Truyện kia vẫn hiện |
| 2b | Viết tới Chương 40, mới duyệt tới Chương 15 | «Nhắc tới ở 8 Chương · gần nhất Chương 15 · 25 Chương chưa duyệt tên»: không để tác giả tưởng 25 Chương không nhắc. Bấm vế cuối thì mở Duyệt Wiki ở Chương chưa duyệt kế tiếp (MD-209) |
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
- Ca 2b: số Chương chưa duyệt đếm từ `wiki_chapter_reviews`, không đọc bản văn nào. [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md) chưa gộp thì chưa có Chương nào được duyệt qua app: lệnh trả trường này trống, màn bỏ vế cuối; [P-E48](P-E48-man-duyet-wiki-sau-chuong.md) gộp sau thì nối.
- Chỉ đếm liên kết **đã xác nhận** và còn chỗ (17 §6.9); đọc từ neo, không lưu bảng thứ hai. Chữ trên màn là «Nhắc tới ở … Chương», không gọi là «có mặt».
- **Mở tới đúng chỗ:** lối của P-F26 (`OpenedScene`) chỉ nhận mã cảnh và chỉ chạy khi màn ở trang riêng. Mở rộng đúng lối đó để nhận thêm một vùng chữ (đoạn đầu, đoạn cuối, độ lệch), dùng được cả khi hồ sơ mở cạnh bài; không viết lối thứ hai. [P-K20](P-K20-nguon-cua-ho-so.md) dùng lại. Màn chép khuôn `PlaceGroups.svelte`, không import chéo thư mục.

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
