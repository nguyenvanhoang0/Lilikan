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

1. M1 cung cấp `PackageCodec` tên `m01_idea`: chụp mọi ý tưởng được chọn (sở hữu bởi phạm vi hoặc được tham chiếu), thẻ và lượt dùng của chúng trong giao dịch đọc của lượt chụp; thiếu dữ liệu bắt buộc thì trả lỗi.
2. Nạp ý tưởng trong giao dịch dựng kho hoặc nhập của N1, giữ ID nguồn, không tự commit, kể cả khi tính năng Ý tưởng đang tắt (khuôn P-M13, P-M14); dòng sổ `objects` có sẵn khớp loại và phạm vi thì dùng lại, khác thì `db.integrity` và rollback. Kho đích đã có X cùng ID mà nội dung khác bản trong gói (X đã sửa sau lần sao lưu): không ghi đè, mục đi qua `[n1.import] import_decision` của P-A25, mặc định `keep_local`; xem trước nêu các Truyện đang dùng X (TL 18/12).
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
| 7 | Kho đích có X khác nội dung, Truyện C cũng dùng X; phục hồi Truyện B không chọn quyết định | X giữ bản của kho (`keep_local`), xem trước nêu Truyện C; Truyện B vẫn tham chiếu X |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` (codec, nạp, bộ thử). Đăng ký codec vào registry của adapter thuộc P-B24, P-B28; phiếu này kiểm bằng registry dựng trong bộ thử.

## Hợp đồng

Tên codec `m01_idea`, phiên bản codec 1. Không đổi lệnh, không migration.

## Điểm nối

- `P-A34` (#354, `10e6e15`) → `foundation/n2_library/shared_refs.rs` (`add_shared_ref`, `remove_shared_ref`, `list_shared_refs`, `list_using_scopes`), `foundation/n1_vault/provenance.rs` (`record_provenance`, `list_provenance`); gói đã chọn đối tượng được tham chiếu ở `n1_vault/package/snapshot.rs`, nạp lại ở `n2_library/rebuild_rows.rs`, `n1_vault/import/records.rs`.
- Khuôn codec và nạp: `m02_wiki/restore.rs` (P-M13, P-M14), `n1_vault/package/codecs.rs` (`PackageCodec`, `CodecRegistry`).

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Codec chụp, kiểm, nạp
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Bảy ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Ca B1 của PR #354 (Hà) chạy lại qua sao lưu và phục hồi thật: đạt.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Dấu nguồn và tham chiếu Dùng chung ở lõi gói (P-A37); lệnh Tauri; giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước đầu, 5/5 mục tiếp tục, 4/4 mục phiếu và 1/1 mục Rust. Đọc thêm [quyết định duyệt](https://github.com/nguyenvanhoang0/Lilikan/pull/394#issuecomment-7842517017), `duyet-pr.md` §1–6 và độ sâu L3 để tự kiểm, danh mục và DDL M1 để đối chiếu kiểu, mã và khóa ngoại. Đọc điểm nối N1 chụp, kiểm, dựng kho và nhập để lần theo lỗi, cùng `m01_idea/ideas.rs` và N3 để xác định nguồn ID trùng.
- **Đã xong** `IdeaPackageCodec` v1 nối hai registry trong bộ thử. Giữ ID, Doc, thẻ, lượt dùng và cấu hình tắt. Giữ tham chiếu có kiểu trong gói và chỉ nạp lượt dùng ngoài gói khi đủ đích, ngữ cảnh. Dùng lại dòng sổ khớp. Sai loại hoặc phạm vi trả `db.integrity` trong loader, rollback cả dấu ghi và ra `io.unreadable` ở biên dựng kho.
- **Kiểm** Bộ ca codec có 11 ca đạt. Chạy riêng hai ca chờ N1 xác nhận đúng lỗi bên dưới. Clippy và test `lilikan-core` đạt (952 ca và doctest, 3 bỏ qua). Kiểm DDL, hợp đồng, mọi `check_*.py` và ba lệnh app đạt. Kiểm nhanh 4/6 vì Clippy và test toàn workspace thiếu `glib-2.0`.
- **Còn mở** Ca B1 với Ý tưởng tạo qua M1 và ô 7 giữ mở. P-A37 phụ trách luồng tham chiếu và dấu nguồn. PR #394 vẫn là nháp và phiếu giữ `dang_lam`.
- **Tiêu hao** 2 phiên (kế hoạch và viết mã). Không có số đo hạn mức 5 giờ hoặc ngữ cảnh cao nhất.
- **Tự kiểm §4** Đã đọc quyết định trên phiếu và PR. Ca đỏ đi qua sao lưu, trình kiểm gói, loader hoặc biên nhận tương ứng. Codec sửa ở biên dữ liệu M1. Hai hành vi còn vướng nằm ở N1.

**Câu hỏi cho chủ dự án** Phiếu N1 nào sẽ xử lý B1? Ý tưởng tạo thật trùng ID hợp lệ với revision Doc đầu vì dùng chung `op_id`. Reader đang từ chối `Duplicate ID`, nên gói chưa công bố được. Ô 7 cần mặc định hẹp của N1 theo quyết định duyệt. Biên nhận hiện là `conflict.state` khi thiếu lựa chọn, dù giữ X ở mốc 7 và vẫn có B→X, C→X.
