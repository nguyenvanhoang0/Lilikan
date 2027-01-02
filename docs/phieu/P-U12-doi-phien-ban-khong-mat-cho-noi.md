# P-U12 · Đổi qua lại giữa các phiên bản: tên, cảnh đã nối về đủ, và trở lại là đúng bản đang viết

- **Tạo lúc** 2027-01-02 10:34 (UTC+07:00)
- **Ảnh hưởng đến** Phiên bản, tên Wiki trong bài, cảnh, Soạn thảo.
- **Bản sửa của** Không có. [đối chiếu mục đích 2/1 10:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1021-phien-ban.md), MD-420, MD-421, MD-423. TL sửa 2/1 theo mô phỏng [#1985](https://github.com/nguyenvanhoang0/Lilikan/pull/1985). TL sửa 2/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1130.md). TL chốt nốt 2/1 theo mô phỏng vòng 2 [#1995](https://github.com/nguyenvanhoang0/Lilikan/pull/1995). TL sửa 2/1 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1330.md).

- **Làn** A · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N4), UI/UX · **Mô phỏng** #1995 đã duyệt 2/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**11 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U12`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 86–154 | 86–154 | 250 |
| 2 | `crates/lilikan-core/src/foundation/n4_versions/create.rs` | dòng 47–174 | 47–174 | 462 |
| 3 | `crates/lilikan-core/src/foundation/n4_versions/create_undo.rs` | dòng 59–106 | 59–106 | 133 |
| 4 | `crates/lilikan-core/src/foundation/n4_versions/create_undo.rs` | dòng 170–245 | 170–245 | 348 |
| 5 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 422–591 | 422–591 | 528 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 116–232 | 116–232 | 368 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 511–581 | 511–581 | 279 |
| 8 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan/rebind.rs` | dòng 1–108 | 1–108 | 447 |
| 9 | `docs/phieu/P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md` | dòng 24–63 | 24–63 | 672 |
| 10 | `src-tauri/src/version.rs` | dòng 49–186 | 49–186 | 456 |
| 11 | `app/src/app/DocPane.svelte` | dòng 442–513 | 442–513 | 286 |

- **Gấp** (TL 2/1): dữ liệu tác giả đã xác nhận bị mất chỗ mà không tự về, đúng loại lỗi chặn beta.

## Mục tiêu

Chương 12 có 40 chỗ nhắc nhân vật đã xác nhận. Viết lại ở v2 hai tuần, không ưng, bấm «Viết bản này» ở v1. Bốn mươi chỗ và các cảnh về đúng như trước khi tạo v2. Nay tên ở mọi đoạn từng viết lại thành «mất chỗ», gõ thêm rồi lưu cũng không về.

Ghim v1 làm bản chính, đang viết v2, sang Tìm kiếm rồi Esc: về đúng v2, gõ tiếp được. Nay ra v1 chỉ đọc.

## Bất biến

1. Ba lối về một bản cũ («Khôi phục…», «Viết bản này», «Viết bản mới từ đây…») cho **cùng** kết quả với mọi chỗ nối đang đăng ký ở `anchor_hooks()` (nay là cảnh, tên Wiki và nguồn trích Wiki). Ý, ghi chú, dữ kiện theo cùng đường khi có điểm nối.
2. Đi v1 → v2 → v1 → v2 không mất thêm chỗ nào so với lúc rời từng bản. Về đúng bản văn mà chỗ đó đã gắn lần trước thì **luôn** về chỗ cũ, kể cả khi cuối đoạn có chữ lặp («ra Sáu Sáu»), nơi luật đoán của [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) ca 4b sẽ bỏ qua: đây là chữ cũ nguyên vẹn, không phải đoán.
3. Đổi phiên bản và dò lại chỗ nối là một giao dịch: có đủ, hoặc chưa đổi gì.
4. Đổi phiên bản không đổi chữ của bản nào.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca đầu ở Mục tiêu, bằng «Viết bản này» | giữa lượt ghi | như Mục tiêu; không còn việc «Cần gắn lại» của các chỗ đó |
| 1b | v1 có «Ông Sáu chống sào.». Ở v2: lượt lưu đầu thêm «Đêm ấy» vào trước, lượt sau đổi «Ông Sáu» thành «ông già». Về v1 | — | về đúng «Ông Sáu» ở đầu đoạn của v1 |
| 1c | Một đoạn v1 có ba chữ «Ông Sáu»; v2 xáo thứ tự câu rồi bỏ hai chữ. Về v1 | — | đúng chữ thứ mấy như trước khi rời v1 |
| 1d | Ở v2 tác giả tự gắn lại chỗ đã mất sang chữ khác, rồi về v1 | — | v1 theo chỗ của v1; sang lại v2 thì theo chỗ tác giả tự gắn |
| 1e | Hai tên A, B ở v1; ở v2 A mất, B dời vào chỗ cũ của A. Về v1 | — | cả hai về đúng chỗ |
| 1f | Cảnh tự dời ở v1, sang v2 dời tiếp rồi mất. Về v1 | — | cảnh ở đúng chỗ của v1 |
| 1g | v1 → «Viết bản mới từ đây…» (v3) → v2 → v3, chưa gõ gì ở v3 | — | v3 đủ mọi chỗ như v1 |
| 1h | Như 1g, nhưng ở v3 gõ một câu làm **một** tên dời chỗ; sang v2 viết lại vài lượt rồi về v3 | — | đủ cả 40 tên: tên đã dời theo chỗ ở v3, 39 tên kia theo v1 |
| 1i | v4 tạo từ v3, v3 chưa gõ gì | — | lùi tiếp về v1, đủ mọi chỗ |
| 2 | Như ca 1, bằng «Viết bản mới từ đây…»; rồi Hoàn tác lượt tạo | — | như ca 1; Hoàn tác về đúng v2 cùng chỗ nối của v2. Nay `ver_create_undo` trả `SameContent` nên không dò lại: chữ khác thì phải dò |
| 3 | v1 → v2 → v1 → v2 | — | Bất biến 2 |
| 4 | Tác giả đã xác nhận hoặc từ chối một tên khi ở v2; đã tự gắn lại | — | xác nhận, từ chối theo tên nên giữ ở cả hai bản; chỗ tự gắn thì mỗi bản nhớ chỗ của bản đó (ca 1d), không bị xóa |
| 5 | Chỗ nối chỉ có ở v2, về v1 | — | mất chỗ, có việc như nay; sang v2 lại thì về |
| 6 | Chương 20.000 tiếng, 500 cảnh, 500 tên | — | trong mức thời gian của lượt Khôi phục; ghi số đo |
| 7 | Gửi lại cùng lượt; kho chỉ đọc; bài đang sửa ở khung khác | — | như nay |
| 8 | Vừa Khôi phục xong, chưa gõ gì, bấm Ctrl+Z (MD-423) | — | chạy đúng Hoàn tác của lượt khôi phục; đã gõ rồi thì chỉ hoàn tác chữ vừa gõ. Còn hiệu lực cả khi thông báo 8 giây đã ẩn, tới lúc gõ chữ đầu tiên hay đổi bài |
| 9 | Ca hai ở Mục tiêu, bằng «Trở lại vùng viết», Esc ở Tìm kiếm, nút lùi, từ Thư viện và Cài đặt (MD-421) | — | bản **đang viết**, đúng con trỏ, gõ được |
| 10 | Mở Chương từ mục lục, trang Truyện, Mở nhanh khi ghim v1 | — | như nay: bản chính, có dải báo (P-F46 ca 12c) |
| 11 | Mở một kết quả tìm ở bản chính | — | như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/`, `crates/lilikan-core/src/foundation/n4_versions/` và bộ thử; `crates/lilikan-core/src/modules/m02_wiki/` (`text_links.rs`, `citations.rs`: chỉ `choose_returning`); bộ thử chỗ nối ở `m02_wiki/`, `m04_tl/`; `src-tauri/src/` (ba lệnh gọi qua `session.editor`); `app/src/app/` (`DocPane.svelte`, `App.svelte`, `StudioPage.svelte`, `writing-place.svelte.ts`), `app/src/lib/features/versions/`, `app/src/lib/editor/` (ca 8), `app/src/lib/bridge/`, `app/tests/`; tệp sinh. Không migration, không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Hai commit: lõi (ca 1 đến 7), rồi màn (ca 8 đến 11).
- `ver_set_working`, `ver_create`, `ver_create_undo` gọi cùng đường dò chỗ gắn mà `Editor::with_restore` đang dùng. Không viết phép dò thứ hai.
- **Lấy chỗ từ chính bản sắp tới trước**, cho **mọi** chỗ nối, cả chỗ đang còn lẫn chỗ đã mất. Mỗi lần gắn ở `anchor_revisions` ghi rõ bản lưu; tìm lần gắn cuối **còn chỗ** theo thứ tự:
  1. ở đúng **bản nguồn**: với `ver_set_working`, `ver_create_undo` là bản lưu sắp mở; với `ver_restore`, `ver_create` là `source_revision_id` của yêu cầu;
  2. ở bản lưu khác thuộc phiên bản của bản nguồn;
  3. **chỗ nối đó** chưa có lần gắn nào còn chỗ ở phiên bản này thì lùi theo `doc_versions.source_revision_id`, tức bản mà nó được tạo từ, lặp lại tới khi gặp hoặc hết nguồn. Xét từng chỗ nối, không xét cả phiên bản;
  4. không có nữa mới theo luật của P-G03.

  Tìm thấy thì dò từ đó tới bản văn đang mở. Chỉ so với bản vừa rời là chưa đủ: `brings_back` tìm ở vị trí **lúc mất**, mà viết lại nhiều lượt thì vị trí đó đã khác v1 (ca 1b). Đây là thêm nguồn cho cùng phép dò, không phải phép dò thứ hai.
- **`ver_create` ghi lần gắn vào bản nguồn** (`source_id`, cùng nội dung), không vào bản lưu đầu của phiên bản mới: `find_reference` ở `create_undo.rs` coi mọi dòng trỏ vào bản lưu đó là có người dùng, nên Hoàn tác sẽ luôn bị từ chối.
- **Lượt lưu không đè lần gắn của phiên bản khác:** `rebind::made_by_scan` chỉ so giờ, nên cảnh tự dời ở v2 sẽ ghi đè dòng của v1. Thêm điều kiện cùng `version_id`; khác thì thêm dòng mới.
- **Hai tên đổi chỗ cho nhau giữa v1 và v2:** `choose_returning` ở `text_links.rs`, `citations.rs` đang chặn theo vị trí của v2; phải so với vị trí **đã tính cho bản sắp mở**.
- Giới hạn chấp nhận: tên đã mất ngay trong v1, rồi tác giả gõ lại đúng chữ đó ở đúng chỗ cũ, thì về v1 có thể tự nối lại.
- **Bản vừa rời vẫn phải truyền vào:** `anchor::scan_saved_doc` nay tự đọc `parent_revision_id`, tức bản lưu trước của chính v1, nên gọi thẳng thì tên vẫn không về. Thêm tham số `previous_revision_id` (lượt lưu thường để trống), hoặc `RestoreWrite::ContentChanged { from, to }`.
- Thêm hàm nhận `&Editor` cho hai lệnh, giữ hàm `&Vault` cũ cho bộ thử; ở `src-tauri/src/version.rs` gọi bằng `session.editor` và bỏ `session.edit_grant` như `ver_restore`, giữ thứ tự khóa `session` trước `editor`. Điểm nối có sẵn ở `Editor::registered_anchor_hooks()`.
- Ca 8: một trạng thái «việc cấp tài liệu vừa làm» ở Soạn thảo, [P-F84](P-F84-chia-chuong-tai-con-tro.md) ca 9b dùng chung.
- Ca 9: cả nút lùi của chuột, bàn phím (`hashchange`); dùng lại nhánh `fromPoint` của nút «Mở v2».
- Nên nhận sau khi đợt #1974 gộp: nhiều tệp trùng.
- [P-F99](P-F99-mo-tu-cho-gan-toi-ban-dang-viet.md), [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md) sửa cùng chỗ mở bài ở `DocPane.svelte`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; chuột, bàn phím.
- **Ngoài miền:** trộn hai phiên bản; chỗ nối ở bản dịch khi đổi phiên bản của bản gốc; tự lấy lại chỗ đã mất từ trước khi có phiếu này.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 9 đỏ trước khi sửa, qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** làm đúng hai chuyện ở Mục tiêu trên Windows.

## Không làm

So sánh hai bản cũ ([P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md)).

## Bàn giao

Điền trước khi mở PR.
