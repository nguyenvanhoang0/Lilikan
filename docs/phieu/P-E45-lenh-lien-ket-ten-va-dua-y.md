# P-E45 · Lệnh Tauri xác nhận tên trong bản văn và đưa ý vào Wiki

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Ý tưởng, Kiểm tra.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo mô phỏng [#1058](https://github.com/nguyenvanhoang0/Lilikan/pull/1058). Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Vòng 2 [#1066](https://github.com/nguyenvanhoang0/Lilikan/pull/1066). TL đối chiếu lại tên hàm khi P-M93, P-M94 vào `main`. [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 6 (TL 29/12).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1066 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) đã gộp #1386); **Mở khóa** [P-E46](P-E46-dua-y-vao-wiki-tren-man.md), [P-E47](P-E47-ten-wiki-trong-vung-viet.md), [P-F21](P-F21-doi-ten-ho-so-thay-chu-trong-bai.md), [P-F29](P-F29-ho-so-nhac-toi-o-chuong-nao.md)

## Mục lục đọc

**7 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E45`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/wiki.rs` | dòng 1–41 | 1–41 | 100 |
| 2 | `docs/phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md` | dòng 62–89 | 62–89 | 570 |
| 3 | `docs/phieu/P-M94-dua-y-tuong-vao-wiki.md` | dòng 69–89 | 69–89 | 468 |
| 4 | `src-tauri/src/state.rs` | dòng 267–267 | 267–267 | 2 |
| 5 | `src-tauri/src/editor.rs` | dòng 213–262 | 213–262 | 223 |
| 6 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 103–112 | 103–112 | 29 |
| 7 | `crates/lilikan-core/src/modules/m01_idea/mod.rs` | dòng 60–82 | 60–82 | 68 |

## Mục tiêu

Cửa sổ thật xác nhận «Ông Sáu» ở Chương 12, gõ thêm phía trước rồi lưu: đọc lại liên kết vẫn đúng chữ. Đưa một câu của ý vào hồ sơ, đọc từ ý thấy hồ sơ đã nhận.

## Phạm vi sửa

`src-tauri/src/wiki.rs`, `editor.rs`, `state.rs`, `main.rs`, bộ thử adapter; `crates/lilikan-core/src/modules/m02_wiki/commands.rs` (khai mô-đun) và `commands/` (tệp mới cho năm lệnh, `Req`, `Res`) và một hàm đọc công khai ở `m01_idea` trả Doc của ý, kể cả khi ý ở Lưu trữ (phiếu cho phép); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`, gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- Đọc: `wiki_text_link_list`, `wiki_idea_adoption_list`. Ghi: `wiki_text_link_decide`, `wiki_text_link_relink`, `wiki_idea_adopt`.
- **Gửi lại khác nội dung** (thay câu chung ở trên): `wiki_idea_adopt` và lượt **tạo** liên kết thì `conflict.state`; lượt sửa tại chỗ và `relink` chỉ bảo đảm trạng thái cuối, theo Bất biến 9 của [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md).
- **`wiki_idea_adopt`** nhận `idea_id` và revision màn đã xem (`idea_get` đã trả); adapter lấy Doc từ M1 rồi gọi `adopt_idea`. Không tự thay bằng revision hiện tại: ý đã đổi thì lõi trả `conflict.stale`, cả khi đưa cả ý. Revision chỉ được trống khi ý không có Doc; thiếu mà ý có Doc: `input.invalid`.
- **Vùng chọn:** `wiki_idea_adopt` nhận `selection { start, end }` theo **vị trí ký tự UTF-16 trong chuỗi nội dung mà `idea_get` trả**, trống là đưa cả ý. Hàm đọc của M1 mà phiếu được phép thêm đổi vị trí đó sang ID đoạn và vị trí trong đoạn; lệch ranh giới ký tự hoặc ngoài chuỗi thì `input.invalid`. `wiki_idea_adoption_list` trả lại cùng dạng vị trí, câu trích và cờ đã mất chỗ.
- **Một danh sách điểm nối:** `WikiAnchorSave` thêm vào danh sách của `Editor` ở `state.rs`; `editor.rs` gọi `ed_doc_save` của lõi, bỏ danh sách thứ hai đang chép tay. Có hai danh sách thì tự lưu hoặc khôi phục phiên bản sẽ bỏ sót Wiki.
- Điểm nối lưu chạy cho mọi Doc, kể cả khi Wiki tắt; lỗi ở điểm nối làm hỏng lượt lưu thì tác giả thấy lỗi lưu như thường, chữ còn trong khung.
- Thêm điểm nối không làm chậm lưu: ghi số đo trước, sau với Chương 20.000 tiếng, hai điểm nối.
- Quyết định và gắn lại ở Chương đang **Lưu trữ** phải trả `notfound.archived`; lõi hiện vẫn ghi (duyệt [#1182](https://github.com/nguyenvanhoang0/Lilikan/pull/1182)): sửa một dòng ở `text_links.rs`, kèm ca. Hoàn tác về hồ sơ vừa vào Lưu trữ trả cùng mã: có câu báo.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12.
- **Ngoài miền:** ứng viên tên tự động ([P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md)).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Vùng chọn qua hai đoạn, có emoji, sát đầu và cuối nội dung: đọc lại đúng câu.
- [x] Ca ở Mục tiêu qua đường lưu thật của app.
- [x] Hai điểm nối (Timeline, Wiki) cùng chạy trong một giao dịch.
- [x] Xác nhận tên, rồi khôi phục phiên bản cũ: liên kết được dò lại.
- [x] Đưa một câu, sửa ý, gửi lại cùng `op_id`; đưa một câu, ý vào Lưu trữ, gửi lại: kết quả cũ. Ý chỉ có tiêu đề: đưa cả ý được, cả loại có Doc rỗng (tạo bằng app) lẫn loại cũ không có Doc.
- [x] Wiki tắt: ghi `module.off`; đọc liên kết `contract.provider_off`; đọc theo ý vẫn trả; lưu bản văn được.
- [x] Các ca `ed_doc_save` cũ đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1475 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc** 7/7 mục phiếu, 12/12 mục `bat-dau`, 1/1 mục `ma-rust`, mô phỏng #1058, #1066. Đọc thêm: `text_links.rs`, `adoption.rs`, `anchor_save.rs` của M2 và `encode`, `decode` của Ý tưởng (viết lệnh trên đó); báo cáo duyệt #1182.
- **Đã xong**
  - Năm lệnh ở Hợp đồng. Kiểu và ca dùng ở `m02_wiki/commands/text_links.rs`, `adoption.rs`.
  - `m01_idea/text_positions.rs`: đọc Doc của ý ở đúng mốc màn đã xem, đổi vị trí UTF-16 sang đoạn và ngược lại. Đọc theo mốc nên gửi lại sau khi ý đã sửa vẫn ra cùng một chỗ.
  - Danh sách điểm nối chỉ còn ở `state.rs` (`anchor_hooks`), gồm Timeline và Wiki; tự lưu, sửa ý và khôi phục phiên bản cùng dùng.
  - Quyết định và gắn lại trả `notfound.archived` khi Chương, bản thảo hoặc Truyện ở Lưu trữ.
- **Điểm nối**
  - P-E46: `selection` tính trên chuỗi `idea_get` trả. `wiki_idea_adoption_list` trả hồ sơ, không trả mục đã nhận (câu hỏi 2).
  - P-E47: biên của liên kết tính theo Unicode scalar trong đoạn, như lệnh Timeline. Hoàn tác về hồ sơ vừa vào Lưu trữ dùng câu có sẵn của `notfound.archived`.
- **Bộ thử** `src-tauri/src/tests/wiki/text_links.rs`, `adoption.rs`; một ca ở `m02_wiki/tests/text_links.rs`. Bảng ca ở thân PR.
- **Lưu Chương 20.000 tiếng** (bản dựng gỡ lỗi, trung vị 20 lượt), một điểm nối → hai: không có liên kết 4,8 → 4,8 ms; 100 liên kết 4,7 → 10,0 ms. Bộ đo: `save_time_with_one_and_two_owners`.
- **Còn mở** Ý có Doc rỗng: `idea_create`, `idea_update` không cho nội dung trống, nên bộ thử tạo bằng cách lưu thẳng Doc của ý.
- **Tiêu hao** 1 phiên; không có số đo hạn mức.

**Câu hỏi cho TL**

1. Cất Chương chỉ đánh dấu Chương, không đánh dấu Doc, nên `ed_doc_save` vẫn lưu được vào Chương ở Lưu trữ; báo cáo #1182 ghi là lệnh lưu từ chối. Phiếu này chỉ chặn phần Wiki. Có mở phiếu chặn ở lệnh lưu không?
2. P-E46 muốn bấm vào ý thì mở đúng mục, nhưng lượt đưa vào không lưu mục nào đã nhận. Bản đầu chỉ mở hồ sơ, hay thêm cột lưu mục?

**Đóng phiếu (TL, 30/12):** PR #1475 đã gộp vào `main` qua PR ghép #1500. Hai câu ở Bàn giao và ca còn thiếu sang P-F77.
