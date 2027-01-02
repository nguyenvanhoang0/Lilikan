# P-K41 · Sao chép hồ sơ Dùng chung để chỉnh riêng: kỹ năng đi theo, Hoàn tác không bỏ rơi thuật ngữ (lõi)

- **Tạo lúc** 2027-01-02 02:34 (UTC+07:00)
- **Ảnh hưởng đến** Hồ sơ Wiki, cây kỹ năng, Thuật ngữ.
- **Bản sửa của** Không có. [kiểm định mã nguồn 2/1 1:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0148.md), mục 2. Phần sót của [P-G82](P-G82-ban-rieng-nhan-cho-noi-cua-truyen.md). TL sửa 2/1 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0230.md). TL sửa 1/1 theo mô phỏng [#1943](https://github.com/nguyenvanhoang0/Lilikan/pull/1943). TL sửa 1/1 theo mô phỏng [#1951](https://github.com/nguyenvanhoang0/Lilikan/pull/1951).

- **Làn** D · **Bước** Đợt 4 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Mô phỏng** #1951 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-E38](P-E38-noi-man-quan-he.md), [P-F24](P-F24-nhap-he-bac-va-ky-nang.md)

## Mục lục đọc

**6 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K41`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/skills/mod.rs` | dòng 200–250 | 200–250 | 160 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/commands/sharing.rs` | dòng 108–262 | 108–262 | 679 |
| 3 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 153–200 | 153–200 | 267 |
| 4 | `src-tauri/src/wiki.rs` | dòng 30–34 | 30–34 | 27 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/copy/take_over.rs` | dòng 41–315 | 41–315 | 1.241 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/copy.rs` | dòng 100–209 | 100–209 | 352 |

## Mục tiêu

Cây kỹ năng của Truyện có «Kiếm pháp Bến Gió» gắn hồ sơ Dùng chung. Sao chép hồ sơ đó để chỉnh riêng: kỹ năng mở ra bản riêng như mọi chỗ khác. Nay cả Truyện dùng bản riêng, riêng kỹ năng vẫn mở bản chung.

## Bất biến

1. Chuyển hết hay không chuyển gì, trong một giao dịch.
2. Hoàn tác trả mọi chỗ về bản chung, hoặc từ chối và nói vì sao; không để chỗ nào trỏ hồ sơ đã vào Lưu trữ.
3. Chỉ chạm dữ liệu của Truyện đích.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu; kỹ năng ở cây đã bỏ | giữa lượt ghi | như Mục tiêu; cũng đi theo |
| 2 | Hoàn tác, kể cả khi Truyện **chỉ** dùng bản chung qua cây kỹ năng | — | kỹ năng về bản chung; nay trường hợp sau bị coi là «chưa từng dùng» nên cất bản riêng mà bỏ rơi kỹ năng |
| 3 | Gắn một kỹ năng **mới** với bản riêng rồi Hoàn tác | — | Truyện đã dùng bản chung (`was_used`): cũng về bản chung, cùng luật với ca 9c của P-G82. Chưa từng dùng: `conflict.state` như ca 7b của P-G82 |
| 4 | Đặt tên tiếng Anh cho bản riêng rồi Hoàn tác | — | từ chối, `fields` ghi `terms`; nay báo xong mà thuật ngữ gắn hồ sơ ở Lưu trữ |
| 5 | Kỹ năng của Truyện khác dùng cùng hồ sơ Dùng chung | — | không đổi |
| 6 | Số chỗ ở lượt xem trước và ở `moved` của `wiki_profile_copy` | — | `skill_nodes` là một số riêng, không cộng vào `attribute_refs` |
| 7 | Quan hệ, Đối chiếu bản dịch đang tắt | — | vẫn chuyển, vẫn kiểm: dữ liệu còn đó |
| 8 | Gói có lượt chuyển này; gửi lại cùng `op_id` | — | như P-G82 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (`copy.rs`, `copy/`, `commands/sharing.rs`), `crates/lilikan-core/src/modules/m03_rel/` và `m10_tr/` (mỗi nơi một hàm qua hợp đồng), nút ở `app/src/lib/features/wiki-browse/` nếu P-F54 đã gộp, `crates/lilikan-core/src/contracts/`, và bộ thử (gồm `take_over.rs` ở `tests/wiki_placed_package/`, `tests/profile_merge/`); `src-tauri/src/wiki.rs`, `src-tauri/src/tests/wiki/sharing.rs`; `app/src/lib/bridge/sample-wiki-take-over.ts` và bộ thử của nó (chỉ thêm trường, không dựng kỹ năng giả); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả). Tệp sinh. Không migration, không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Điểm nối **riêng** cho lượt này (`ProfileTakeOverHook` ở `contracts/profile_merge.rs`: đếm, chuyển, trả về, kê chỗ đang giữ), danh sách đặt ở `src-tauri/src/wiki.rs`. Hàm đếm nhận `&Connection`; M2 truyền sẵn danh sách ID đích đã đi hết chuyển hướng, M3 không tự đọc `wiki_redirects`. M3 **không** kê `rel_skill_nodes` ở chỗ đang giữ, nếu không thì ca 2, 3 bị chặn. Không đưa M10 vào danh sách `MERGE`: danh sách đó chạy cả ở lượt gộp hồ sơ.
- `was_used` tính cả kỹ năng. Tìm hết bảng có cột trỏ hồ sơ trong DDL, kể ở Bàn giao từng bảng: chuyển, từ chối lúc Hoàn tác, hay không cần và vì sao.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06.
- **Ngoài miền:** gộp bản riêng trở lại bản chung.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 4 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1959 đã duyệt Đạt.

## Không làm

Đổi luật chuyển của P-G82 cho các chỗ đã có.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 6/6 mục phiếu, 1/1 Rust, báo cáo mô phỏng #1951, #1943. Ngoài mục lục: Bàn giao P-G82 (luật ca 7b, 9c), `m03_rel/direct/merge.rs` (`holdings`), `m10_tr/terms.rs` (thuật ngữ nhận hồ sơ nào), `m02_wiki/scope.rs` (`TARGETS`), và DDL để kê bảng.
- **Đã xong** Hợp đồng `ProfileTakeOverHook` ở `contracts/profile_merge.rs`; `SkillTakeOver` (M3) đếm và chuyển kỹ năng cả hai chiều, `TermTakeOver` (M10) kê `terms`; danh sách `TAKE_OVER` ở `src-tauri/src/wiki.rs`, tách khỏi `MERGE`. `skill_nodes` có ở lượt xem trước và `moved`. Trả về dùng chung hàm chuyển với đích đổi chiều.
- **Bảng có cột trỏ hồ sơ**
  - Chuyển: `wiki_text_links`, `wiki_attribute_refs`, dấu «Để sau», `scope_shared_refs` (P-G82); `rel_skill_nodes` (phiếu này).
  - Từ chối lúc Hoàn tác: `rel_relations`, `rel_rank_holdings`, `rel_skill_learned`, `prop_participants`, `prop_turn_people`, `prop_answers`, `prop_pins`, `moc_fact_states`, `wiki_merges`, `wiki_redirects` (P-G82); `tr_terms` (phiếu này). Việc dời mốc ở `review_queue` chỉ có khi còn quan hệ hay dữ kiện nên đã bị chặn theo.
  - Không cần, là nội dung của chính bản riêng, vào Lưu trữ cùng nó: tên, loại, tag, mục, trường, `wiki_citations`, `wiki_placements`, `wiki_adoptions`.
  - Không cần, là lịch sử: `provenance`, `archive_ops`, `core_events`, `tr_context_items` (đọc từ ảnh chụp).
  - Không cần, chưa lệnh nào gắn hồ sơ vào: `tl_mentions`, `tl_lanes`, các cột nơi chốn, người của `cal_*`, `moc_claims`, `moc_knowledge`, `moc_reveals`, `rel_goals`, `rel_commitments`, `rel_adjacency`, `asset_uses`; `idea_uses` chỉ nhận Chương, cảnh, bản văn.
- **Kiểm** Bảng ô → bộ thử → đỏ hay hồi quy ở thân PR.
- **Còn mở** Nút ở `wiki-browse/` chưa làm vì P-F54 chưa gộp. Màn gửi `take_over` là [P-E38](P-E38-noi-man-quan-he.md), [P-F24](P-F24-nhap-he-bac-va-ky-nang.md).
- **Tiêu hao** Một phiên; không có số đo hạn mức.
- **Câu hỏi cho TL** 1) Truyện chỉ dùng bản chung ở cây kỹ năng: Hoàn tác xong thì bản chung hiện trong danh sách Wiki của Truyện, trước đó không hiện (theo luật «Truyện dùng lại bản chung» của P-G82). Giữ vậy? 2) Ý đưa vào bản riêng vẫn ghi là của bản riêng đã cất sau Hoàn tác, vì chữ đã nằm trong bản đó. Có cần chặn không?

**Đóng phiếu (TL, 2/1):** PR #1959 đã gộp vào `main` qua PR ghép #1974. Hoàn tác «Dùng bản riêng» đủ mọi nơi dùng. TL trả lời: bản chung hiện trong danh sách Wiki của Truyện sau Hoàn tác là đúng luật P-G82.
