# P-G82 · Sao chép hồ sơ Dùng chung để chỉnh riêng: các tên đã nối trong Truyện chuyển sang bản riêng (lõi và lệnh)

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, tên trong bài, mọi hộp có «Sao chép để chỉnh riêng».
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 47 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). MD-308. TL sửa 31/12 theo mô phỏng [#1785](https://github.com/nguyenvanhoang0/Lilikan/pull/1785). TL sửa 1/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0730.md). TL sửa 31/12 theo mô phỏng [#1792](https://github.com/nguyenvanhoang0/Lilikan/pull/1792).

- **Làn** D · **Bước** Đợt 4 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10), Hợp đồng · **Mô phỏng** #1792 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-F16](P-F16-ho-so-dung-chung-vao-truyen.md) đã gộp) ([P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) đã gộp); **Mở khóa** [P-E38](P-E38-noi-man-quan-he.md)

## Mục lục đọc

**14 mục · khoảng 4.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G82`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/copy.rs` | dòng 66–215 | 66–215 | 508 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/scope.rs` | dòng 28–164 | 28–164 | 596 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/commands/sharing.rs` | dòng 80–185 | 80–185 | 460 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 82–130 | 82–130 | 222 |
| 5 | `docs/phat-trien/sqlite/workspace/m02_wiki/0006_tu_choi_lien_ket_khong_ho_so.sql` | dòng 1–33 | 1–33 | 193 |
| 6 | `docs/phieu/P-F16-ho-so-dung-chung-vao-truyen.md` | dòng 60–80 | 60–80 | 159 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/direct/merge/survey.rs` | dòng 120–211 | 120–211 | 380 |
| 8 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 310–340 | 310–340 | 122 |
| 9 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 100–183 | 100–183 | 421 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/copy/fields.rs` | dòng 1–182 | 1–182 | 720 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 190–262 | 190–262 | 279 |
| 12 | `crates/lilikan-core/src/modules/m06_prop/merge.rs` | dòng 501–528 | 501–528 | 81 |
| 13 | `src-tauri/src/wiki.rs` | dòng 29–34 | 29–34 | 29 |
| 14 | `crates/lilikan-core/src/foundation/n1_vault/core_events.rs` | dòng 51–96 | 51–96 | 124 |

## Mục tiêu

«Ông Sáu» ở Dùng chung, Truyện Mùa gió chướng đang dùng, 42 chỗ trong bài đã nối với ông. Tác giả cần ghi quan hệ cho Ông Sáu nên bấm «Sao chép để chỉnh riêng»: Truyện có một Ông Sáu của riêng nó, cả 42 chỗ nối sang bản đó, bản Dùng chung không còn trong danh sách của Truyện này. Truyện khác không đổi gì. Nay Truyện có hai Ông Sáu, 42 chỗ vẫn nối bản cũ, mà hai hồ sơ khác phạm vi nên không gộp được.

## Bất biến

1. Chỉ dữ liệu của **Truyện đó** đổi. Bản Dùng chung và mọi Truyện khác giữ nguyên từng chữ.
2. Sao chép, chuyển chỗ nối và thôi dùng bản chung nằm trong một giao dịch.
3. Không quyết định nào của tác giả mất: chỗ đã xác nhận vẫn xác nhận, chỗ đã từ chối vẫn từ chối.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | như Mục tiêu; trả số chỗ đã chuyển |
| 2 | Xem trước | — | số chỗ trong bài, số trường của hồ sơ khác đang trỏ tới, không ghi gì |
| 3 | Chỗ nối bằng tên khác «Sáu đò» | — | nối vào đúng tên «Sáu đò» của bản riêng |
| 4 | Chỗ đang «Cần gắn lại»; chỗ ở Chương trong Lưu trữ | — | cũng chuyển, trạng thái giữ |
| 5 | Trường «Cha» của hồ sơ Hạnh (của Truyện) trỏ tới Ông Sáu | — | trỏ sang bản riêng |
| 6 | Bản chung từng được gộp, chỗ nối còn ghi ID cũ | — | vẫn tính và chuyển, theo `TARGETS` của `scope.rs` |
| 7 | Truyện chưa dùng bản chung, chưa có chỗ nối | — | chỉ sao chép như nay, số chuyển là 0 |
| 7b | Hoàn tác ca 7 | — | bản riêng vào Lưu trữ; Truyện **không** tự dùng bản chung. Đã có chỗ nối tới bản riêng thì `conflict.state` |
| 7c | Hạnh và Ông Sáu cùng ở Dùng chung, «Cha» của Hạnh trỏ Ông Sáu; chép Ông Sáu trước, chép Hạnh sau | — | «Cha» của Hạnh riêng trỏ tới Ông Sáu **riêng**. Truyện có từ hai bản riêng của Ông Sáu thì bỏ trống và nêu tên ở phần bị bỏ |
| 8 | Bản chung đã đổi giữa lúc xem trước và lúc bấm | — | không chặn: số trả về là số thật |
| 9 | Hoàn tác | — | mọi chỗ về bản chung, Truyện dùng lại bản chung, bản riêng vào Lưu trữ |
| 9a | Hoàn tác khi bản chung đã vào Lưu trữ, hay đã mất | — | `conflict.state`, không ghi |
| 9d | Hoàn tác một bản sao thường (không `take_over`) | — | `conflict.state` |
| 9b | Hoàn tác khi bản riêng đã có quan hệ, cấp bậc, kỹ năng, mệnh đề, dữ kiện theo mốc | — | `conflict.state` kèm loại đang giữ; không ghi gì |
| 9c | Hoàn tác khi bản riêng có thêm tên mới, đã nối vài chỗ bằng tên đó | — | các chỗ đó cũng về bản chung, để trống phần «nối bằng tên nào» |
| 10 | Mất phản hồi, gửi lại cùng `op_id` | sau khi ghi | một bản riêng, `moved` trống kèm `replayed` như nay |
| 11 | Ngắt giữa lượt | sau khi chép, trước khi chuyển | không có gì đổi |
| 12 | Sao lưu, phục hồi, nhập gói sau đó | — | như đã chuyển |
| 13 | 5.000 chỗ nối | — | ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/`, `contracts/profile_merge.rs` và phần thực hiện ở `m03_rel/`, `m06_prop/`, `m07_facts/` (một hàm đọc), bộ thử; `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại sự kiện); `src-tauri/src/wiki.rs`, `main.rs`, bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `wiki_profile_copy`, hai lệnh, phiếu cho phép); `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Không migration, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `wiki_profile_copy` nhận thêm `take_over`, vắng là không: có thì chép xong chuyển chỗ nối của Truyện đích rồi gỡ quan hệ Dùng chung. Chỉ nhận khi nguồn là hồ sơ Dùng chung, khác thì `input.invalid`. Trả thêm `moved` { `text_links`, `attribute_refs` }.
- Lệnh đọc `wiki_profile_take_over_preview` và lệnh `wiki_profile_take_over_undo` { `op_id`, `copy_op_id` }.
- Chuyển chỗ nối là đổi `profile_id`, `name_id` tại chỗ ở `wiki_text_links` cho **mọi** lần gắn thuộc Truyện đó, không tạo lần gắn mới. Ghép tên cũ với tên mới theo cặp lúc chép, không dò lại bằng chữ; tên cũ thuộc một hồ sơ từng gộp vào bản chung (ca 3 gặp ca 6) thì ghép theo chữ và ngôn ngữ, không có thì để trống.
- Số ở bản xem trước và `moved` là số hàng **sẽ đổi thật**, gồm cả chỗ cần gắn lại và lần gắn cũ; khác số «đang dùng» của `scope.rs`.
- **Nhớ cho Hoàn tác:** dấu nguồn không ghi lượt có `take_over` hay không, và trước đó Truyện có dùng bản chung hay không. Ghi hai điều này ở một sự kiện `core_events` mang `op_id`, theo mẫu `m01_idea/ideas.rs`; không thấy sự kiện (bản sao thường, đã quá 90 ngày) thì `conflict.state`. Hoàn tác đưa mọi chỗ và mọi trường của Truyện đang trỏ bản riêng về bản chung, tên ghép theo chữ và ngôn ngữ. Gửi lại cùng `op_id`: thành công, không ghi; cùng `op_id` mà khác bản riêng thì `conflict.state`, như `n1_vault/archive.rs`. Sự kiện không đi theo gói: phục hồi hay nhập sang máy khác rồi thì Hoàn tác trả `conflict.state`.
- **Ca 7c:** áp cho mọi lượt chép vào Truyện, có `take_over` hay không. Trường trỏ tới một hồ sơ Dùng chung (đi theo lượt gộp): Truyện có **đúng một** bản riêng đang dùng của hồ sơ đó thì trỏ sang bản riêng; có từ hai bản thì vào `omitted_refs` như đang làm, mang tên hồ sơ chung; không có thì như nay. Bản ở Lưu trữ hay đã xóa không tính.
- Ca 9b: M2 không đọc bảng của mô-đun khác, hỏi qua một hàm đọc mới của `ProfileMergeHook`, trả các loại đang giữ **một** hồ sơ. Không dùng `survey`: hàm đó đếm theo cặp nguồn, đích nên bỏ sót bậc, kỹ năng, dữ kiện. Kiểm đúng các bảng mà lượt gộp đang chuyển; dữ kiện đã gỡ không tính.
- Thuật ngữ bản dịch chỉ nhận hồ sơ của chính Truyện, nên không có gì phải chuyển.
- Phát `PROFILE_CHANGED` cho bản riêng và báo chỉ mục như lượt gộp. Nguồn trích (`wiki_citations`) do lượt chép lo, như nay.
- [P-E42](P-E42-noi-man-menh-de.md), [P-E44](P-E44-noi-wiki-x-timeline.md), [P-F24](P-F24-nhap-he-bac-va-ky-nang.md) dùng cùng nút: gửi `take_over`. [P-G47](P-G47-ten-khac-chi-khac-dau-va-ten-song-qua-tach-doan.md) (#1753) cũng sửa `text_links.rs`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06.
- **Ngoài miền:** hồ sơ Dùng chung nhận thẳng quan hệ, cấp bậc, mệnh đề; đưa bản riêng trở lại Dùng chung.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 5, 9 đỏ trước khi sửa.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1822 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1822 đã duyệt Đạt.

## Không làm

Đổi phần nội dung được chép của `copy_profile`, trừ **đích** của trường trỏ hồ sơ theo ca 7c.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 14/14 mục phiếu, 1/1 Rust, báo cáo mô phỏng #1792. Ngoài mục lục: `m02_wiki/text_links.rs`, `lifecycle.rs`, `candidates/marks.rs`, `n1_vault/archive.rs`, `provenance.rs`, `shared_refs.rs`, `sample-wiki.ts` (chỗ phải gọi hoặc sửa).
- **Đã xong** `copy_and_take_over`, `preview_take_over`, `undo_take_over` ở `m02_wiki/copy/take_over.rs`; `wiki_profile_copy` nhận `take_over`, trả `moved`; hai lệnh `wiki_profile_take_over_preview`, `wiki_profile_take_over_undo`. Ca 7c áp cho mọi lượt chép. `ProfileMergeHook::holdings` là hàm đọc mới, M3, M6, M7 tự trả loại đang giữ. Sự kiện mới `wiki.profile_taken_over`. Cầu mẫu ở `sample-wiki-take-over.ts`.
- **Kiểm** Bảng ô → bộ thử → đỏ hay hồi quy, và số đo ca 13, ở thân PR.
- **Chọn hẹp nhất** `fields` của lỗi ca 9b dùng đúng tên ở `MergeCounts`: `relations`, `rank_holdings`, `learned_skills`, `propositions`, `facts`. Bản riêng đã vào một lượt gộp thì Hoàn tác trả `conflict.state`. Cùng `op_id` mà khác `take_over` cũng `conflict.state`. Trường của chính bản riêng trỏ về nó thì ở lại khi Hoàn tác.
- **Thêm ngoài Bảng ca** Dấu «Để sau» của Truyện đi theo bản riêng và về lại khi Hoàn tác (Bất biến 3), nếu không thì việc ở Cần xử lý trỏ tới hồ sơ Truyện không còn thấy.
- **Điểm nối** Màn gửi `take_over: true`, lấy số ở lệnh xem trước để hỏi, lấy `moved` để báo; `copy_op_id` của Hoàn tác là `op_id` lượt chép. Trên cầu mẫu, số chỗ trong bài đặt ở `wikiUses.counts[<id>].text_places`.
- **Còn mở** Không. Chưa màn nào gửi `take_over`: [P-E38](P-E38-noi-man-quan-he.md), [P-E42](P-E42-noi-man-menh-de.md), [P-E44](P-E44-noi-wiki-x-timeline.md), [P-F24](P-F24-nhap-he-bac-va-ky-nang.md).
- **Tiêu hao** Một phiên; không có số đo hạn mức.
- **Câu hỏi cho TL** 1) Việc «Để sau» tác giả đã đóng ở Cần xử lý hiện lại một lần sau khi chuyển, vì N2 nhận ra việc theo ID hồ sơ; giữ vậy hay sửa ở N2? 2) Ý đã đưa vào bản chung vẫn ghi là của bản chung, không theo bản riêng. Đúng ý không?

**Đóng phiếu (TL, 2/1):** PR #1822 đã gộp vào `main` qua PR ghép #1902. Hồ sơ Dùng chung dùng trong Truyện: sao chép thành bản riêng thì chỗ nối của Truyện đi theo.
