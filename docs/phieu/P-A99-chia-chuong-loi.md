# P-A99 · Chia một Chương thành hai: lõi, giữ lịch sử và mọi thứ gắn vào chữ

- **Tạo lúc** 2026-12-29 22:10 (UTC+07:00)
- **Ảnh hưởng đến** Chương, cảnh, liên kết Wiki, nơi dùng của ý, dữ kiện theo mốc, ghi chú.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-22; chủ dự án chốt 29/12 22:00. Đặc tả: 09 «Phân bổ và tách chương», 15 dòng «Tách chương có cảnh». TL sửa 30/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1530.md). TL sửa 31/12 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2330.md). TL sửa 31/12 theo [đối chiếu mục đích 4:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0413-menh-de.md). TL sửa 31/12 theo [đối chiếu mục đích 7:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0712-phien-ban.md). TL sửa 31/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0730.md). TL sửa 31/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1730.md). TL sửa 31/12 theo mô phỏng [#1664](https://github.com/nguyenvanhoang0/Lilikan/pull/1664). TL sửa 31/12 theo mô phỏng [#1671](https://github.com/nguyenvanhoang0/Lilikan/pull/1671). TL sửa 31/12 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2030.md). TL sửa 1/1 theo [đối chiếu mục đích 1/1 6:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0616-du-kien-theo-moc.md).

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N3), Hợp đồng · **Mô phỏng** #1671 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã gộp #1226) ([P-G36](P-G36-canh-giu-cho-theo-hai-dau.md) đã gộp #1462) ([P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md) đã gộp #1296); **Mở khóa** [P-F84](P-F84-chia-chuong-tai-con-tro.md)

## Mục lục đọc

**15 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A99`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 63–209 | 63–209 | 451 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/body.rs` | dòng 18–72 | 18–72 | 249 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 197–287 | 197–287 | 301 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 29–76 | 29–76 | 252 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/parts/splitting.rs` | dòng 1–75 | 1–75 | 287 |
| 6 | `crates/lilikan-core/src/contracts/profile_merge.rs` | dòng 1–177 | 1–177 | 965 |
| 7 | `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` | dòng 34–85 | 34–85 | 287 |
| 8 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 103–126 | 103–126 | 133 |
| 9 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 851–851 | 851–851 | 81 |
| 10 | `docs/hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md` | dòng 217–217 | 217–217 | 53 |
| 11 | `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql` | dòng 50–78 | 50–78 | 154 |
| 12 | `docs/phat-trien/sqlite/workspace/nen/0006_n1_ghi_chu_chuong.sql` | dòng 1–25 | 1–25 | 232 |
| 13 | `docs/phat-trien/sqlite/workspace/m03_rel/0003_direct_relations.sql` | dòng 1–25 | 1–25 | 174 |
| 14 | `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql` | dòng 100–115 | 100–115 | 102 |
| 15 | `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` | dòng 34–92 | 34–92 | 317 |

## Mục tiêu

Chương 14 dài 9.000 tiếng. Đặt con trỏ giữa bài, chia: Chương 14 giữ nửa đầu, nửa sau thành Chương 15 ngay sau nó, các Chương sau tăng một số. Cảnh, tên đã liên kết Wiki, ý đã gắn và ghi chú ở nửa sau đi theo chữ. Hoàn tác một lần là như cũ.

Nay phải tạo Chương mới, cắt, dán: mọi thứ gắn vào nửa sau thành «mất neo».

## Bất biến

1. **Không mất chữ.** Ghép nội dung hai Chương lại đúng bằng nội dung trước khi chia; mốc trước khi chia luôn mở lại được từ Lịch sử của Chương đầu.
2. Chương đầu giữ ID, Doc, tên, lịch sử, phiên bản, nhãn tiến độ. Chương sau có ID và Doc mới, cùng Quyển, cùng ngôn ngữ, tên trống, đứng ngay sau.
3. **Không neo nào thành `lost` vì lượt chia.** Neo nằm trọn một nửa thì ở nửa đó; neo vắt qua điểm chia theo Bảng ca.
4. Một giao dịch cho cả hai Doc, vị trí, neo và phần của mọi mô-đun; một mô-đun lỗi thì quay lui hết.
5. Hoàn tác chỉ khi cả hai Chương chưa bị sửa, dời hay gắn thêm gì từ lúc chia; khác đi thì `conflict.state`, không ghi. **Đổi tên** một trong hai Chương không tính là sửa.
6. Chia không tính là chữ gõ và không đổi Sản lượng.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu, có 3 cảnh, 20 liên kết tên, 5 ý, 4 ghi chú ở mỗi nửa | — | như Mục tiêu |
| 2 | Điểm chia giữa một đoạn | — | nửa trước giữ ID đoạn, nửa sau nhận ID mới; các đoạn khác giữ ID |
| 3 | Điểm chia đúng đầu một đoạn | — | đoạn đó sang Chương sau nguyên vẹn |
| 4 | Một cảnh vắt qua điểm chia | — | cảnh giữ ID, có hai phần ở hai Chương, mỗi phần theo hai đầu mút của [P-G36](P-G36-canh-giu-cho-theo-hai-dau.md) |
| 4b | Như ca 4 khi Timeline tắt; khi cảnh đang ở Lưu trữ | — | vẫn chia như ca 4 |
| 4c | Cảnh, tên hay ghi chú đã «Cần gắn lại» từ trước | — | ở lại Chương đầu, việc đang mở giữ nguyên; không chặn lượt chia; xem trước nêu số lượng |
| 5 | Liên kết tên, trích đoạn, ghi chú vắt qua điểm chia | — | ở Chương chứa **đầu** của nó, biên cuối rút về điểm chia; xem trước nêu số lượng |
| 6 | Dữ kiện theo mốc bắt đầu hay kết thúc ở cảnh, ở đoạn | — | đi theo cảnh, theo đoạn; mốc gắn cả Chương thì ở Chương đầu |
| 6b | Lượt, điểm bắt đầu, chỗ đóng của mệnh đề | — | gắn cảnh: đi theo cảnh; gắn cả Chương: ở Chương đầu, xem trước nêu «3 việc của mệnh đề gắn cả Chương 14 sẽ ở lại Chương 14» (MD-229) |
| 6c | **Quan hệ** có khoảng **kết thúc** ở Chương bị chia: «Cha Hạnh giữ Lá thư đến hết Chương 14» | — | biên cuối chuyển sang Chương sau, cùng giao dịch; Hoàn tác trả lại. Bậc và kỹ năng chỉ có chỗ bắt đầu, nên ở lại Chương đầu |
| 6d | **Dữ kiện theo mốc:** «khỏe» từ Chương 1, «gãy tay» từ Chương 14; chia Chương 14 (MD-333) | — | không dời biên nào: cuối của dữ kiện là lúc điều mới **bắt đầu**, khác quan hệ. Cả hai nửa đọc ra «gãy tay», không có «Cần đối chiếu» |
| 6g | Điều ghi «Chỉ trong Chương này» ở Chương bị chia ([P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md), [P-G48](P-G48-bac-va-ky-nang-chi-trong-chuong-nay.md)) | — | ở lại Chương đầu; xem trước nêu số lượng như ca 6b. Hai phiếu đó chưa gộp thì để bên gộp sau nối |
| 6e | Arc gắn cả Chương; góc nhìn, có mặt ghi cho cả Chương | — | cả hai Chương cùng có; Hoàn tác bỏ dòng mới; xem trước nêu một câu |
| 6f | Chỗ đã bỏ qua ở cột Kiểm tra, tên Wiki đã «để sau», ở nửa sau | — | «Chỗ này» đi theo đoạn, đoạn bị cắt đôi thì theo ID mới; «Cả Chương» và «để sau» chép cho cả hai Chương. Không gì đã bỏ qua hiện lại |
| 7 | Điểm chia ở đầu hoặc cuối bài; một nửa chỉ có đoạn trống | — | `input.invalid`, không ghi |
| 8 | Bản văn đã đổi từ lúc xem trước | — | `conflict.stale`, không ghi |
| 9 | Chương có bản dịch, có lần đăng, có phiên bản khác bản đang viết | — | tất cả ở lại Chương đầu; xem trước nêu; bản dịch vào Cần rà như khi bản gốc đổi |
| 10 | Chương trong Quyển, ngoài Quyển, ngoại truyện, Chương cuối Truyện | — | cùng chỗ, cùng loại, ngay sau Chương đầu |
| 11 | Ngắt sau khi ghi Doc mới; sau khi chuyển neo; giữa hai mô-đun | từng chỗ | như chưa chia |
| 12 | Gửi lại cùng `op_id` | — | trả đúng hai Chương đã có |
| 13 | Hoàn tác ngay; sau khi gõ thêm một chữ | — | như cũ, Chương mới không nằm lại ở Lưu trữ; `conflict.state` |
| 13b | Chia, đặt tên Chương mới «Bến vắng» (việc app mời làm), rồi Hoàn tác; đổi tên Chương đầu rồi Hoàn tác | — | một Chương như cũ, Chương mới đi cùng tên của nó; Chương đầu giữ tên mới |
| 14 | Mô-đun đang tắt | — | dữ liệu của nó vẫn được chuyển, để bật lại không mất neo |
| 15 | Sao lưu, phục hồi, nhập gói sau khi chia | — | hai Chương và neo khớp |
| 16 | Chương 50.000 tiếng, 500 neo | — | dưới 1 giây trên máy đo |
| 17 | Khôi phục một mốc trước lúc chia (MD-246) | — | được, không chặn; mốc tạo lúc chia mang nhãn «Trước khi chia», và lệnh đọc mốc trả được «mốc này có trước lượt chia với Chương 15» để hộp Khôi phục nói trước rằng nửa sau sẽ có ở hai Chương |
| 17b | Như ca 17 sau khi đã Hoàn tác lượt chia; khi Chương 15 đã đổi số; khi Chương 15 ở Lưu trữ hoặc đã mất | — | Hoàn tác gỡ nhãn trong cùng giao dịch; màn lấy số Chương lúc mở hộp; «phần nay nằm ở một Chương trong Lưu trữ»; không trả nhãn |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`, `n3_editor/`, `n4_versions/` (tạo mốc, đọc nhãn mốc), `n1_vault/` (`chapter_notes` và gói), `crates/lilikan-core/src/contracts/` (một điểm nối mới), phần nhận của `m01_idea`, `m02_wiki`, `m03_rel`, `m04_tl`, `m06_prop`, `m07_facts`, `m10_tr` và bộ thử; `src-tauri/src/library.rs`, `version.rs`, `module_hooks.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh và mô tả `ver_list`, phiếu cho phép); một migration nền; `app/src/lib/bridge/` (cầu mẫu); tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Bảng giữ neo** (đã đối chiếu DDL): N1 `chapter_notes`; N3 `relation_evidence`, `doc_notes` (không có số lần gắn); M1 `idea_uses`, `idea_use_milestones`; M2 `wiki_text_links`, `wiki_citations`, `wiki_adoptions` (cột `source_anchor_id`); M4 `tl_scene_parts`, `tl_mentions`, `tl_anchor_issues`; ngoài neo còn các bảng ghi theo Chương hay tài liệu: `tl_arc_members`, `check_dismissals` (N3), `wiki_suggestion_marks` (M2); M7 `moc_fact_states`, `moc_relation_states`, `moc_knowledge`, `moc_reveals`. N4 `branch_meta` (`fork_anchor_id`, điểm rẽ nhánh; nhánh ngoài miền nhưng neo vẫn phải chuyển đúng). M3, M6 chỉ giữ Chương và cảnh.
- **M10** `tr_alignment_members`: bản dịch ở lại Chương đầu, neo cũ giữ nguyên, vào Cần rà (ca 9); không chuyển sang Chương sau. Neo đó thuộc mốc trước khi chia, không tính là mất chỗ (Bất biến 3).
- **Ca 17:** `doc_pins.reason_code` có `CHECK IN`: cùng migration dựng lại bảng, bỏ `CHECK`, thêm mã `before_split` (`reason_part` là `n4`), ID Chương sau nằm ở `reason_ref` sẵn có; `ver_list` trả hai điều này.
- **Neo không đổi Doc được:** `anchor_revisions` khóa theo (`anchor_id`, `doc_id`). Vì vậy tạo neo **mới** ở Doc sau cho từng neo thuộc nửa sau, N3 trả bảng «neo cũ, lần gắn cũ → neo mới, lần gắn mới», rồi mỗi phần chủ đổi tham chiếu của mình qua điểm nối, theo khuôn `ProfileMergeHook`. Neo cũ giữ lịch sử, không ai trỏ tới nữa thì không tính là mất.
- Ba lệnh `lib_chapter_split_preview`, `lib_chapter_split`, `lib_chapter_split_undo`: xem trước (chỉ đọc, trả số chữ hai nửa, số mục đi theo, số Chương đổi số, các mục vắt qua điểm chia), chia, hoàn tác. Lệnh chia nhận Doc, `expected_rev`, đoạn và offset, `op_id`.
- `structure_ops.op_kind` đang có `CHECK IN`: migration dựng lại bảng, bỏ `CHECK` thay vì thêm mã vào.
- Vị trí Chương sau: khóa ngay sau Chương đầu, dùng chung cách tính khóa của [P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md). Báo mạch kể đổi qua điểm nối của [P-A84](P-A84-diem-noi-chung-cua-lenh.md).
- Khung đang giữ quyền sửa Doc: lưu xong rồi mới chia; khóa quyền sửa giữ tới khi commit xong, như lượt dời bản thảo.
- M4 cần một đường chia riêng: `parts/splitting.rs` sẵn có từ chối khi Timeline tắt, cảnh ở Lưu trữ hay đang cần gắn lại, và đặt cả hai phần vào cùng một bản văn.
- Viết phần **chuyển neo sang Doc khác** thành hàm dùng chung ngay từ đầu, đích là một Doc bất kỳ của Truyện, không chỉ Doc mới. Hàm nhận **bảng đoạn cũ sang đoạn mới kèm độ lệch ký tự**, không giả định ID đoạn giữ nguyên; một ca lõi có Doc đích đã có chữ, có neo và trùng một ID đoạn: [P-G45](P-G45-chuyen-doan-sang-chuong-khac.md) (chuyển đoạn đã chọn sang Chương khác) dùng lại.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương.
- **Ngoài miền:** gộp hai Chương; chia làm ba trở lên một lượt; chia bản thảo; tự chia cảnh thành hai cảnh; nhánh.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca, đúng các chỗ ngắt; ca 1, 4, 5, 13 đọc lại từng bảng, không chỉ đọc màn.
- [x] Ca 1 chạy qua IPC thật.
- [x] Bộ thử neo, dời Chương, gói sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1823 đã duyệt Đạt.

## Không làm

Màn ([P-F84](P-F84-chia-chuong-tai-con-tro.md)).

## Bàn giao

- **Đã đọc** 15/15. Ngoài mục lục, vì phải nối vào: `n3_editor/mod.rs`, `anchor/scan.rs`, `check_dismissals.rs`, `n4_versions/`, `n2_library/` (`chapter`, `draft_moves`, `narrative`), `m04_tl/parts.rs`, `module_hooks.rs`, `writing-checks/checks.ts`.
- **Làm được:** ba lệnh `lib_chapter_split_preview`, `lib_chapter_split`, `lib_chapter_split_undo`; `ver_list` trả `before_splits`. Migration `0021_n2_chia_chuong.sql` bỏ `CHECK` của `op_kind`, `reason_code`.
- **Cách giữ neo:** N3 tạo neo mới ở Doc sau; neo cũ giữ lịch sử, bỏ lần gắn hiện hành, nên lượt lưu sau không dò. Mỗi phần tự đổi bảng của mình qua `contracts/text_move.rs` và trả nhật ký.
- **Hoàn tác:** ngay sau khi chia, lõi ghi dấu của mọi hàng có khóa ngoại tới hai Chương, hai Doc, neo, mốc; dấu khác thì `conflict.state`. Bảng thêm sau này tự được xét.
- **Cho P-G45:** `anchor::plan_transfer` và `transfer` nhận bảng đoạn cũ sang đoạn mới kèm độ lệch. Chuyển giữa bài thì neo **sau** vùng chuyển trong cùng đoạn còn phải dò lại.
- **Cho P-F84:** lưu xong rồi mới gọi; khung phải mở lại Doc. Chia tiếp Chương đầu rồi hoàn tác lượt đó thì lượt chia trước không hoàn tác được nữa. Ghi chung một dòng «Ghi chú, ý gắn cả Chương ở lại Chương đầu» (TL 1/1). Cầu mẫu trả số mục đi theo bằng 0.
- **Vòng 1:** điều bỏ qua ở câu dài, đoạn dài, mở đầu lặp mang ID đoạn **trong khóa** (`checks.ts`) nên đi theo khóa; hai điều thành một ở Chương sau thì giữ một dòng, hoàn tác trả đủ hai. Hai ca `dismissals_…` ở `rows.rs` đỏ trên mã cũ. Đổi dạng khóa ở `checks.ts` thì đổi cả `split_key`.
- **Chỉ chia bản chính** (Quyết định TL 1/1): bản dịch, phần ghép, bản thảo trả `input.invalid` ở `doc_id`; ca đỏ trên mã cũ.
- **Ngoài phạm vi:** một dòng ở `features/versions/sample.ts`, `versions-last-day.json` (`VerListRes` thêm trường bắt buộc) và `quy-uoc-ma.md`.
- **Tiêu hao:** 2 phiên; % hạn mức và ngữ cảnh không đọc được từ trong phiên.

### Câu hỏi cho TL

1. Hai câu dài trùng khóa trong **cùng một đoạn** được đánh `#2`. Chia giữa đoạn đó mà tác giả chỉ bỏ qua câu thứ hai thì số thứ tự đổi, điều ấy có thể báo lại. Mã giữ nguyên `#2`; có cần sửa không?

**Đóng phiếu (TL, 2/1):** PR #1823 đã gộp vào `main` qua PR ghép #1935. Chia Chương ở lõi: cảnh, tên, quan hệ đi theo nửa chữ của nó.
