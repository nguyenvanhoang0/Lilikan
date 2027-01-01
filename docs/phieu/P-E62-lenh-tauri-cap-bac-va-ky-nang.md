# P-E62 · Lệnh Tauri của Cấp bậc và Cây kỹ năng

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Quan hệ.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1171](https://github.com/nguyenvanhoang0/Lilikan/pull/1171). [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1130.md), mục 7. TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 8. TL sửa 30/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0330.md), mục 8. TL sửa 31/12 theo [đối chiếu mục đích 1:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0111-quan-he.md). TL sửa 31/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0230.md). TL sửa 31/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0430.md). Chủ dự án chốt 31/12 08:03, câu 27 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). Câu của người làm [#1600](https://github.com/nguyenvanhoang0/Lilikan/pull/1600) (P-K05), TL trả lời 31/12.

- **Làn** B · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M54](P-M54-thang-cap-bac.md), [P-M55](P-M55-cay-ky-nang.md) đã gộp) ([P-M96](P-M96-codec-goi-thang-bac-va-ky-nang.md) đã gộp #1399) ([P-E36](P-E36-lenh-tauri-quan-he.md) đã gộp #1607) ([P-G48](P-G48-bac-va-ky-nang-chi-trong-chuong-nay.md) đã gộp #1638); **Mở khóa** phần bậc của [P-E38](P-E38-noi-man-quan-he.md), [P-F24](P-F24-nhap-he-bac-va-ky-nang.md)

## Mục lục đọc

**5 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E62`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/ranks/mod.rs` | dòng 110–300 | 110–300 | 639 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/ranks/holdings.rs` | dòng 127–216 | 127–216 | 266 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/ranks/read.rs` | dòng 181–265 | 181–265 | 337 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/skills/learned.rs` | dòng 200–249 | 200–249 | 223 |
| 5 | `docs/phieu/P-E41-lenh-tauri-menh-de.md` | dòng 43–63 | 43–63 | 494 |

## Mục tiêu

Cửa sổ thật tạo hệ «Cảnh giới tu luyện» ba bậc, ghi Hạnh giữ Trúc Cơ từ Chương 5, tạo cây «Kiếm thuật», ghi Hạnh học rồi mất rồi học lại Kiếm khí; tra tại Chương 7 ra đúng bậc và kỹ năng còn thiếu.

## Phạm vi sửa

`src-tauri/src/relation.rs`, `main.rs`, bộ thử adapter; `crates/lilikan-core/src/modules/m03_rel/ranks/`, `skills/`: kiểu Req, Res, một hàm liệt kê cây kỹ năng, `seen` và luật gửi lại ở Hợp đồng (phiếu cho phép); `docs/phat-trien/hop-dong/loi.toml` (mô tả của `input.invalid` thêm `not_learned`, phiếu cho phép); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`. Lệnh **tạo**: gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Lệnh **đặt giá trị**: áp lại cùng giá trị là thành công, xét **trước** `seen`, theo MHT-06; không dựng sổ biên nhận, màn giữ trạng thái đọc được trước khi ghi để Hoàn tác. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- Tên lệnh, theo hàm đang có:

| Nhóm | Đọc | Ghi |
|---|---|---|
| Hệ bậc | `rel_rank_system_list` | `rel_rank_system_create`, `rel_rank_system_rename`, `rel_rank_system_archive`, `rel_rank_system_restore`, `rel_rank_levels_set` |
| Lần giữ | `rel_rank_history_get`, `rel_rank_at_get`, `rel_rank_holders_get` | `rel_rank_holding_add`, `rel_rank_holding_update`, `rel_rank_holding_remove` |
| Cây kỹ năng | `rel_skill_tree_list` (hàm mới: tên, số kỹ năng, đang Lưu trữ), `rel_skill_tree_get`, `rel_skill_at_get` | `rel_skill_tree_create`, `rel_skill_tree_rename`, `rel_skill_tree_archive`, `rel_skill_tree_restore` |
| Kỹ năng, đã học | `rel_skill_history_get` (hàm mới: người, cây; từng hàng học, mất kèm mốc và ID) | `rel_skill_save`, `rel_skill_remove`, `rel_skill_prereqs_set`, `rel_skill_record_add`, `rel_skill_record_remove` |

- `rel_rank_holding_update` sửa **một** lần giữ, `seen` là hàng đang hiện.
- `rel_rank_levels_set`, `rel_skill_prereqs_set` ghi đè cả danh sách: nhận `seen`, khác hiện trạng thì `conflict.stale`.
- `rel_rank_levels_set` bỏ một bậc có người **từng** giữ: `conflict.state` kèm tên bậc và những người từng giữ, từ Chương nào, gồm cả hồ sơ ở Lưu trữ.
- `rel_skill_remove` bị từ chối thì trả kèm những người từng học và các kỹ năng đang cần nó; `rel_skill_prereqs_set` tạo vòng thì trả kèm đường đi. Màn không viết lại luật.
- Xóa lần giữ, xóa hàng đã học rồi gửi lại: thành công; lõi nay trả `notfound.object`.
- Đọc bằng đường đọc có giao dịch của [P-A84](P-A84-diem-noi-chung-cua-lenh.md); tên hồ sơ trả kèm ID hiện hành.
- «Chỉ trong Chương này» (P-G48): `rel_rank_holding_add`, `rel_rank_holding_update`, `rel_skill_record_add` nhận `only_here`, mặc định sai; `rel_rank_history_get`, `rel_skill_history_get` trả cờ này. `rel_skill_record_add` với `only_here` ghi được cả «đang biết» lẫn «chưa biết».
- **Hồ sơ Dùng chung:** lệnh ghi trả `input.invalid` ở đúng trường hồ sơ, lý do riêng `shared_profile`, để màn nói rõ; hàm lõi giữ mã cũ, như [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md) đang làm. Một ca.
- **Hoàn tác tạo hồ sơ từ Chương (P-K05):** hồ sơ vừa tạo mà đã có lần giữ bậc, kỹ năng đã học thì coi là đã dùng, hoàn tác không cất hồ sơ đó. Hợp đồng gộp nay chưa đếm hai thứ này khi chưa có đích. Một ca.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 20 hệ, 300 kỹ năng, 5.000 lần giữ.
- **Ngoài miền:** nối hai hệ bậc (`rel_rank_links`).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mỗi lệnh một ca qua IPC thật; gửi lại; tắt `wiki.stat`; kho chỉ đọc.
- [x] Hai màn cùng thêm một bậc: lần sau `conflict.stale`, không mất bậc của lần trước.
- [x] Mọi lệnh đọc ở kho chỉ đọc; số câu SQL không tăng theo số lần giữ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1806 đã duyệt Đạt.

## Không làm

Giao diện; luật mới của lõi.

## Bàn giao

- **Đã đọc** 5/5. Đọc thêm phần còn lại của `ranks/`, `skills/`, `commands.rs`, `relation.rs` (khuôn P-E36) và `has_incoming_uses` của M2, vì phiếu sửa đúng các chỗ đó.
- **Đã xong**
  - 25 lệnh ở Hợp đồng; kiểu Req, Res ở `m03_rel/commands/ranks.rs`, `skills.rs` theo khuôn P-E36.
  - `seen`: `set_ranks_seen`, `edit_holding_seen`, `set_prerequisites_seen`. Điều kiện học so không kể thứ tự.
  - Lý do bị từ chối nằm ở `detail`, là JSON: `RelRanksHeld`, `RelSkillUsed`, `RelSkillCycle`. Mỗi người một dòng, ở mốc sớm nhất, kèm `chapter_id`, gồm cả hồ sơ ở Lưu trữ.
  - Xóa lần giữ, xóa hàng đã học, bỏ kỹ năng, cất và lấy lại: gửi lại đều thành công.
  - Hoàn tác tạo hồ sơ từ Chương: nay đếm cả kỹ năng đã học. Lần giữ bậc đã được đếm từ trước, nên vế đó là ca hồi quy.
- **Kiểm** Bộ kiểm đầy đủ đạt trên cây đã lấy `main`; riêng ba ca `p_c13_*` về tệp chỉ đọc đỏ vì phiên chạy bằng root, chạy bằng người dùng thường thì đạt. Chưa chạy Playwright: không đổi mã giao diện ngoài tệp sinh. Gỡ tạm phép so `seen` của danh sách bậc và chỗ đếm kỹ năng thì hai ca tương ứng đỏ. 25 lệnh trước đây chưa có nên mọi ca IPC đều đỏ trên mã cũ.
- **Ngoài phạm vi** `m02_wiki/lifecycle/preview.rs` và `m03_rel/direct/merge/survey.rs`, mỗi tệp một chỗ: dòng «Hoàn tác tạo hồ sơ» ở Hợp đồng cần cả hai. `tests/wiki/merge.rs` tách hàm bật tính năng để ca mới dùng lại.
- **Còn mở** #1786 cũng sửa `relation.rs`, `ranks/mod.rs`, `ranks/read.rs`: bên gộp sau lấy `main`. Cầu mẫu chưa có các lệnh này, thuộc P-E38.
- **Tiêu hao** một phiên; không đo được hạn mức.
- **Câu hỏi cho TL**
  1. `rel_skill_save` vừa thêm vừa sửa nên tôi cho nhận `seen`: trống là thêm mới, mã đã dùng cho giá trị khác trả `conflict.state`; có `seen` mà kho khác thì `conflict.stale`. Hợp đồng chưa nói rõ. Có đồng ý không?
  2. `loi.toml` ghi `detail` chỉ để chẩn đoán ở vài mã. Ở đây màn phải đọc `detail` để hiện lý do. Giữ cách này, hay thêm trường riêng vào `AppError`?
  3. Kỹ năng gắn hồ sơ đang ở Lưu trữ thì không đổi được tên (`notfound.archived`), vì lõi kiểm lại hồ sơ ở mọi lượt lưu. Luật cũ, tôi giữ nguyên. Có cần phiếu riêng không?

**Đóng phiếu (TL, 1/1):** PR #1806 đã gộp vào `main` qua PR ghép #1840. Lệnh Cấp bậc và Kỹ năng đọc, ghi được từ app. Đếm câu lệnh và tìm lượt gửi lại theo chỉ mục sang P-C49.
