# P-M32 · Ý tưởng đi qua sao lưu và phục hồi: codec gói của M1

- **Tạo lúc** 2026-12-18 11:10 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu và nhập gói có Ý tưởng, [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md), [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md).
- **Bản sửa của** Không có. Tách từ Chặn B1 của PR #354 (P-A34) theo quyết định TL 18/12. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`.

- **Làn** D · **Bước** Đợt 3 (3a) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** linhLan22
- **Cần có trước** [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md); **Mở khóa** luồng Dùng chung của [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md) (cùng P-A37)

## Mục lục đọc

**4 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M32`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 25–80 | 25–80 | 257 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 280–302 | 280–302 | 82 |
| 3 | `docs/phieu/P-M13-nap-ho-so-wiki-tu-goi-v2.md` | Hợp đồng | 30–33 | 77 |
| 4 | `docs/phieu/P-M14-nap-ho-so-wiki-dong-so-co-san-va-bo-doc-chat.md` | Mục tiêu | 22–25 | 73 |

## Mục tiêu

Truyện B tham chiếu ý tưởng X của Thư viện thì sao lưu Truyện B công bố được gói kèm X và tham chiếu, phục hồi lấy lại đủ X và tham chiếu. Hiện gói chọn X (qua `scope_shared_refs`) nhưng M1 chưa có codec nên bộ kiểm báo «Missing module exchange record» và lượt sao lưu thất bại.

## Bất biến

1. M1 cung cấp `PackageCodec` tên `m01_idea`: chụp các ý tưởng được chọn do phạm vi sở hữu, tham chiếu Dùng chung hoặc lượt dùng trong phạm vi trỏ tới ý Thư viện. Với ý Thư viện, chỉ chụp lượt dùng có ngữ cảnh thuộc phạm vi gói, giữ thẻ Thư viện đã gắn và trả `body_doc_id` qua `document_ids`. Bỏ qua đối tượng `purged_stub` hoặc có `presence` khác `present`. Thiếu dữ liệu bắt buộc thì trả lỗi trong giao dịch đọc.
2. Nạp ý tưởng trong giao dịch dựng kho hoặc nhập của N1, giữ ID nguồn, không tự commit, kể cả khi tính năng Ý tưởng đang tắt (khuôn P-M13, P-M14). Dòng sổ `objects` có sẵn khớp loại và phạm vi thì dùng lại, khác thì `db.integrity` và rollback. Khi **nhập** gói Truyện B vào kho đã có X khác nội dung, xem trước nêu các Truyện dùng X. Chưa chọn thì giữ X và ghi `conflict.state`. Chọn «Giữ bản kho» thì ghi `keep_local` theo `[n1.package]` của P-A25.
3. `validate` từ chối bản ghi sai hợp đồng bằng `io.unreadable`; kiểm dữ liệu bắt buộc của gói vẫn fail-closed.
4. Không import mô-đun khác; N1 không import M1 (đăng ký codec ở nơi dựng registry).
5. Bản ghi Idea có `id` UUID và `kind`, mang đủ thẻ đã gắn và lượt dùng của nó. Có thể nạp từng bản ghi theo thứ tự bất kỳ trên đường nhập hiện hành. N1 nạp Doc nền trước, M1 kiểm đích và ngữ cảnh của lượt dùng khi `load`. [Quyết định TL về thứ tự nạp](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7862833794)

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Truyện B tham chiếu X (Thư viện) | sao lưu công bố gói có X; phục hồi có X và tham chiếu |
| 2 | Truyện có 3 ý tưởng riêng, thẻ, lượt dùng | phục hồi đủ, cùng ID |
| 3 | Ý tưởng tắt ở phạm vi | vẫn chụp và nạp |
| 4 | Bản ghi ý tưởng sai trường | `io.unreadable`, không ghi |
| 5 | Kho đích đã có dòng sổ của X cùng loại, phạm vi | dùng lại, không trùng |
| 6 | Dòng sổ cùng ID khác loại | `db.integrity`, rollback |
| 7 | Nhập (`vault_import`) gói Truyện B vào kho có X khác nội dung và Truyện C đang dùng X | xem trước nêu C, X giữ bản kho, B vẫn trỏ X. Chưa chọn ghi `conflict.state`, chọn «Giữ bản kho» ghi `keep_local` |
| 8 | X ở Thư viện có lượt dùng ở B và C | sao lưu B mang Doc, thẻ của X và lượt dùng của B |
| 9 | B tham chiếu X đã dọn hẳn hoặc không hiện diện | sao lưu B đạt, không có bản ghi Idea của X |
| 10 | B có lượt dùng của X ở Thư viện khi chưa có tham chiếu Dùng chung | gói mang X, Doc và lượt dùng. Phục hồi giữ dữ liệu, không tạo thêm tham chiếu |
| 11 | Sao lưu Toàn Thư viện rồi phục hồi | dựng Workspace mới, giữ X và lượt dùng ở cả B và C |
| 12 | Nhập gói vào kho khác. Bản ghi Idea có lượt dùng trỏ Doc của Idea còn lại đứng trước theo thứ tự JSON. Hai ý cùng gắn một thẻ | nạp đủ hai ý, Doc, lượt dùng và thẻ, cùng ID và revision |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` (codec, nạp, bộ thử). Đăng ký codec vào registry của adapter thuộc P-B24, P-B28; phiếu này kiểm bằng registry dựng trong bộ thử.

## Hợp đồng

Tên codec `m01_idea`, phiên bản codec 1. Không đổi lệnh, không migration.

## Điểm nối

- `P-A34` (#354, `10e6e15`) → `foundation/n2_library/shared_refs.rs` (`add_shared_ref`, `remove_shared_ref`, `list_shared_refs`, `list_using_scopes`), `foundation/n1_vault/provenance.rs` (`record_provenance`, `list_provenance`); gói đã chọn đối tượng được tham chiếu ở `n1_vault/package/snapshot.rs`, nạp lại ở `n2_library/rebuild_rows.rs`, `n1_vault/import/records.rs`.
- Khuôn chụp là codec giả trong `n1_vault/package/tests/mod.rs`. P-M32 triển khai codec chụp thật.
- Khuôn codec và nạp: `m02_wiki/restore.rs` (P-M13, P-M14), `n1_vault/package/codecs.rs` (`PackageCodec`, `CodecRegistry`).

## Quyết định của TL

Quyết định 18/12 giữ hành vi của P-A25 cho ca 7, chốt cách chọn lượt dùng theo ngữ cảnh và đường đưa ý Thư viện vào ảnh chụp theo lượt dùng. Nghiệm thu nhập vào kho có sẵn tách khỏi ca phục hồi Toàn Thư viện sang Workspace mới. [Bình luận của TL](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7844887333)

Quyết định 19/12 yêu cầu kiểm thứ tự nạp bằng đường `vault_import` thật trong lúc P-A42 chưa triển khai. PR #413 đã gộp phần mở phiếu P-A42. Codec M1 có bản ghi tự đủ và kiểm quan hệ với dữ liệu nền lúc nạp. [Bình luận của TL](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7862833794)

Chủ dự án giao lỗi định danh B1 cho một phiếu N1 riêng. Idea và revision Doc đầu có thể cùng UUID. N1 cần giữ hai định danh theo loại khi kiểm gói, phục hồi, nhập và sao chép nếu áp dụng. P-M32 vẫn nghiệm thu B1 sau khi N1 sửa. Khi đó bật lại ca tạo Ý tưởng qua M1 và so ID Idea, revision, nội dung Doc, tham chiếu B→X. PR #394 giữ nháp trong lúc chờ. [Quyết định về B1](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7863069559)

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Codec chụp, kiểm, nạp
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Các ca Bảng ca đạt. Ca hành vi mới đỏ trước khi sửa. Ghi riêng ca hồi quy đã xanh trên mã cũ.
- [ ] Ca B1 của PR #354 (Hà) chạy lại qua sao lưu và phục hồi thật: đạt.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Dấu nguồn và tham chiếu Dùng chung ở lõi gói (P-A37), điều phối nhập theo nhóm (P-A42), sửa định danh của B1 tại N1, quyết định nhập của N1, lệnh Tauri và giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước đầu, 5/5 mục tiếp tục, 4/4 mục phiếu và 1/1 mục Rust. Đọc thêm hai quyết định 19/12 trên PR, phạm vi P-A42 và điểm nối N1 trong `import/apply.rs`, `import/reconcile.rs` để xác nhận đường nhập từng bản ghi. Đối chiếu đích lượt dùng trong P-M17 và DDL M1 để chọn ca thuộc miền. [Thứ tự nạp](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7862833794) · [B1](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7863069559)
- **Đã xong** Codec `m01_idea` v1 qua hai registry thử, giữ ID, Doc, thẻ, lượt dùng và cấu hình tắt. Ca 7 nhập gói B, giữ X ở mốc 7, xem trước nêu C và giữ tham chiếu B→X. Biên nhận là `conflict.state` khi chưa chọn, `keep_local` khi chọn «Giữ bản kho». Ca 12 nhập vào kho khác, với bản ghi dùng Doc đứng trước bản ghi Idea còn lại, và kiểm đủ dữ liệu.
- **Kiểm** Ca 8 và 10 đỏ trước khi sửa. Ca 7, 9, 11 và 12 là hồi quy xanh trên mã trước khi sửa. Ca 12 dùng thẻ đầy đủ trong mỗi bản ghi và Doc do N1 nạp trước. Cả 17 ca codec, Clippy lõi và 958 ca lõi gồm doctest đạt. DDL, hợp đồng, `check_*.py` và ba lệnh app đạt. Kiểm nhanh 4/6 vì thiếu `gio-2.0` cho kiểm Rust toàn workspace.
- **Còn mở** B1 giữ ca tạo Ý tưởng thật, đã bổ sung đối chiếu ID và revision. Sau khi N1 sửa, bật lại ca và chạy trọn sao lưu–phục hồi. Phiếu giữ `dang_lam` và PR #394 giữ nháp.
- **Tiêu hao** 4 phiên gồm kế hoạch, triển khai và hai lượt cập nhật theo TL. Không có số đo hạn mức 5 giờ hoặc ngữ cảnh cao nhất.
- **Tự kiểm §4** Đã đọc các quyết định TL. Ca đỏ trước đây chạm gói hoặc phục hồi thật, còn ca thứ tự chạm `vault_import` ở kho khác. Kiểm quan hệ thực hiện ở loader M1. B1 còn phụ thuộc N1.

**Câu hỏi cho chủ dự án** Phiếu N1 xử lý `Duplicate ID` ở B1 chưa có mã để liên kết. P-A40 và P-A42 đã có phạm vi riêng.
