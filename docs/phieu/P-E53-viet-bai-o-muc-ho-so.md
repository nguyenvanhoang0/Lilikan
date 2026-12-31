# P-E53 · Viết bài ở từng mục của hồ sơ Wiki trên kho thật

- **Tạo lúc** 2026-12-29 07:00 (UTC+07:00)
- **Ảnh hưởng đến** trang soạn hồ sơ, đường rời trang của cả app.
- **Bản sửa của** Không có. Tách 29/12 (TL) từ [P-E31](P-E31-noi-trang-soan-ho-so.md) theo mô phỏng [#1079](https://github.com/nguyenvanhoang0/Lilikan/pull/1079). Nhận ca đóng cửa sổ theo mô phỏng [#1089](https://github.com/nguyenvanhoang0/Lilikan/pull/1089). [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1330.md), mục 8; [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1430.md), mục 2, 3 (TL 29/12). TL sửa 30/12 theo [đối chiếu 9:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0910-wiki-soan.md), HD-157, HD-158, HD-163. TL sửa 31/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0430.md). TL sửa 31/12 theo [đối chiếu giao diện 31/12 19:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1911-wiki-soan.md), HD-387. TL sửa 31/12 theo mô phỏng [#1705](https://github.com/nguyenvanhoang0/Lilikan/pull/1705). TL sửa 1/1 theo mô phỏng [#1705](https://github.com/nguyenvanhoang0/Lilikan/pull/1705).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX · **Mô phỏng** #1705 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-E60](P-E60-cong-dong-chung-cho-moi-man.md) đã gộp #1235) ([P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) đã gộp #1314) ([P-E31](P-E31-noi-trang-soan-ho-so.md) đã gộp #1398); **Mở khóa** [P-E49](P-E49-cong-cu-o-khung-phu.md)

## Mục lục đọc

**10 mục · khoảng 5.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E53`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/workspace/writing-session.ts` | dòng 63–277 | 63–277 | 1.334 |
| 2 | `app/src/lib/features/wiki-edit/BodyEditor.svelte` | dòng 1–57 | 1–57 | 202 |
| 3 | `docs/phieu/P-K07-bai-viet-cua-muc-wiki.md` | dòng 36–89 | 36–89 | 1.183 |
| 4 | `app/src/lib/workspace/edit-handover.ts` | dòng 1–185 | 1–185 | 901 |
| 5 | `app/src/lib/features/wiki-browse/live.ts` | dòng 1–212 | 1–212 | 939 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/body.rs` | dòng 1–50 | 1–50 | 244 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/section/body.rs` | dòng 20–58 | 20–58 | 194 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/section/body.rs` | dòng 118–150 | 118–150 | 129 |
| 9 | `src-tauri/src/wiki.rs` | dòng 171–205 | 171–205 | 76 |
| 10 | `app/src/lib/features/wiki-edit/LiveEditor.svelte` | dòng 60–95 | 60–95 | 90 |

## Mục tiêu

Ở trang soạn hồ sơ Ông Sáu, tác giả viết hai đoạn ở «Tổng quan», bấm sang mục «Bí mật» còn trống, gõ Telex ngay, rồi bấm Lùi về trang hồ sơ. Đóng app mở lại: đủ chữ ở cả hai mục.

## Bất biến

1. **Không đường rời trang nào làm mất chữ.** Dùng cổng chung của [P-E60](P-E60-cong-dong-chung-cho-moi-man.md): trang hồ sơ đăng ký hàm chờ cho phiên viết và cho ô trường, không dựng cổng riêng.
2. **Cả cửa sổ một quyền sửa.** Chỉ mục đang có con trỏ sửa được, mục khác chỉ đọc. Sang mục khác thì lưu xong mới chuyển quyền, theo thứ tự ở Bất biến 2 của [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md), kể cả khi Chương đang mở ở Soạn thảo.
3. **Mục trống gõ được ngay.** Tạo Doc khi con trỏ vào ô, giữ chữ trong ô tới khi Doc mở xong; không dựng lại trình soạn khi đang ghép từ. Rời đi mà chưa gõ thì để Doc rỗng, lần sau dùng lại.
4. **Mỗi mục một Doc,** kể cả khi lệnh tạo hết hạn chờ rồi gửi lại.
5. **Lưu lỗi thì ở lại** đúng mục, giữ chữ, nêu lý do; địa chỉ trả về trang đang đứng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Giữ `ed_doc_save` chờ, rồi đổi địa chỉ, bấm Lùi, bấm menu | màn chỉ đổi sau khi lưu xong; đúng một lượt lưu |
| 3 | Như ca 2 nhưng lưu lỗi | ở lại mục, đủ chữ, báo lỗi |
| 4 | Gõ «đường» bằng Telex ở mục trống khi lệnh tạo chậm 2 giây | đủ chữ, đúng dấu |
| 5 | Lệnh tạo hết hạn chờ rồi gửi lại; lệnh tạo lỗi | một Doc; chữ còn trong ô, có Thử lại |
| 6 | Bấm mục B rồi về A khi A đang lưu | chỉ một mục sửa được, hai bài đủ chữ |
| 7 | Chương 12 đang mở ở Soạn thảo, sang trang hồ sơ gõ, quay lại | cả hai đủ chữ, quyền về Chương |
| 8 | Đóng cửa sổ khi mục còn chữ chưa lưu; khi một ô trường còn chữ chưa lưu | cả hai: lưu xong là đóng, **ngay lần đầu** |
| 8b | Bấm Lùi khi một ô trường lưu lỗi, bài của mục đang mở | ở lại trang, bài vẫn gõ tiếp được |
| 9 | Mở hồ sơ 18 mục có bài | mở trang không chờ cả 18 bài; ghi số đo |
| 10 | Kho chỉ đọc; hồ sơ ở Lưu trữ | đọc được, không sửa |
| 11 | Trang đọc có mục chỉ có bài, chỉ có trường, có cả hai, mục đang ẩn; một bài đọc lỗi | ba mục đầu hiện đúng, mục ẩn không hiện; lỗi báo tại mục |
| 11b | Bấm vào mục trống rồi rời, chưa gõ | bài không có chữ coi như chưa có: trang đọc không hiện mục, dòng ở ca 12 không hiện |
| 12 | Đang ở Điền trường, mục có bài | dòng «Bài của mục · 6 chữ, vẫn giữ nguyên» kèm nút «Mở ở Bản thảo»; nay bài biến mất, trông như mất chữ (HD-157) |
| 13 | Đang ở Bản thảo, mục chưa có bài | chữ gợi ý mờ «Gõ để viết về tình trạng»; còn trường trống thì một dòng «Còn 3 trường trống» kèm nút sang Điền trường; kho chỉ đọc thì không chừa ô trống (HD-158) |
| 14 | Đang ở Điền trường, «+ thêm» ở mục trống, hay mở bằng địa chỉ có `section=` (HD-387) | con trỏ vào «+ Trường» khi mục chưa có ô nào; nay dừng ở tiêu đề |

## Phạm vi sửa

`app/src/lib/features/wiki-edit/`, `app/src/lib/features/wiki-browse/` (trang đọc hiện bài), `app/src/lib/workspace/`, `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `crates/lilikan-core/src/modules/m02_wiki/` (đúng một lệnh đọc và bộ thử), `src-tauri/src/` và `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (lệnh đó, phiếu cho phép), tệp sinh. Không đổi luật ở lõi.

## Hợp đồng

- **Hàm chờ của trang nhận `closing`:** đang đóng cửa sổ thì chỉ lo ô trường, để `closeWindow` khép phiên viết (`endActiveSession()` lúc đó luôn trả `false`); đổi màn thì lưu ô trường **trước**, xong mới khép phiên.
- **Lệnh mới `wiki_profile_bodies_get`** (chỉ đọc): nhận hồ sơ, trả bài của mọi mục trong một lượt, lỗi báo theo từng mục. Hàm nằm ở `m02_wiki/commands/`, cạnh các lệnh đọc hồ sơ, vì `body::read` cần kết nối SQLite. Đọc được cả hồ sơ ở Lưu trữ và khi `wiki.prof` tắt, như `wiki_profile_list`. Mỗi mục kèm «có chữ hay không» do lõi tính: ca 11b và 12 dùng chung một câu trả lời. `ed_doc_open` từ chối Doc ở Lưu trữ nên không dùng cho ca 10; chỉ dùng khi mở để sửa.
- Bài của các mục đọc bằng lệnh trên, theo đích `body { context_id, doc_id }` của [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md); chỉ dựng trình soạn cho mục có con trỏ, mục khác vẽ chữ tĩnh.
- Mở để sửa bằng `DocEditor` và phiên viết sẵn có (`startWriting`, `endActiveSession`), không có đường lưu riêng. `leave-guard.ts` không dùng cho bài viết: trình duyệt không cho chặn lần Lùi thứ hai liền nhau.
- Ca rời trang viết **trước** phần chính và phải đỏ trên mã cũ.
- «Cách soạn» của trang hồ sơ mặc định về Bản thảo (P-E31 để tạm Điền trường).
- **Trang đọc hồ sơ** hiện bài ở từng mục dưới dạng chữ tĩnh, theo đích `body` của P-K08, kể cả mục không có trường nào: nay `pageOf` ở `wiki-browse/live.ts` bỏ mục không có trường, còn `WikiProfile.svelte` chỉ vẽ tóm tắt và trường. Đọc bài lỗi thì báo tại mục đó, không che mục khác.
- P-K20 (#1584), P-F17 (#1569) sửa cùng `WikiProfile.svelte` và cầu mẫu, đang vào `main` ở #1680: bắt đầu sau đó.
- Bài của mục 17 px, **không** thụt đầu dòng, thẳng mép trái với trường ngay dưới (HD-163).
- Cổng đóng cửa sổ chờ cả ô trường đang gõ của trang hồ sơ, không chỉ phiên viết bài.
- Thanh trạng thái không cộng tiếng của hồ sơ vào Truyện; nhật ký ghi riêng theo [P-C32](P-C32-nhat-ky-viet-o-ho-so-wiki.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; hồ sơ 18 mục, bài 20.000 tiếng.
- **Ngoài miền:** hai khung cùng một hồ sơ ([P-E49](P-E49-cong-cu-o-khung-phu.md)); gán chữ vào trường; trích dẫn; ảnh trong bài.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 2, 3 đỏ trước khi sửa.
- [ ] Bộ thử Soạn thảo, đóng cửa sổ sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** gõ Telex ở mục trống trên Windows với kho thật.

## Không làm

Mục, trường ([P-E31](P-E31-noi-trang-soan-ho-so.md)).

## Bàn giao

Điền trước khi mở PR.
