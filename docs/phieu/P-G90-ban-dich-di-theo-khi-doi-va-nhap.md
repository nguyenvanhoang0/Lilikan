# P-G90 · Bản dịch đi theo khi đưa nháp vào Truyện, và là một mục riêng khi nhập gói (lõi)

- **Tạo lúc** 2027-01-01 11:35 (UTC+07:00)
- **Ảnh hưởng đến** bản dịch, dời bản thảo, nhập gói.
- **Bản sửa của** Không có. [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1030.md), mục 1, 2. Ca 12, 13 từ [kiểm định mã nguồn 1/1 11:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/1148.md). TL sửa 1/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1230.md). TL sửa 1/1 theo mô phỏng [#1846](https://github.com/nguyenvanhoang0/Lilikan/pull/1846). TL sửa 1/1 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2030.md).

- **Làn** D · **Bước** Đợt 3 (nối màn) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N7) · **Mô phỏng** #1846 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-G75](P-G75-nhap-co-y-tuong-vao-truyen-duoc.md) đã gộp #1752) ([P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md) đã gộp #1652) ([P-G25](P-G25-ban-dich-thuoc-chuong.md) đã gộp #1726); **Mở khóa** [P-F58](P-F58-noi-mo-va-tao-ban-dich.md)

## Mục lục đọc

**12 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G90`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/draft_move.rs` | dòng 1–140 | 1–140 | 537 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/draft_moves.rs` | dòng 90–140 | 90–140 | 270 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/draft_moves.rs` | dòng 1–120 | 1–120 | 445 |
| 4 | `crates/lilikan-core/src/contracts/doc_references.rs` | dòng 1–80 | 1–80 | 325 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 1000–1040 | 1000–1040 | 149 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 1225–1290 | 1225–1290 | 240 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/metadata.rs` | dòng 1–120 | 1–120 | 580 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/draft_moves.rs` | dòng 1–89 | 1–89 | 351 |
| 9 | `crates/lilikan-core/src/foundation/n2_library/draft_moves.rs` | dòng 209–280 | 209–280 | 306 |
| 10 | `crates/lilikan-core/src/contracts/doc_references.rs` | dòng 75–121 | 75–121 | 204 |
| 11 | `crates/lilikan-core/src/modules/m10_tr/codec.rs` | dòng 606–665 | 606–665 | 154 |
| 12 | `crates/lilikan-core/src/modules/m01_idea/package/storage.rs` | dòng 321–350 | 321–350 | 105 |

## Mục tiêu

Nháp «Cầu Bến Gió» còn ở Thư viện đã có bản tiếng Anh. Đưa nháp vào Truyện: bản tiếng Anh đi cùng, một Hoàn tác đưa cả hai về. Nay app từ chối vì «còn dữ liệu» của phần Dịch, kể cả khi đã bỏ đánh dấu.

Sửa bản tiếng Việt ở máy nhà, dịch tiếng Anh ở máy xách tay, rồi nhập gói: giữ bản Việt ở nhà và nhận bản Anh trong gói. Nay cả Chương là một mục, chọn bên nào cũng mất một phần.

## Bất biến

1. Bản dịch luôn ở cùng nơi với bản gốc của nó; không có lúc nào hai bản ở hai nơi.
2. Dời là một giao dịch, một Hoàn tác, gồm cả bản gốc lẫn mọi bản dịch, kèm nguồn và dấu đã rà.
3. Nhận hay giữ một bản dịch không đổi chữ của bản gốc, và ngược lại.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca đầu ở Mục tiêu; Hoàn tác | giữa lượt ghi | như Mục tiêu; hoặc không có gì |
| 2 | Dời riêng bản dịch | — | từ chối `conflict.state`, `reason_key` là `translation`, để màn nói «Dời bản gốc thì bản dịch đi theo» |
| 1b | Chọn cả bản gốc lẫn bản dịch của nó trong một lượt | — | bản dịch coi như đi cùng; không từ chối |
| 1c | Bản dịch đang mở để viết ở khung bên cạnh, hoặc còn bản cứu | — | từ chối cả lượt với lý do của chính bản dịch, như bản gốc |
| 1d | Ý tưởng đang gắn vào bản dịch | — | đi theo, như ý gắn vào bản gốc; Hoàn tác đưa về đủ |
| 3 | Bản gốc có hai bản dịch, một bản đang ở Lưu trữ | — | đi cả hai; bản ở Lưu trữ vẫn ở Lưu trữ |
| 4 | Liên kết đã bỏ đánh dấu, hoặc nguồn là tệp ngoài | — | không chặn |
| 5 | Dời nhiều nháp một lượt, có nháp kèm bản dịch | — | trần số nháp tính theo bản gốc; kết quả nêu số bản dịch đi cùng (`translations_moved`) |
| 5b | Nháp đã ở Truyện: dời từ Quyển 1 sang Quyển 2, ra ngoài Quyển; Hoàn tác | — | bản dịch đi cùng |
| 5c | Lưu trữ nháp gốc rồi lấy lại | — | bản dịch đi cùng, như P-G25 chốt cho Chương |
| 6 | Bản dịch lưu trữ khi bản gốc còn là nháp; bản gốc thành Chương; lấy bản dịch lại | — | theo vào Chương, như bản đang dùng (việc P-G25 để lại) |
| 7 | Nhập gói, ca thứ hai ở Mục tiêu | — | hai mục «Chương 12», «Chương 12 · Tiếng Anh», mỗi mục một lựa chọn |
| 7b | Ở máy xách tay sửa một câu tiếng Việt **rồi** mới dịch; ở nhà Giữ bản Việt, Nhận bản Anh | giữa lượt ghi | bản Anh vào kho, trỏ đúng mốc nó dịch từ đó; bản Việt đang viết không đổi; «Xem chỗ đã đổi» của [P-F59](P-F59-noi-ra-ban-dich.md) so được |
| 7c | Như 7b mà Nhận cả hai | — | như trên; không lỗi, không hai mốc trùng nội dung |
| 7d | Nhận bản dịch tiếng Anh chỉ sửa ở máy kia | — | nếu [P-G94](P-G94-nhap-goi-biet-ben-nao-moi-hon.md) đã gộp: chọn sẵn «Nhận từ gói» như Chương (ca 3f của phiếu đó) |
| 8 | Gói đánh dấu «Windmill Bridge» là bản dịch của Chương 12, ở nhà vẫn là bản thảo | — | Chương 12 không bị khóa; mục «Windmill Bridge» nhận được cả vai lẫn chỗ, hoặc giữ là bản thảo |
| 9 | Ngược lại: ở nhà là bản dịch, gói là bản thảo | — | giữ vai ở kho, chữ vẫn nhận được |
| 10 | Bản dịch trong gói trỏ bản gốc mà kho không có, hay tác giả bỏ qua | — | vào thành bản thảo chưa có nguồn, nêu tên ở kết quả (`unsourced_translations` của `ImportResult`); không lỗi cả lượt |
| 11 | Gói cũ; gửi lại cùng `op_id`; Sao chép Truyện | — | như nay; một kết quả; đủ vai và liên kết |
| 12 | Xuất gói, đưa nháp có mười ý vào Truyện, nhập lại gói cũ; chiều ngược lại | — | ý không bị báo khác nội dung; chọn «Nhận» thì nơi dùng vẫn ở Truyện. Nay `m01_idea/package/` ghi đè ngữ cảnh về Thư viện, nơi dùng mất lối mở bài |
| 13 | Chương chỉ bị dời chỗ, có bản dịch y hệt ở hai bên | — | xem trước và lượt ghi cho **cùng** kết luận, đọc chung một kết quả ở `ItemMetadata`; nay hai nơi tự tính |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`, `crates/lilikan-core/src/foundation/n1_vault/import/`, `crates/lilikan-core/src/modules/m10_tr/`, `crates/lilikan-core/src/modules/m01_idea/` (phần gói, ca 12), `contracts/doc_references.rs` và bộ thử; `src-tauri/src/` (chỗ truyền điểm nối); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả, trường mới của kết quả), phiếu cho phép; `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Không migration, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Ca 1 đến 5: điểm nối `DraftMoveHook` của P-G75 chỉ chuyển dữ liệu của **một** bài mà N2 đã dời, không thêm được bài khác vào lượt. Thêm ở điểm nối một hàm **chỉ đọc** trả «các bài phải đi cùng»; N2 mở rộng danh sách **trước** khi kiểm quyền sửa, bản cứu và ghi lịch sử. M10 đăng ký hàm đó. Liên kết đã gỡ không tính là dữ liệu đang dùng.
- **Mốc nguồn (ca 7b, 7c):** bản dịch nhớ nó dịch từ mốc nào của bản gốc. Nhận bản dịch thì nạp kèm đúng mốc đó vào **lịch sử** của bản gốc, không đổi bản đang viết; viết thành hàm chung trong `n1_vault/import/` (đã có `restore_blob`, `next_write_seq`) để [P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md) ca 7b dùng lại. Hàm đó ghi dấu «chỉ để tham chiếu» cho mốc vừa nạp, để phép so bên nào mới hơn của P-G94 bỏ qua nó. Nay lượt nhập không đưa mốc này vào kho nên `verify_references` của M10 trả `io.unreadable` khi chữ đã vào.
- **Với [P-G76](P-G76-kiem-cheo-luc-nhap-cho-menh-de-va-ban-dich.md):** nhận bản dịch khi bản gốc đang Giữ là hợp lệ.
- **Ca 4:** khi M10 đã đăng ký điểm nối, liên kết đã bỏ đánh dấu cũng phải đi theo bài, không để lại ngữ cảnh Thư viện.
- **Làm theo ba phần, mỗi phần một commit:** dời (ca 1 đến 6), nhập gói (ca 7 đến 11, 13), phần gói của Ý tưởng (ca 12).
- Ca 7 đến 10: bài có vai `translation` là một mục riêng ở bước so; khóa của nó không lan sang Chương, và ngược lại. Lý do khóa dùng mã sẵn có.
- Phần màn: câu ở ca 2 thuộc [P-F58](P-F58-noi-mo-va-tao-ban-dich.md); bảng mục trùng nay đã vẽ theo danh sách mục của lõi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương, 5 ngôn ngữ.
- **Ngoài miền:** nhập tệp dịch có sẵn vào Chương (câu 56 ở Kế hoạch đợt 5 và 6); trộn hai bản của cùng một tài liệu.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 1b, 4, 5b, 7, 7b, 7c, 8, 12 đỏ trước khi sửa.
- [x] Bộ thử của P-G75, P-G28, P-G25 đạt; đổi kỳ vọng chỉ ở ca coi bản dịch và Chương là một mục, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bất kỳ màn nào.

## Bàn giao

**Trạng thái:** đủ ba phần, đã sửa theo duyệt vòng 2, xin duyệt vòng 3. Đã đọc 12/12, mô phỏng #1846. Không có màn nào.

**Lấy main 2/1:** hai lượt đầu (sau #1949, #1988) chỉ xung đột ở tệp sinh `commands.ts`. Lượt ba (tới #2010) xung đột ở mã với P-A86, P-G46, P-E42 (`n1_vault/import/`, `src-tauri/src/library.rs`). Giữ đủ cả hai bên: biên nhận có cả `leftover_items` lẫn `unsourced_translations`; bản ghi được đổi mốc nguồn rồi đổi số lần gắn neo; `vault_archive` truyền cả `hide_turns` lẫn `DRAFT_MOVE`. Không đổi hành vi của bên nào.

**Sửa vòng 2:** câu ghi `doc_pins` ở `import/reference_revision.rs` chuyển sang `n4_versions::pin_revision`, gọi trong cùng giao dịch. Hành vi không đổi.

**Đã có**

- **Dời:** `DraftMoveHook` thêm `followers`, `leader`, `restored` (có sẵn cài đặt trống). N2 gom nhóm ở `draft_companions.rs`; M10 đăng ký `TranslationDraftMoves`. Lưu trữ, lấy lại Bản thảo cũng hỏi danh sách này (`vault_archive_with_hooks`, `vault_restore_with_hooks`).
- **Nhập gói:** mục bản dịch có `chapter_no` của Chương và `language_tag`, để màn ghi «Chương 12 · Tiếng Anh».
- **Mốc nguồn, cho P-F48 và P-G94:** `import/reference_revision.rs`, hàm `ensure`. Dấu «chỉ để tham chiếu» là hằng `REFERENCE_ONLY`: dòng `doc_pins` có `reason_code` `review`, `reason_part` `n1_reference`, `reason_ref` là ID mốc trong gói.
- Biên nhận và `ImportResult` có `unsourced_translations` (`doc_id`, `title`, `language_tag`).

**Cách hiểu đã chọn**

- Ca 7d chưa làm: P-G94 chưa gộp, bên gộp sau nối.
- Ca 7b: phiên bản của mốc chưa có ở kho thì mốc vào phiên bản đang viết, mang ID mới.
- Ca 10 áp dụng khi bản gốc không có trong kho. Tác giả bỏ qua mục bản gốc mà nó vẫn có ở kho thì bản dịch giữ nguồn, như ca 7b.
- Hoàn tác về Thư viện bị giữ (`in_use`) khi Truyện đã có bản dịch tạo sau lượt dời. Hoàn tác trong cùng Truyện thì bản mới đó về theo.
- Bỏ đánh dấu rồi dời riêng hai bài: không hoàn tác được việc bỏ đánh dấu tới khi chúng ở cùng nơi.
- Chương mới của gói có bài chính còn là bản thảo ở kho (P-C46): bản dịch đi theo lựa chọn của Chương.

**Đổi kỳ vọng:** `takes_the_link_and_marks_documents_of_the_same_language` (P-G28) chọn bản dịch thay vì Chương; `a_package_from_before_the_clear…` (P-G25) nay Nhận được (ca 8); `c05_moved_documents_stay_locked…`, `c06_takes_the_titles…` (P-G28, `tests/import_package/`) liệt kê bản dịch thành mục riêng.

**Ngoài Phạm vi sửa:** `n1_vault/package/codecs.rs` (một điểm nối chỉ đọc), `n4_versions/mod.rs` (hàm ghim mốc, sửa vòng 2), `n3_editor/relocation.rs` (gom phép kiểm bài đang bận).

**Kiểm:** bộ kiểm ở `AGENTS.md` đạt tại máy, chi tiết ở thân PR. Ba ca `n5_search … read_only_index…` cần chạy bằng người dùng thường: quyền root ghi được tệp chỉ đọc nên chúng đỏ, cả trên mã cũ.

**Câu hỏi cho TL**

1. Dấu tham chiếu dùng lại `reason_code` `review` có sẵn, vì phiếu không cho thêm mã. P-A99 vừa bỏ `CHECK` của cột này: có muốn mã riêng không?
2. Màn nhập hiện in tên mục là số Chương và tên bản dịch; bản dịch chưa đặt tên trông như chính Chương. P-F58 có nhận phần đọc `language_tag` không?
3. Từ duyệt vòng 1 (Đạt, một Nên sửa): `vault_archive_preview` chưa nêu số bản dịch đi cùng nháp vào Lưu trữ. Người duyệt đề xuất phiếu sau; TL có mở không?
4. `vault_file_import_discard` (P-G35, mới vào main) cất bản thảo ngoài Quyển mà không hỏi bản dịch. Có bản dịch rồi bỏ lượt nhập thì bản gốc vào Lưu trữ, bản dịch ở lại, trái Bất biến 1 (đọc mã thấy, chưa dựng ca, chưa sửa). Cất cả bản dịch, hay từ chối như khi Quyển có thêm mục khác?
