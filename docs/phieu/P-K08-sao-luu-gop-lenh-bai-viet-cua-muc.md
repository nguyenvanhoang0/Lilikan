# P-K08 · Bài viết của mục Wiki đi qua sao lưu, nhập gói, sao chép; lệnh cho màn

- **Tạo lúc** 2026-12-29 04:45 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói, trang soạn hồ sơ.
- **Bản sửa của** Không có. Viết theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 1 (TL 29/12). **Bản đầu**: TL kiểm lại số dòng và tên hàm trước khi chuyển `san_sang`. TL sửa theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 1, 5. TL viết lại theo mô phỏng [#1076](https://github.com/nguyenvanhoang0/Lilikan/pull/1076): phần gộp tách sang [P-K09](P-K09-gop-ho-so-co-bai-viet.md).

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N10) · **Mô phỏng** #1076 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K07](P-K07-bai-viet-cua-muc-wiki.md), [P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md), [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md); **Mở khóa** [P-E53](P-E53-viet-bai-o-muc-ho-so.md), [P-K09](P-K09-gop-ho-so-co-bai-viet.md)

## Mục lục đọc

**9 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K08`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-K07-bai-viet-cua-muc-wiki.md` | dòng 34–83 | 34–83 | 1.133 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/package.rs` | dòng 15–75 | 15–75 | 234 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 140–250 | 140–250 | 305 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 290–348 | 290–348 | 176 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/copy.rs` | dòng 57–175 | 57–175 | 419 |
| 6 | `src-tauri/src/journal.rs` | dòng 195–300 | 195–300 | 479 |
| 7 | `src-tauri/src/journal/worker.rs` | dòng 230–250 | 230–250 | 84 |
| 8 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 45–60 | 45–60 | 76 |
| 9 | `docs/phieu/P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md` | dòng 78–110 | 78–110 | 790 |

## Mục tiêu

Hồ sơ Ông Sáu có bài 300 và 500 tiếng ở hai mục. Phục hồi vào kho trống, Sao chép cả Truyện, sao chép riêng hồ sơ: bản nào cũng đủ 800 tiếng. Cửa sổ thật tạo bài cho mục Tổng quan, gõ, đóng app, mở lại còn đủ.

## Bất biến

1. Phục hồi vào kho trống rồi chụp lại ra gói giống từng byte ở phần hồ sơ và bài.
2. Sao chép cả Truyện, sao chép một hồ sơ: bài của bản sao là Doc mới; sửa bản sao không đổi bản gốc.
3. **Nhập gói:** hồ sơ quyết định mục trỏ bài nào, chữ trong bài theo quyết định của chính Doc, đúng như ca 17 của [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md).
4. **Không bài nào nằm trong kho mà không hồ sơ nào trỏ tới.** Hai máy cùng tạo bài cho một mục thì có hai Doc khác ID. Giữ hồ sơ: bài của gói không vào kho, xem trước nêu rõ. Lấy hồ sơ mà bài ở máy sẽ mất chỗ trỏ: `conflict.state` trước câu ghi đầu tiên, nêu hồ sơ và mục; tác giả còn đường Giữ.
5. **Chữ gõ ở hồ sơ không tính vào sản lượng** của Truyện, của Bản thảo độc lập hay Mục tiêu viết. Phút viết ở hồ sơ cũng không cộng vào Chương vừa rời: vẫn báo đổi Doc cho bộ ghi phiên, chỉ bỏ lô của Doc `body`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Gói cũ không có bài của mục (hồi quy, xanh sẵn) | nhập như trước |
| 3 | Lấy hồ sơ, Giữ Doc của bài; rồi ngược lại | thân hồ sơ theo gói, chữ theo máy; ngược lại |
| 4 | Hai máy tạo bài cho cùng mục, hai Doc khác ID; Giữ; Lấy | một bài của máy, không Doc mồ côi; `conflict.state`, kho không đổi |
| 5 | Mục chỉ gói có bài, máy có mục chưa viết; Lấy | bài vào, mục trỏ đúng |
| 6 | Hồ sơ Dùng chung ở gói một Truyện | theo luật hồ sơ Dùng chung sẵn có, đủ bài |
| 7 | Mục đang ẩn có bài | bài vẫn đi theo |
| 8 | Gõ 1.000 tiếng ở hồ sơ của Truyện và ở hồ sơ Dùng chung, ngay sau khi rời Chương 12 | sản lượng, phút của Truyện, của Chương 12 và của Bản thảo độc lập không đổi |
| 9 | Sao chép một hồ sơ có bài vào Truyện, từ Thư viện và từ Truyện khác | bài mới, đủ chữ |
| 10 | Tạo bài qua IPC: hai lần cùng `op_id`; hồ sơ Dùng chung; kho chỉ đọc | cùng Doc; ngữ cảnh Thư viện; `vault.read_only` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` gồm codec, `copy.rs`, `commands` và bộ thử; `n3_editor/mod.rs` chỉ để `DocScope` trả thêm loại Doc (phiếu cho phép); `src-tauri/src/wiki.rs`, `main.rs`, `journal.rs`, `journal/worker.rs` (chỉ Bất biến 5); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng tên ở Hợp đồng, phiếu cho phép), tệp sinh. Bất biến 4 cần sửa N1 thì dừng, nêu ở kế hoạch.

[P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) cũng sửa `m02_wiki/package/`: không làm song song.

## Hợp đồng

- Codec theo khuôn nội dung ý tưởng (`m01_idea/package.rs`), nhưng con trỏ nằm trong mảng: `sections[].body_doc_id` là tham chiếu Doc. Thêm vào `document_ids`, câu đọc mục, câu chèn mục, phép so và hậu kiểm.
- Bỏ hai chỗ từ chối của P-K07: sao lưu, sao chép một hồ sơ. Chỗ từ chối **gộp** giữ tới [P-K09](P-K09-gop-ho-so-co-bai-viet.md).
- Lệnh `wiki_section_body_create` (mutation, `op_id`). Lệnh đó và lệnh đọc hồ sơ sẵn có trả đích mở được ngay, từng mục: `body { context_id, doc_id }`, trống khi chưa viết. Hồ sơ Dùng chung dùng ngữ cảnh Thư viện, không phải ngữ cảnh Truyện đang mở.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 2.000 hồ sơ, 5.000 bài.
- **Ngoài miền:** gói từ bản app mới hơn; trộn hai bài; gộp hồ sơ có bài.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử sao lưu, nhập gói, nhật ký phiên viết sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
