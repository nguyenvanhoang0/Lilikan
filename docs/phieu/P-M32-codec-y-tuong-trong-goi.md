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

Dấu nguồn và tham chiếu Dùng chung ở lõi gói (P-A37), quyết định nhập của N1 (`import/apply.rs`), lệnh Tauri và giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước đầu, 5/5 mục tiếp tục, 4/4 mục phiếu và 1/1 mục Rust. Đọc thêm quyết định TL, codec giả trong `n1_vault/package/tests/mod.rs` để đối chiếu cách chọn đối tượng, các điểm chụp, đọc, nhập, dựng kho của N1 và điểm tạo ID M1/N3 để xác định biên lỗi. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7844887333)
- **Đã xong** Codec `m01_idea` v1 qua hai registry thử, giữ ID, Doc, thẻ và cấu hình tắt. Lượt dùng kéo ý Thư viện vào gói và được lọc theo ngữ cảnh đã chọn. Gói B đi qua đường nhập khi kho đã có X. X giữ mốc 7, xem trước nêu C, B vẫn trỏ X. Chưa chọn ghi `conflict.state`, chọn «Giữ bản kho» ghi `keep_local`. Phục hồi Toàn Thư viện dựng Workspace mới.
- **Kiểm** 16 ca codec đạt. Ca 8 đỏ vì mang lượt dùng C, ca 10 đỏ vì thiếu X. Ca 7, 9 và 11 là hồi quy xanh trên mã cũ. B1 vẫn đỏ khi chạy riêng. Clippy lõi và 957 ca gồm doctest đạt. Kiểm DDL, hợp đồng, các `check_*.py` và ba lệnh app đạt. Kiểm nhanh 4/6 do môi trường thiếu GLib/GObject cho Clippy và test toàn workspace.
- **Còn mở** B1 với Ý tưởng tạo qua M1 đang chờ xử lý tại N1. PR #394 giữ nháp và phiếu giữ `dang_lam`.
- **Tiêu hao** 3 phiên gồm kế hoạch, triển khai và cập nhật theo TL. Không có số đo hạn mức 5 giờ hoặc ngữ cảnh cao nhất.
- **Tự kiểm §4** Đã đọc các quyết định TL. Ca đỏ đo trực tiếp gói hoặc kết quả phục hồi. Chọn và lọc lượt dùng ngay tại ảnh chụp M1. Ca 7 đúng quyết định mới. B1 vẫn vướng trình kiểm ID của N1.

**Câu hỏi cho chủ dự án** Phiếu N1 nào sẽ xử lý B1? Ý tưởng tạo qua M1 và revision Doc đầu dùng chung `op_id`. Trình đọc từ chối `Duplicate ID` khi cả hai bản ghi vào cùng gói. Ca đối chứng với hai ID độc lập đã sao lưu và phục hồi đủ X, Doc và tham chiếu B→X.
