# P-F16 · Hồ sơ Dùng chung đưa được vào Truyện, và hồ sơ đặt nhầm Truyện sửa được

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2212-ho-so-wiki.md), MD-33. Lõi đã có `reference_profile`, `unreference_profile`, `copy_profile`, chưa có lệnh. TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 3. TL sửa 30/12 theo mô phỏng [#1518](https://github.com/nguyenvanhoang0/Lilikan/pull/1518). TL chốt 31/12 theo mô phỏng vòng 2 [#1527](https://github.com/nguyenvanhoang0/Lilikan/pull/1527). TL sửa 31/12 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2330.md). TL sửa 31/12 theo [đối chiếu mục đích 23:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/2312-ho-so-wiki.md). TL sửa 31/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0130.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Mô phỏng** #1527 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã gộp #1249) ([P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) đã gộp #1314); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F16`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/scope.rs` | dòng 1–119 | 1–119 | 509 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/copy.rs` | dòng 1–219 | 1–219 | 851 |
| 3 | `docs/phieu/P-F12-dung-y-cua-thu-vien-trong-truyen.md` | dòng 24–50 | 24–50 | 466 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 735–739 | 735–739 | 385 |
| 5 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 64–74 | 64–74 | 95 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/copy/fields.rs` | dòng 1–160 | 1–160 | 652 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 160–237 | 160–237 | 362 |
| 8 | `crates/lilikan-core/src/modules/m01_idea/commands/sharing.rs` | dòng 35–157 | 35–157 | 497 |
| 9 | `app/src/lib/ui/overlay/StoryDialog.svelte` | dòng 1–170 | 1–170 | 577 |

## Mục tiêu

Ông Sáu ở Dùng chung. Trong ⋯ của hồ sơ chọn «Dùng trong Truyện…», chọn «Bến cũ»: tab Wiki của Bến cũ có Ông Sáu, vẫn một hồ sơ. Lập nhầm mười hồ sơ vào Truyện A thì chọn «Sao chép sang Truyện…» từng cái, app mời Lưu trữ bản cũ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Dùng trong Truyện, kể cả Truyện chưa có Chương | hiện ở danh sách, tìm được ở tab Wiki của Truyện đó, có nhãn «Dùng chung» |
| 2 | Thôi dùng trong Truyện khi còn nơi trỏ tới | hộp nêu còn bao nhiêu chỗ **trước khi** bấm; lõi từ chối thì nói vì sao |
| 3 | Sao chép sang Truyện khác | hồ sơ mới có tên, tên khác, nhãn, trường, bài viết, «Sao chép từ…»; phần lõi phải bỏ (tham chiếu tới hồ sơ của Truyện cũ, trường khác kiểu) nêu tên từng cái **trước** câu hỏi Lưu trữ bản cũ, nút chọn sẵn là «Giữ bản cũ» |
| 3b | Hộp Sao chép, kể cả khi lõi không bỏ phần nào | luôn có câu «Quan hệ, dữ kiện, mệnh đề, cấp bậc và liên kết trong bài vẫn ở bản cũ.» |
| 4 | Đầu hồ sơ Dùng chung | «Đang dùng ở 3 Truyện», bấm thì ra danh sách |
| 5 | Truyện đích tắt Wiki; hồ sơ ở Lưu trữ; đã dùng ở Truyện đó | mờ kèm lý do |
| 6 | Mất phản hồi, gửi lại cùng `op_id` | một quan hệ, một bản sao; không còn danh sách phần đã bỏ thì nói «chưa rõ có phần nào không chép được», chọn sẵn giữ |
| 7 | Kho chỉ đọc | mờ kèm lý do |
| 8 | Tạo «Ông Sáu» trong Truyện khi Dùng chung đã có Ông Sáu mà Truyện chưa dùng | dải báo «Dùng chung đã có «Ông Sáu».», nút «Dùng hồ sơ đó trong Truyện này» và «Vẫn tạo hồ sơ mới»; cầu mẫu báo trùng đúng như lõi (MD-201) |
| 9 | Danh sách đang lọc «Dùng chung», bấm «+ Tạo hồ sơ» | ô «Thuộc về» chọn sẵn «Dùng chung»; tạo xong mà hồ sơ không khớp bộ lọc thì thông báo ghi nơi chứa (MD-203) |

## Phạm vi sửa

`src-tauri/src/wiki.rs`, `main.rs` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh, phiếu cho phép); `crates/lilikan-core/src/modules/m02_wiki/` (lệnh, dữ liệu trả ở Hợp đồng) và bộ thử; `app/src/lib/bridge/`, `app/src/lib/features/wiki-browse/` (cả `vi.json` của nó), `app/src/lib/features/ideas/` và `app/src/lib/ui/overlay/` (chỉ để dời hộp chọn Truyện thành thành phần chung), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- Bài viết của mục được chép theo (P-K08 đã làm).
- Ba lệnh `wiki_profile_share`, `wiki_profile_unshare`, `wiki_profile_copy`, theo khuôn [P-F12](P-F12-dung-y-cua-thu-vien-trong-truyen.md), dùng chung hộp chọn Truyện: dời `StoryDialog` ra khỏi `ideas/`, gỡ kiểu riêng của ý. Chữ và hàm đọc lỗi **truyền qua props** từ nơi gọi: `ui/overlay/` không gọi khóa `ideas.*`, không chạm `app/src/lib/i18n/vi.json`.
- **Dữ liệu trả,** như `idea_get` của P-F12: `wiki_profile_get` thêm `used_in` (các Truyện đang dùng, ca 4, 5; mỗi Truyện kèm **số chỗ đang trỏ**, cho ca 2) và `copied_from` (ca 3). `wiki_profile_copy` trả phần bị bỏ kèm **tên hiển thị** (tham chiếu: ID và tên hồ sơ; trường: mã và tên), và `replayed` cho ca 6. Không đọc số từ chuỗi `detail` của lỗi. `used_in` tính cả hồ sơ đã gộp (`TARGETS`, `USAGE` ở `scope.rs`), không chỉ `scope_shared_refs`. Trường bị bỏ lấy tên ở **nguồn**; đích đã xóa vĩnh viễn thì tên trống, màn ghi «Hồ sơ đã xóa».
- Hồ sơ đang ở Lưu trữ: `copy_profile` cũng từ chối ở lõi (`conflict.state`), không chỉ mờ nút.
- Màn Tìm kiếm toàn kho với phạm vi một Truyện chưa ra hồ sơ Dùng chung: để ngoài, ngang mức P-F12 làm cho ý tưởng.
- #1398, #1473, #1475 cũng sửa `wiki.rs`, `commands.rs` hay `wiki-browse/`: bên gộp sau lấy `main`.
- Nơi chứa mặc định khi tạo từ Thư viện nêu rõ ngay ở hộp tạo và đổi được trước khi lưu ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã có ô này).
- Ca 8: tra thêm một lượt `wiki_profile_find` ở Thư viện, không đổi lõi.
- **Hồ sơ Dùng chung chưa nhận quan hệ, cấp bậc, mệnh đề** (lõi đang từ chối; đang chờ chủ dự án chốt cách làm lâu dài): hộp «Dùng trong Truyện…» nói trước một câu.
- Ca 8 tra trùng tên ở Dùng chung chỉ tính khi kết quả tìm có `exact`; [P-G47](P-G47-ten-khac-chi-khac-dau-va-ten-song-qua-tach-doan.md) đổi luật dấu ở lõi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** dời hồ sơ mà giữ ID; chép nhiều hồ sơ một lượt; quan hệ và dữ kiện của hồ sơ đi theo bản sao.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1581 đã duyệt Đạt.

## Không làm

Gộp hồ sơ ([P-E30](P-E30-noi-gop-ho-so-wiki.md)).

## Bàn giao

- **Đã đọc** 12/12 mục bước, 9/9 mục phiếu, 1/1 Rust, 1/1 TypeScript, hai báo cáo mô phỏng. Ngoài mục lục: `shared_refs.rs`, `profile.rs` (`read_head`), màn `wiki-browse/`, `VaultSharing.svelte`, `sample-wiki.ts` (chỗ phải sửa hoặc gọi).
- **Đã xong** Ba lệnh `wiki_profile_share`, `wiki_profile_unshare`, `wiki_profile_copy`. `wiki_profile_get` trả `used_in` kèm số chỗ trỏ tới (tính cả hồ sơ đã gộp) và `copied_from`. Lõi từ chối sao chép hồ sơ ở Lưu trữ; dùng lại qua ID cũ của hồ sơ đã gộp không thêm quan hệ thứ hai. Phần bị bỏ có tên, mỗi hồ sơ hay trường một dòng. Trang hồ sơ có hai mục mới trong ⋯, danh sách Truyện đang dùng, hộp thôi dùng, hộp sau sao chép. Trang tạo báo tên trùng ở Dùng chung và theo bộ lọc nguồn. Cầu mẫu chỉ cho Truyện thấy hồ sơ Dùng chung nó đang dùng, như lõi.
- **Kiểm** Lõi `scope/sharing.rs` 5 ca: hai ca (Lưu trữ, ID đã gộp) đỏ khi trả lại đúng dòng cũ; ba ca còn lại đọc trường mới nên mã cũ không biên dịch được. IPC `tests/wiki/sharing.rs` 4 ca. Giao diện `wiki-sharing.spec.js` 16 ca, có ca đo ở 1.100 và 1.440 px. Bộ kiểm đầy đủ đạt; ba ca `p_c13_…` của N5 đỏ khi chạy bằng root (root bỏ qua quyền chỉ đọc), xanh bằng người dùng thường.
- **Sửa bộ thử cũ** `scope.rs`, `review.rs` (phần bị bỏ có tên, gộp dòng trùng); `wiki-write.spec.js` (lượt tra thứ hai, mục mới trong ⋯); `studio-profiles.spec.js` (hồ sơ Dùng chung phải được Truyện dùng mới hiện).
- **Điểm nối** `ui/overlay/StoryDialog.svelte` nhận chữ và hàm đọc lỗi qua props. `readShelf` ở `new-profile.ts` đọc mọi Truyện.
- **Còn mở** Ô Người kiểm; [nợ hình](../phat-trien/no-hinh/P-F16.md). Tab Wiki của trang Truyện do [P-F41](P-F41-tab-wiki-y-tuong-o-trang-truyen.md) dựng; ca 1 kiểm bằng `wiki_profile_list`, `wiki_profile_find` theo Truyện.
- **Tiêu hao** Một phiên; không có số đo hạn mức.
- **Câu hỏi cho TL** 1) Sao chép từ hồ sơ Dùng chung: không hỏi Lưu trữ bản cũ, vì Truyện khác còn dùng. Đúng ý không? 2) Còn chỗ trỏ tới thì nút «Thôi dùng» mờ kèm số chỗ, thay vì cho bấm rồi báo lỗi. Đủ chưa?

### Chỗ lệch bản sao

- A15 có dải «Hồ sơ Dùng chung · dùng ở 2 Truyện» ở trang soạn; phiếu chỉ sửa trang đọc nên dựng thành dòng mở ra được dưới đầu hồ sơ. Nút «Sao chép để chỉnh riêng» là «Sao chép sang Truyện…» trong ⋯.
- Các hộp mới không có trong bản sao, dựng theo hộp có sẵn.

**Đóng phiếu (TL, 30/12):** PR #1581 đã gộp vào `main` qua PR ghép #1601. Sao chép từ Dùng chung không hỏi Lưu trữ: giữ. Hai ca thử còn thiếu sang phiếu dọn sau đợt.
