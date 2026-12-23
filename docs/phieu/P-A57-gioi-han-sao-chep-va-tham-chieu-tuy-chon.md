# P-A57 · Nhập gói: giới hạn Sao chép theo từng cha và tham chiếu tùy chọn đổi ID theo bản sao

- **Tạo lúc** 2026-12-22 22:07 (UTC+07:00)
- **Ảnh hưởng đến** [P-M36](P-M36-codec-goi-tien-do-dang-ky.md) (#546, hai ca `probe_copy_ready`, `probe_copy_chain`), mọi codec nạp gói có bản ghi con.
- **Bản sửa của** Không có. Tách từ #546 theo Quyết định TL 22/12 21:00, đề xuất ở [#592](https://github.com/nguyenvanhoang0/Lilikan/issues/592). Chủ dự án cho viết phiếu 22/12 21:55.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md), [P-A46](P-A46-ban-ghi-con-khac-va-tham-chieu-long.md), [P-A55](P-A55-so-khop-truoc-nhap-va-id-nguon-khi-sao-chep.md), [P-A56](P-A56-kiem-neo-nguon-va-giu-ban-kho-cho-codec.md) đã gộp); **Mở khóa** [P-M36](P-M36-codec-goi-tien-do-dang-ky.md)

## Mục lục đọc

**7 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A57`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 113–183 | 113–183 | 413 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 255–317 | 255–317 | 210 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 380–506 | 380–506 | 432 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 176–264 | 176–264 | 285 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 30–132 | 30–132 | 314 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 37–110 | 37–110 | 361 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/package/reader.rs` | dòng 378–413 | 378–413 | 98 |

## Mục tiêu

Truyện có hai đích đăng: T1 có mốc Sẵn sàng đăng, T2 không có. Tác giả nhập lại gói cũ. Xem trước nói rõ T1 không Sao chép được và vì sao. Gọi thẳng Sao chép T1, không qua xem trước, thì dừng bằng `conflict.state` khi kho chưa đổi dòng nào. T2 vẫn Sao chép được: lần gỡ của bản sao trỏ đúng lần đăng của bản sao, không trỏ về lần đăng gốc.

## Nguyên nhân

- **Sao chép không có chỗ để từ chối.** `check_conflicts` chỉ nhận kho và nhóm bản ghi, không biết tác giả chọn gì. Từ chối ở đó thì cấm luôn Giữ bản kho và Lấy bản gói. Không từ chối thì khóa ngoại chỉ vỡ ở lô mô-đun, sau khi lô lõi đã ghi.
- **Chỉ có tham chiếu bắt buộc.** `reference_targets` vừa bắt đích có trong gói vừa đổi ID. Tham chiếu được phép trỏ bản ghi chỉ có ở kho thì không khai được, nên khi cha được Sao chép nó vẫn trỏ về bản gốc.

TL dựng lại trên `c5816959` ghép `main` `6d4f7d69`, bằng codec M9 thật:

| Quyết định | Kết quả hiện nay |
|---|---|
| Sao chép T1 có mốc | `io.unreadable` |
| Sao chép **cả Truyện** chứa T1 | `io.unreadable`, nhưng kho **đã có thêm một Truyện** (`stories` 1 → 2, `pub_targets` vẫn 1) |
| Sao chép T1, hoặc cả Truyện, có chuỗi đăng rồi gỡ | `io.unreadable` do M9 chặn liên kết khác đích |

## Bất biến

1. **Giới hạn khai trên bản ghi con.** Codec nói được «cha của bản ghi này không Sao chép được», kèm khóa lý do. Mặc định không giới hạn. N1 chỉ biết khóa lý do, không biết M9.
2. **Tính theo bản sao thật.** Cha bị coi là Sao chép khi `Reconciliation` cấp ID mới cho nó, dù tác giả chọn thẳng cha hay chọn Truyện chứa cha. Quyết định bị bỏ qua (đích là dòng giữ chỗ hoặc `purged_stub`) thì không tính.
3. **Dừng trước lô ghi đầu.** Kiểm trong `first`, trước `import.core`. Trả `conflict.state`, không dòng nghiệp vụ nào đổi. `allow_partial = true` không bỏ qua phép kiểm này.
4. **Hai đường nói như nhau.** Xem trước liệt kê mọi ID nguồn mà chọn Sao chép sẽ bị từ chối vì giới hạn này, gồm cả Truyện chứa cha đó, kèm cha bị giới hạn và khóa lý do. ID không có trong danh sách thì nhập không được trả lỗi này. Danh sách có cả khi kho đích chưa có cha.
5. **Chỉ chặn Sao chép.** Giữ bản kho, Lấy bản gói, nhập lần đầu và phục hồi giữ kết quả như trước.
6. **Tham chiếu tùy chọn là khai báo riêng.** Codec khai (đường dẫn, loại) như `reference_targets`, dùng cùng cách viết đường dẫn lồng của P-A46. Bộ đọc không đòi đích có trong gói.
7. **Đổi ID theo (loại, ID).** Đích được Sao chép trong lượt này thì trường nhận ID bản sao; không có bản sao thì giữ nguyên ID. UUID trùng ở loại khác không làm đổi.
8. **Khai thêm không đổi trường khác.** Codec chỉ khai tham chiếu tùy chọn thì các trường còn lại, kể cả trường `_id` cũ chưa khai, vẫn đổi như trước.
9. **Tham chiếu bắt buộc giữ nguyên độ chặt.** Một đường dẫn khai ở cả hai nơi thì theo quy tắc bắt buộc. Codec cũ không khai gì thì kết quả không đổi.

## Bảng ca

Codec giả có một loại cha độc lập thuộc Truyện và hai loại con: một loại mang giới hạn, một loại có trường trỏ tới con cùng loại.

| # | Tình huống | Được |
|---|---|---|
| 1 | Cha A có con bị giới hạn, cha B không; Sao chép A, không qua xem trước | `conflict.state`; đếm mọi bảng nghiệp vụ không đổi |
| 2 | Như ca 1, Sao chép B | đạt, B có bản sao; A giữ nguyên |
| 3 | Sao chép Truyện chứa A | `conflict.state`; không thêm Truyện |
| 4 | Xem trước gói ở ca 1, kho đã có và chưa có A | danh sách nêu A và Truyện, không nêu B |
| 5 | A: Giữ bản kho; Lấy bản gói; nhập lần đầu; phục hồi | đạt cả bốn |
| 6 | Như ca 1 với `allow_partial = true` | `conflict.state` |
| 7 | Cha có hai con trỏ nhau, Sao chép cha; Sao chép Truyện chứa cha | liên kết của bản sao trỏ con bản sao; liên kết gốc không đổi |
| 8 | Con trỏ bản ghi chỉ có ở kho, nhập bình thường | gói được nhận, ID giữ nguyên |
| 9 | Như ca 8, UUID đó trùng ID một bản ghi loại khác đang được Sao chép | ID giữ nguyên |
| 9b | Trường `*_id` tùy chọn trên cha không có khai báo khác, trùng UUID loại khác được Sao chép | giữ ID, không đi đường cũ |
| 10 | Tham chiếu tùy chọn nằm trong mảng lồng | đổi từng phần tử có bản sao |
| 11 | Tham chiếu bắt buộc thiếu đích trong gói; đường dẫn khai cả hai nơi, thiếu đích | `io.unreadable` ở cả hai |
| 12 | Codec chỉ khai tham chiếu tùy chọn, bản ghi có thêm trường `_id` cũ chưa khai | trường cũ vẫn đổi theo bản sao như trước |
| 13 | Ca 7 ngắt sau lô lõi, sau lô codec rồi chạy lại cùng `job_id` | cùng ID, cùng liên kết, một bản sao |
| 14 | A là dòng giữ chỗ, lần lượt chọn A và Truyện | A không tạo bản sao, Truyện bị chặn, xem trước chỉ nêu Truyện |

## Quyết định của TL trên PR #617 (23/12)

- Ca 1, 3, 4, 6, 14 dùng chung đồ thị cha–con tách từ `extend_copies`. P-A57 gộp trước P-A58. So nội dung và sự kiện từ sau dựng vùng tạm, trừ ba bảng theo dõi việc nền. Có khóa chặn mà thiếu cha hợp lệ thì `io.unreadable` trước ghi.
- Ca 7–12 kiểm loại và UUID trên cha, con và mảng lồng. Ca 12 dùng cha không khai `import_parent`. Giữ cách xử lý trường cũ trên con. Ca 13 ngắt sau từng commit trong hai lượt riêng, cùng `job_id` khi tiếp tục, đối chiếu lượt thành công.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/`, `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs`, bộ thử của hai thư mục. Không sửa mô-đun nào.

## Hợp đồng

- Hai phương thức mặc định mới ở `RestoreCodec`, không đổi chữ ký đang có. Tên do người làm đề xuất ở kế hoạch.
- Lỗi nhập: `conflict.state`, `fields[0] = { field: "decisions", reason_key: <khóa của codec> }`, `detail` nêu loại và ID của cha bị giới hạn. Không mã lỗi mới.
- `ImportPreview` thêm một danh sách cho giới hạn Sao chép. Chỉ thêm ở lõi. Lệnh Tauri đã có, chép từng trường sang `VaultImportPreviewRes`, giữ nguyên hợp đồng. Không nhét vào `ImportMatch`, vì mục đó chỉ có khi ID đã có ở kho.
- Nội dung của ID không phải UUID do `validate` của codec chặn, N1 không kiểm thêm.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-13.
- Ngoài miền: kho bị tiến trình khác sửa giữa xem trước và nhập (đã chặn bằng khóa kho).

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Giới hạn Sao chép ở nhập và xem trước
- [x] Tham chiếu tùy chọn
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Các ca 1–14 và 9b của Bảng ca đạt; ca 1, 3, 6, 7, 10 đỏ trước khi sửa. Ca 4 cần trường mới nên không tính đỏ vì lỗi biên dịch.
- [x] Bộ thử P-A45, P-A46, P-A55, P-A56 và codec M1, M2, M10 đạt, không sửa kỳ vọng.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt.
- [x] CI xanh trên PR #617. (duyệt vòng 1 Đạt; TL gỡ xung đột với `main` ở `9631ab3`, CI xanh sau một lần chạy lại job Windows, gộp `cfe4377` 23/12)

## Không làm

Khai báo của M9 và hai ca `probe_*` (thuộc #546); chép mốc Tiến độ của N2 khi Sao chép Truyện ([P-A58](P-A58-sao-chep-truyen-mang-du-ban-ghi-con.md), cùng sửa `reconcile.rs`, bên gộp sau lấy `main`); tạo mốc Sẵn sàng đăng mới cho bản sao; giao diện nhập gói.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục, 7/7 mục phiếu và 1/1 Rust. Đọc thêm quyết định #617, mô phỏng #610 và mẫu PR để chốt ca. Tra SO_HUU, danh mục, hợp đồng và mục lục P-A58 để giữ phạm vi và điểm nối. Xem thêm các đoạn `reconcile.rs`, `parents.rs`, `apply/modules.rs`, `reconcile/children.rs`, `preview.rs`, `resume.rs`, bộ thử nhập, `package/snapshot.rs`, `reader/identity.rs`, `rebuild/restore.rs`, `payload.rs`, `jobs.rs` và điểm ngắt để kiểm dòng sổ, kiểu đích, phục hồi và commit.
- **Đã xong** Điều kiện 1 dùng chung `copy_graph`, chỉ chặn bản sao thật trước lô lõi, kể cả nhập một phần. Xem trước ở lõi nêu lựa chọn, cha và khóa. Ca 14 phân biệt giữ chỗ với sao chép qua Truyện. Thiếu cha hợp lệ trả `io.unreadable`. Đối chiếu nội dung và sự kiện trừ ba bảng việc nền, kiểm lỗi lượt thử và biên nhận riêng.
- **Điều kiện 2** Tra theo loại và UUID trên cha, con và mảng lồng. Ca 9b và 12 tách trường tùy chọn khỏi đường cũ trên cha, giữ hành vi con và độ chặt của trường bắt buộc.
- **Điều kiện 3** Ngắt sau commit lõi và codec ở hai lượt, mở lại, tiếp tục cùng việc, so ID, số bản và liên kết với đối chứng.
- **Kiểm** 13 đỏ, 6 hồi quy xanh trước sửa. Sau sửa đạt 19/19, Rust toàn workspace (1.846 đạt, 4 bỏ qua), SQLite, hợp đồng, mọi `tools/check_*.py`, check, lint và format:check của app. Máy thiếu sudo, dùng Rust và thư viện trong thư mục tạm.
- **Còn mở** Theo dõi CI và duyệt mã. P-A57 gộp trước P-A58. M9 và hai ca probe thuộc #546.
- **Tiêu hao** Hạn mức 5 giờ không hiển thị trước → sau, 2 phiên, không có số đo ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không còn. Đã áp dụng các quyết định trên #617.
