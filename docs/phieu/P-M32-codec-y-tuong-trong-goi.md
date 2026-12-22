# P-M32 · Ý tưởng đi qua sao lưu và phục hồi: codec gói của M1

- **Tạo lúc** 2026-12-18 11:10 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu và nhập gói có Ý tưởng, [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md), [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md).
- **Bản sửa của** Không có. Tách từ Chặn B1 của PR #354 (P-A34) theo quyết định TL 18/12. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`.

- **Làn** D · **Bước** Đợt 3 (3a) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md); **Mở khóa** luồng Dùng chung của [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md) (cùng P-A37)

## Mục lục đọc

**4 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M32`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 25–85 | 25–85 | 327 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 303–394 | 303–394 | 379 |
| 3 | `docs/phieu/P-M13-nap-ho-so-wiki-tu-goi-v2.md` | Hợp đồng | 30–33 | 77 |
| 4 | `docs/phieu/P-M14-nap-ho-so-wiki-dong-so-co-san-va-bo-doc-chat.md` | Mục tiêu | 22–25 | 73 |

## Mục tiêu

Truyện B tham chiếu ý tưởng X của Thư viện thì sao lưu Truyện B công bố được gói kèm X và tham chiếu, phục hồi lấy lại đủ X và tham chiếu. Trước khi có codec M1, gói chọn X qua `scope_shared_refs` nên bộ kiểm báo «Missing module exchange record» và lượt sao lưu thất bại.

## Bất biến

1. M1 cung cấp `PackageCodec` tên `m01_idea`: chụp các ý tưởng được chọn do phạm vi sở hữu, tham chiếu Dùng chung hoặc lượt dùng trong phạm vi trỏ tới ý Thư viện. Với ý Thư viện, chỉ chụp lượt dùng có ngữ cảnh thuộc phạm vi gói, giữ thẻ Thư viện đã gắn và trả `body_doc_id` qua `document_ids`. Lượt dùng còn gắn hoặc đã gỡ đều kéo theo ý Thư viện trong Lưu trữ; N1 giữ nhóm Lưu trữ của ý và Doc qua P-A54. Bỏ qua đối tượng `purged_stub` hoặc có `presence` khác `present`. Mang `lifecycle_code`, `idea_placements` và lịch sử lượt dùng gồm `detached_utc_ms`, `was_used`. Cột cũ `status_code` ghi `unused` khi nạp. Thiếu dữ liệu bắt buộc thì trả lỗi trong giao dịch đọc.
2. Nạp ý tưởng trong giao dịch dựng kho hoặc nhập của N1, giữ ID nguồn, không tự commit, kể cả khi tính năng Ý tưởng đang tắt (khuôn P-M13, P-M14). Dòng sổ `objects` hiện diện khớp loại và phạm vi thì dùng lại, khác thì `db.integrity` và rollback. Dòng cùng loại đang giữ chỗ `outside_package` đi qua đường nối lại của P-A44. Đích Doc ngoài gói của lượt dùng được N1 giữ chỗ cùng ID và loại để nối lại khi nhập Doc thật. Khi **nhập** gói Truyện B vào kho đã có X khác nội dung, xem trước nêu các Truyện dùng X. Chưa chọn thì giữ X và ghi `conflict.state`. Chọn «Giữ bản kho» thì ghi `keep_local` theo `[n1.package]` của P-A25.
3. `validate` từ chối bản ghi sai hợp đồng bằng `io.unreadable`; kiểm dữ liệu bắt buộc của gói vẫn fail-closed.
4. Không import mô-đun khác; N1 không import M1 (đăng ký codec ở nơi dựng registry).
5. Bản ghi Idea có `id` UUID và `kind`, mang đủ thẻ đã gắn và lượt dùng của nó. Có thể nạp từng bản ghi theo thứ tự bất kỳ trên đường nhập hiện hành. N1 nạp Doc nền trước, M1 kiểm đích và ngữ cảnh của lượt dùng khi `load`. Ngữ cảnh và Quyển của mỗi vị trí phải cùng thuộc phạm vi sở hữu Ý tưởng, sai thì `db.integrity` và rollback. [Quyết định TL về thứ tự nạp](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7862833794)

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
| 10 | B có lượt dùng của X ở Thư viện nhưng không có tham chiếu Dùng chung. X đang hoạt động hoặc đã Lưu trữ, lượt dùng có thể đã gỡ | gói mang X, Doc và lượt dùng. Giữ nhóm Lưu trữ khi phục hồi; bật `idea.quick` rồi khôi phục X được. Không tạo thêm tham chiếu |
| 11 | Sao lưu Toàn Thư viện rồi phục hồi | dựng Workspace mới, giữ X và lượt dùng ở cả B và C |
| 12 | Nhập gói vào kho khác. Bản ghi Idea có lượt dùng trỏ Doc của Idea còn lại đứng trước theo thứ tự JSON. Hai ý cùng gắn một thẻ | nạp đủ hai ý, Doc, lượt dùng và thẻ, cùng ID và revision |
| 13 | Ý «Để sau», đặt ở Quyển 2, lượt từng dùng đã gỡ. Thử thêm vị trí có ngữ cảnh hoặc Quyển từ Truyện khác | phục hồi giữ vòng đời, Quyển 2, dấu từng dùng và giờ gỡ. Cột cũ là `unused`. Vị trí sai phạm vi trả `db.integrity` và rollback |
| 14 | Lượt dùng ở B trỏ Doc ngoài gói. Phục hồi B rồi nhập gói chứa Doc | lượt giữ đích `outside_package`. Doc thật nối cùng ID |
| 15 | Kho đích có dòng giữ chỗ Idea cùng loại, chưa có phạm vi | nhập nối cùng ID, nạp đủ Idea và revision, biên nhận `take_incoming` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` (codec, nạp, bộ thử). Đăng ký codec vào registry của adapter thuộc P-B24, P-B28; phiếu này kiểm bằng registry dựng trong bộ thử.

## Hợp đồng

Tên codec `m01_idea`, phiên bản codec 1. Không đổi lệnh, không migration.

## Điểm nối

- Phụ thuộc đã hoàn tất: [P-A43](P-A43-dinh-danh-ban-ghi-theo-loai-trong-goi.md) định danh theo loại, [P-A44](P-A44-doi-tuong-ngoai-goi-khi-nap.md) giữ chỗ và nối lại. P-A42 đã chuyển đường nhập sang nạp theo nhóm.
- Cần có [P-A54](P-A54-chup-du-so-va-nhom-luu-tru-cua-codec.md) trước khi nghiệm thu ca 10 với ý đã Lưu trữ. P-A54 đã gộp ở #558.
- `P-A34` (#354, `10e6e15`) → `foundation/n2_library/shared_refs.rs` (`add_shared_ref`, `remove_shared_ref`, `list_shared_refs`, `list_using_scopes`), `foundation/n1_vault/provenance.rs` (`record_provenance`, `list_provenance`); gói đã chọn đối tượng được tham chiếu ở `n1_vault/package/snapshot.rs`, nạp lại ở `n2_library/rebuild_rows.rs`, `n1_vault/import/records.rs`.
- Khuôn chụp là codec giả trong `n1_vault/package/tests/mod.rs`. P-M32 triển khai codec chụp thật.
- Khuôn codec và nạp: `m02_wiki/restore.rs` (P-M13, P-M14), `n1_vault/package/codecs.rs` (`PackageCodec`, `CodecRegistry`).

## Quyết định của TL

Quyết định 18/12 giữ hành vi của P-A25 cho ca 7, chốt cách chọn lượt dùng theo ngữ cảnh và đường đưa ý Thư viện vào ảnh chụp theo lượt dùng. Nghiệm thu nhập vào kho có sẵn tách khỏi ca phục hồi Toàn Thư viện sang Workspace mới. [Bình luận của TL](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7844887333)

Quyết định 19/12 yêu cầu kiểm thứ tự nạp bằng đường `vault_import` thật trong lúc P-A42 chưa triển khai. PR #413 đã gộp phần mở phiếu P-A42. Codec M1 có bản ghi tự đủ và kiểm quan hệ với dữ liệu nền lúc nạp. [Bình luận của TL](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7862833794)

Chủ dự án giao lỗi định danh B1 cho một phiếu N1 riêng. Idea và revision Doc đầu có thể cùng UUID. N1 cần giữ hai định danh theo loại khi kiểm gói, phục hồi, nhập và sao chép nếu áp dụng. P-M32 vẫn nghiệm thu B1 sau khi N1 sửa. Khi đó bật lại ca tạo Ý tưởng qua M1 và so ID Idea, revision, nội dung Doc, tham chiếu B→X. Điều kiện giữ nháp được gỡ sau khi P-A43 gộp và B1 chạy đạt. [Quyết định về B1](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7863069559)

Quyết định 19/12 20:38 cập nhật codec theo M1 `0002` và thêm phụ thuộc P-A44. Ngày 20/12, TL mở lại P-M32 sau khi P-A43 và P-A44 đã gộp, yêu cầu chạy lại B1 và kiểm dữ liệu vòng đời, vị trí, lượt dùng đã gỡ và giữ chỗ. [Quyết định về M1 0002](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7868134698) · [Mở lại P-M32](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7883356994)

Quyết định F1 ngày 21/12 để việc đổi ID trong trường lồng khi Sao chép sang phiếu nối tiếp sau P-A46. Quyết định 22/12 thêm phụ thuộc P-A54 để giữ nhóm Lưu trữ, yêu cầu hai biến thể ca 10 và kiểm phạm vi của cả ngữ cảnh lẫn Quyển khi nạp vị trí. [Quyết định F1](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7905317139) · [Quyết định 22/12](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7935779822)

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Codec chụp, kiểm, nạp
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Các ca Bảng ca đạt. Ca hành vi mới đỏ trước khi sửa. Ghi riêng ca hồi quy đã xanh trên mã cũ.
- [x] Ca B1 của PR #354 (Hà) chạy lại qua sao lưu và phục hồi thật: đạt.
- [x] Hai biến thể Lưu trữ ca 10 và hai vị trí sai phạm vi ca 13 đỏ trên `1c0e12f`, xanh sau khi cập nhật.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (5/5 trên `d973175b`). [Kết quả CI trên PR](https://github.com/nguyenvanhoang0/Lilikan/pull/394/checks)
  - Cloud thiếu thư viện GTK cho kiểm Rust toàn workspace. Kết quả đầy đủ trên GitHub Actions.

## Không làm

Dấu nguồn và tham chiếu Dùng chung ở lõi gói (P-A37), điều phối nhập theo nhóm (P-A42), sửa cơ chế định danh và giữ chỗ tại N1, quyết định nhập của N1, lệnh Tauri và giao diện.

Đổi ID trong trường lồng khi Sao chép thuộc phiếu nối tiếp sau P-A46.

## Bàn giao

- **Đã đọc** 12/12 mục bước đầu, 5/5 mục tiếp tục, 6/6 mục sửa góp ý, 4/4 mục phiếu, 1/1 mục Rust. Đọc thêm báo cáo vòng 1, các quyết định TL, điểm nối P-A43/P-A44, gom Lưu trữ của P-A54, kiểm vị trí của M1 và danh sách tự duyệt để đối chiếu hành vi.
- **Đã xong** Codec v1 giữ ID, revision, thẻ, vòng đời và lịch sử lượt dùng. Ca 7 giữ quyết định nhập. Doc ngoài gói nối qua P-A44. Với P-A54, ca 10 giữ Ý tưởng và Doc ở Lưu trữ, giữ lượt còn gắn hoặc đã gỡ, khôi phục được sau khi bật `idea.quick`. Tham chiếu Dùng chung vẫn vắng. Ca 13 chặn vị trí có ngữ cảnh hoặc Quyển sai phạm vi. Commit mã `97cd7780`.
- **Kiểm** `cargo test --locked -p lilikan-core modules::m01_idea::tests::package` đạt 24 ca. Trên `1c0e12f`, hai ca 10 thiếu `archive_op`, hai ca 13 nạp sai phạm vi thành công. `cargo fmt`, DDL, hợp đồng, mọi `check_*.py` và ba lệnh app đạt. Cloud thiếu thư viện GTK để chạy Clippy và test toàn workspace. [CI PR #394](https://github.com/nguyenvanhoang0/Lilikan/pull/394/checks)
- **Đã gộp** 22/12 20:47 (`b558dd76`, PR #394) sau duyệt vòng 2 Đạt (Hà), theo lệnh chủ dự án 20:46.
- **Còn mở** Adapter đăng ký codec ở [P-B41](P-B41-lenh-tauri-y-tuong.md). Việc đổi ID trường lồng khi Sao chép thuộc phiếu nối tiếp sau P-A46.
- **Tiêu hao** 6 phiên. Chưa có số đo hạn mức 5 giờ và ngữ cảnh cao nhất.
- **Tự kiểm §4** Đã đối chiếu mọi quyết định trên PR và phiếu. Ca đỏ chạm đường sao lưu thật và giao dịch nạp. P-A54 sửa việc gom nhóm tại N1, M1 kiểm quan hệ sở hữu ngay khi chèn vị trí. Các hành vi đã chốt trong phạm vi có ca kiểm.

**Câu hỏi cho chủ dự án** Không có câu hỏi mới.
