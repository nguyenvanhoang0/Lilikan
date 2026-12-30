# P-K08 · Bài viết của mục Wiki đi qua sao lưu, nhập gói, sao chép; lệnh cho màn

- **Tạo lúc** 2026-12-29 04:45 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói, trang soạn hồ sơ.
- **Bản sửa của** Không có. Viết theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 1 (TL 29/12). **Bản đầu**: TL kiểm lại số dòng và tên hàm trước khi chuyển `san_sang`. TL sửa theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 1, 5. TL viết lại theo mô phỏng [#1076](https://github.com/nguyenvanhoang0/Lilikan/pull/1076): phần gộp tách sang [P-K09](P-K09-gop-ho-so-co-bai-viet.md). Nhật ký viết chuyển sang [P-C32](P-C32-nhat-ky-viet-o-ho-so-wiki.md) (chủ dự án chốt 29/12 07:07). Vòng 2 [#1087](https://github.com/nguyenvanhoang0/Lilikan/pull/1087): TL chốt nốt. TL sửa 29/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0830.md), mục 4. Theo cách mới của [P-K11](P-K11-sao-chep-rieng-y-co-noi-dung.md) (mô phỏng [#1135](https://github.com/nguyenvanhoang0/Lilikan/pull/1135), TL 29/12).

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N10) · **Mô phỏng** #1087 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) đã gộp #1082) ([P-K07](P-K07-bai-viet-cua-muc-wiki.md) đã gộp #1113) ([P-K11](P-K11-sao-chep-rieng-y-co-noi-dung.md) đã gộp #1195) ([P-C32](P-C32-nhat-ky-viet-o-ho-so-wiki.md) đã gộp #1236) ([P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) đã gộp #1184); **Mở khóa** [P-E53](P-E53-viet-bai-o-muc-ho-so.md), [P-K09](P-K09-gop-ho-so-co-bai-viet.md), [P-F16](P-F16-ho-so-dung-chung-vao-truyen.md)

## Mục lục đọc

**9 mục · khoảng 3.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K08`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-K07-bai-viet-cua-muc-wiki.md` | dòng 34–83 | 34–83 | 1.149 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/package.rs` | dòng 22–82 | 22–82 | 248 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 141–258 | 141–258 | 339 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 387–516 | 387–516 | 502 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/copy.rs` | dòng 58–177 | 58–177 | 426 |
| 6 | `docs/phieu/P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md` | dòng 78–111 | 78–111 | 939 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 281–293 | 281–293 | 47 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 219–291 | 219–291 | 200 |
| 9 | `crates/lilikan-core/src/modules/m01_idea/copy.rs` | dòng 80–112 | 80–112 | 97 |

## Mục tiêu

Hồ sơ Ông Sáu có bài 300 và 500 tiếng ở hai mục. Phục hồi vào kho trống, Sao chép cả Truyện, sao chép riêng hồ sơ: bản nào cũng đủ 800 tiếng. Cửa sổ thật tạo bài cho mục Tổng quan, gõ, đóng app, mở lại còn đủ.

## Bất biến

1. Phục hồi vào kho trống rồi chụp lại ra gói giống từng byte ở phần hồ sơ và bài.
2. Sao chép cả Truyện, sao chép một hồ sơ, và **chọn Sao chép riêng một hồ sơ lúc nhập gói**: bài của bản sao là Doc mới; sửa bản sao không đổi bản gốc.
3. **Nhập gói:** hồ sơ quyết định mục trỏ bài nào, chữ trong bài theo quyết định của chính Doc, đúng như ca 17 của [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md).
4. **Không bài nào của máy mất chỗ trỏ.** Hai máy cùng tạo bài cho một mục thì có hai Doc khác ID.
   - **Giữ** hồ sơ: mục vẫn trỏ bài của máy. N1 ghi mọi Doc mới ở lô đầu nên bài của gói vẫn vào kho; nó không hiện ở đâu và chữ còn nguyên trong gói. Ghi vào Còn mở.
   - **Lấy** hồ sơ mà bài ở máy sẽ mất chỗ trỏ: xem trước không cho, kèm lý do; nhập thẳng thì `conflict.state` **trước lô đầu**, theo phép kiểm của P-M88. Tác giả còn đường Giữ.
5. **Chữ gõ ở hồ sơ không lẫn vào sản lượng** của Truyện, của Bản thảo độc lập hay Mục tiêu viết. [P-C32](P-C32-nhat-ky-viet-o-ho-so-wiki.md) đã ghi phần này riêng; phiếu này chỉ kiểm qua cửa sổ thật.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Gói cũ không có bài của mục (hồi quy, xanh sẵn) | nhập như trước |
| 3 | Lấy hồ sơ, Giữ Doc của bài; rồi ngược lại | thân hồ sơ theo gói, chữ theo máy; ngược lại |
| 4 | Hai máy tạo bài cho cùng mục, hai Doc khác ID; Giữ; Lấy | mục vẫn là bài của máy, bài của gói không hiện ở đâu; xem trước không cho Lấy, nhập thẳng thì `conflict.state`, kho không đổi một byte |
| 5 | Mục chỉ gói có bài, máy có mục chưa viết; Lấy | bài vào, mục trỏ đúng |
| 6 | Hồ sơ Dùng chung ở gói một Truyện | theo luật hồ sơ Dùng chung sẵn có, đủ bài |
| 7 | Mục đang ẩn có bài | bài vẫn đi theo |
| 8 | Gõ 1.000 tiếng ở hồ sơ của Truyện và ở hồ sơ Dùng chung, ngay sau khi rời Chương 12 | sản lượng, phút của Truyện, của Chương 12 và của Bản thảo độc lập không đổi; phần Wiki có 1.000 tiếng mỗi nơi |
| 9 | Sao chép một hồ sơ có bài vào Truyện, từ Thư viện và từ Truyện khác | bài mới, đủ chữ |
| 10 | Tạo bài qua IPC: hai lần cùng `op_id`; hồ sơ Dùng chung; kho chỉ đọc | cùng Doc; ngữ cảnh Thư viện; `vault.read_only` |
| 11 | Kho đã có Ông Sáu, bài ở máy **khác chữ** bài trong gói; nhập gói, chọn Sao chép riêng Ông Sáu; ngắt giữa chừng rồi chạy tiếp | hai hồ sơ, bốn bài riêng; bản sao theo chữ của gói, bản gốc theo máy; sửa bản sao không đổi bản gốc |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` gồm codec, `copy.rs`, `commands` và bộ thử; `src-tauri/src/wiki.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng tên ở Hợp đồng, phiếu cho phép), tệp sinh. Không sửa N1.

[P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) cũng sửa `m02_wiki/package/`: không làm song song.

## Hợp đồng

- Codec theo khuôn nội dung ý tưởng (`m01_idea/package.rs`), nhưng con trỏ nằm trong mảng: `sections[].body_doc_id` là tham chiếu Doc. Thêm vào `document_ids`, câu đọc mục, câu chèn mục, phép so và hậu kiểm.
- Sao chép riêng một hồ sơ lúc nhập: codec khai mọi `sections[].body_doc_id` bằng hàm của P-K11, N1 chép các Doc đó cùng lượt và cấp ID cố định. Không khai thì hai hồ sơ trỏ chung một Doc và vướng chỉ mục duy nhất. `m01_idea/copy.rs` chỉ là khuôn cho lệnh sao chép một hồ sơ, không dùng khi nhập gói.
- Thêm lý do «bài ở máy sẽ mất chỗ trỏ» vào phép lấy được hay không của [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md).
- Bỏ hai chỗ từ chối của P-K07: sao lưu, sao chép một hồ sơ. Chỗ từ chối **gộp** giữ tới [P-K09](P-K09-gop-ho-so-co-bai-viet.md).
- Lệnh `wiki_section_body_create` (mutation, `op_id`). Lệnh đó và lệnh đọc hồ sơ sẵn có trả đích mở được ngay, từng mục: `body { context_id, doc_id }`, trống khi chưa viết. Hồ sơ Dùng chung dùng ngữ cảnh Thư viện, không phải ngữ cảnh Truyện đang mở.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 2.000 hồ sơ, 5.000 bài.
- **Ngoài miền:** gói từ bản app mới hơn; trộn hai bài; gộp hồ sơ có bài.

## Tiến độ

- [x] Kế hoạch (không nộp riêng, lam-tu-dong.md mục 4 điều 5)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa (ca 2, 8 là hồi quy, xanh sẵn).
- [x] Bộ thử sao lưu, nhập gói sẵn có đạt, không sửa kỳ vọng, trừ hai ca kiểm chỗ từ chối mà phiếu này bỏ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1314 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc** 9/9 mục phiếu, 12/12 mục `bat-dau`, 1/1 mục `ma-rust`, báo cáo mô phỏng #1087. Đọc thêm: phần còn lại của `m02_wiki/package/` (chỗ sửa), `n1_vault/package/codecs.rs` (`owned_documents`), `n3_editor/body.rs`.
- **Đã xong**
  - Gói mang `sections[].body_doc_id` và Doc của mọi bài, kể cả mục đang ẩn. Mục chưa viết thì trường này vắng, nên gói của hồ sơ chưa có bài không đổi.
  - Sao chép cả Truyện, Sao chép riêng một hồ sơ lúc nhập, lệnh sao chép một hồ sơ: bản sao có Doc riêng.
  - Lấy hồ sơ mà mục ở máy đang trỏ bài khác: xem trước không cho, khóa lý do `body_unlinked`; nhập thẳng thì `conflict.state` trước lô đầu.
  - Lệnh `wiki_section_body_create` trả `body { context_id, doc_id }`; `wiki_profile_get` trả `body` ở từng mục, vắng khi chưa viết.
  - Bỏ chỗ từ chối ở sao lưu và sao chép; gộp vẫn từ chối tới P-K09. `create_section_body` nay trả `DocTarget`.
- **Bộ thử** `package_tests/bodies.rs`, `package_tests/incoming/bodies.rs`, `tests/section_body.rs`, `src-tauri/src/tests/wiki/bodies.rs`, `tests/activity/wiki.rs`. Bảng ca và kết quả trên mã cũ ở thân PR.
- **Bộ thử cũ đổi kỳ vọng** Hai ca của P-K07 kiểm đúng chỗ từ chối mà phiếu này bỏ (sao lưu, sao chép).
- **«Cửa sổ thật»** kiểm qua IPC trên kho thật với webview giả của bộ thử Tauri, chưa bấm tay trên Windows.
- **Kiểm** `cargo fmt`, `clippy -D warnings`, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `tools/check_*.py`, `pnpm check`, `lint`, `format:check` đạt. `cargo test --workspace`: 4.146 đạt, 18 bỏ qua, 3 đỏ (`p_c13_…` về chỉ mục chỉ đọc, do chạy bằng root; chạy bằng người dùng thường thì đạt). Chưa chạy trên Windows, chờ CI.
- **Còn mở**
  - Giữ hồ sơ thì bài của gói nằm lại trong kho, không hiện ở đâu (Bất biến 4).
  - Lấy hồ sơ mà **Sao chép riêng Doc** của bài: bị từ chối ở lô mô-đun, sau khi lô lõi đã ghi; bài ở máy còn nguyên. Chỉ N1 thấy mọi quyết định cùng lúc nên thuộc [P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md). Chỉ Sao chép Doc đó mà không chọn gì cho hồ sơ thì cả lượt bị từ chối, kho không đổi.
  - [P-E28](P-E28-noi-man-nhap-goi.md) cần câu dịch cho `body_unlinked`.
- **Tiêu hao** 1 phiên; không có số đo hạn mức.

**Câu hỏi cho TL**

1. Gói có mục **chưa viết**, máy đã có bài ở mục đó, chọn Lấy: phiếu không nêu. Đã chọn cho Lấy và giữ bài ở máy, xem trước không báo khác vì riêng điều đó, vì app không có thao tác gỡ bài và đây là hành vi sẵn có. Giữ vậy được không?
2. Khóa lý do `body_unlinked` do phiếu này đặt, cạnh `merge_state`, `in_use`. Giữ tên này không?

**Đóng phiếu (TL, 30/12):** PR #1314 đã gộp vào `main` qua PR ghép #1368. TL trả lời: (1) giữ; (2) giữ tên. Mục Nên sửa giao [P-E28](P-E28-noi-man-nhap-goi.md).
