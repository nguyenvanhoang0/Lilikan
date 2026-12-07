# P-A08 · Dọn lịch sử tự động theo tham số và so sánh hai mốc

- **Làn** A · **Bước** S2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A05](P-A05-phien-ban-va-lich-su.md), [P-A09](P-A09-mo-kho-va-viet-tiep.md) · **Mở khóa** —

## Mục tiêu

Việc dọn mốc kỹ thuật theo `tham_so [lich_su]` giữ mốc được bảo vệ, và `ver_compare` trả khác biệt theo đoạn giữa hai mốc.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.3
- `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` mục `[lich_su]`
- `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql`
- `docs/phat-trien/sqlite/json/noi_dung.schema.json` (đơn vị đoạn)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/`

## Hợp đồng

`ver_compare` theo `lenh_nen_v0.toml`. Dọn lịch sử là hàm lõi gọi được từ việc nền (P-A06), không phải lệnh Tauri.

## Dữ liệu

Giữ theo `tham_so [lich_su]`: `moc_ky_thuat_so_luong` trong `moc_ky_thuat_cua_so`, một phiên mỗi ngày đến `moc_phien_hang_ngay`, một phiên mỗi tuần đến `moc_phien_hang_tuan_den`, tổng không quá `ngan_sach_tu_dong`. Đọc giá trị từ tệp tham số, không chép số vào mã. Blob không còn ai trỏ tới mới được xóa.

## Tiến độ

- [x] Chọn mốc giữ theo từng tầng
- [x] Ngân sách byte và xóa blob mồ côi
- [x] `ver_compare` theo đoạn
- [x] Thêm 06/12 (duyệt P-A05, [Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 4): `ver_create` phát `version.created`; khôi phục đổi nội dung phát `doc.saved`
- [x] Thêm 06/12: dọn không xóa revision mới nhất có `is_content_write = 1` của mỗi Doc và nhánh
- [x] Thêm 06/12: khôi phục gọi ca dùng của N3 trong cùng giao dịch để cập nhật quyền sửa khung và `docs.updated_utc_ms`
- [x] Thêm 07/12 (A05-B1): `ver_set_main` gọi ca dùng điểm Viết tiếp của N3 (P-A09) trong cùng giao dịch: điểm của Doc chuyển sang tip bản được chọn, điểm không gian cập nhật nếu đang trỏ đúng Doc và nhánh (09 "Mở tài liệu và Viết tiếp", 17 §5.1). Kiểm cả hai phạm vi qua `ed_resume_get`

## Nghiệm thu

- [x] Dọn không xóa mốc ghim, tip của phiên bản, mốc là căn cứ neo
- [x] Bộ thử dựng lịch sử 200 ngày giả lập: số mốc còn lại đúng từng tầng
- [x] Vượt ngân sách: xóa mốc tự động cũ nhất trước, không đụng mốc bảo vệ
- [x] So sánh hai mốc trả đoạn thêm, bỏ, sửa; hai mốc giống nhau trả rỗng
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm giao diện Phiên bản; không lên lịch việc nền (chỉ đưa hàm).

## Bàn giao

- Commit triển khai `ee20deb` trên nhánh `lam/P-A08-don-lich-su-va-so-sanh`.
- Đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` (304 ca trên Linux).
- Đạt `python3 docs/phat-trien/sqlite/kiem_tra.py` (1.866 kiểm), `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` (211 kiểm) và mọi `tools/check_*.py` (`check_boundaries.py`, `check_generated_ts.py`).
- Đạt `pnpm run check`, `pnpm run lint`, `pnpm run format:check` trong `app/`.
- Phạm vi bổ sung đã được chủ dự án đồng ý: hai tệp N3 cho giao dịch khôi phục và cập nhật điểm Viết tiếp.
- Mã miền hỗ trợ áp dụng gồm MHT-01, MHT-02, MHT-03, MHT-04, MHT-05 và MHT-06.
- Phiếu kế: — (mục Mở khóa của P-A08).
- Hạn mức đã dùng: chưa có số đo.

### Bất biến khi sửa sau duyệt vòng 1

Ghi trước khi sửa trên `7fb6156`, sau rebase lên `513e5c6`. [Duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/71#pullrequestreview-6215206406)

- **A08-B1.** Hai phạm vi Viết tiếp cùng trả tip vừa được chọn. Mở Doc trả nội dung và vị trí trên đúng tip đó, và lần lưu kế tiếp kiểm `expected_rev` trên cùng mốc. Điểm không gian khác Doc hoặc nhánh giữ nguyên đích.
- **A08-B2.** Chốt phiên đã có ghi bền giữ đúng revision cuối theo tầng ngày, kể cả khi byte lượt chốt bằng lần tự lưu trước. Gửi lại lượt chốt dùng cùng checkpoint, revision và blob; chỉ lần đổi nội dung mới phát `doc.saved`.
- **A08-B3.** Gửi lại khôi phục trong MHT-06 vẫn trả đúng revision sau khi dọn. Lượt gửi lại giữ quyền sửa mới và số sự kiện, và yêu cầu xung đột vẫn bị từ chối.
- **A08-B4.** So sánh khớp ID có ở cả hai phía trước, rồi khớp theo vị trí khi một phía thiếu ID. Cấp ID và sửa một đoạn mẫu cũ được tính là một đoạn sửa.

### Kiểm trước và sau bản sửa

- Trên `ed56d44` với bốn ca mới, `cargo test -q -p lilikan-core review_a08_` đỏ 4/4, mã thoát 101. A08-B1 mở v2 sau khi nhận tip v1. A08-B2 mất mốc cuối phiên. A08-B3 trả `notfound.object` khi gửi lại. A08-B4 báo một thêm và một bỏ.
- Sau bản sửa `3afb60f`, lệnh trên đạt 4/4. Ca A08-B1 chạy mở và lưu từ cả hai phạm vi, kèm kiểm mốc cũ trả `conflict.stale`. Ca A08-B2 kiểm gửi lại giữ một checkpoint trước và sau dọn. Ca A08-B3 kiểm yêu cầu xung đột, quyền sửa và thời điểm nguồn lại được dọn. Ca A08-B4 dùng Doc Cầu Bến Gió từ bản mẫu và kiểm ID trùng được ghép trước vị trí.
- A08-B1 ghi đầu làm việc cùng tip và hai điểm ngay trong `ver_set_main`. `ed_doc_open` vẫn là ca đọc có ghi lịch sử mở cục bộ theo hợp đồng. Lượt đặt lại khi cả bản chính, chế độ và đầu làm việc đã khớp chỉ trả kết quả hiện hành.
- A08-B3 giữ các revision nguồn khả dĩ có cùng blob, cùng Doc và nhánh, ghi trước mốc khôi phục đang là đầu làm việc. Sau lần ghi làm đầu chuyển đi, yêu cầu gửi lại cũ thuộc ngoài MHT-06 và các mốc này trở lại chính sách dọn thường.
- Kiểm lại toàn workspace đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (308 ca Rust), `git diff --check`, các bộ kiểm SQLite/hợp đồng (1.868/211), mọi `tools/check_*.py` (157 mục ranh giới và kiểm mã sinh), `python3 -m unittest tools/test_generated_ts.py`, và `pnpm run check`, `pnpm run lint`, `pnpm run format:check`.
- Theo duyệt vòng 1, hai mục Nên sửa về dùng chung cách đi cây đoạn và kiểm thứ tự khi đồng hồ trùng hoặc lùi thuộc phiếu TL. Cách khung xin lại quyền sau khôi phục thuộc màn Lịch sử đợt sau.

### Bất biến khi sửa sau duyệt vòng 2

Ghi trước khi sửa tại `922f105` sau rebase lên `0f7c014`. [Duyệt vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/71#pullrequestreview-6215325633) · [Quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/71#issuecomment-7471127159)

- **A08-B5.** Khi thiếu điểm Viết tiếp hợp lệ, đích mặc định là tip bản chính đã chọn. Điểm, nội dung mở và lần lưu kế dùng cùng revision. Ca A08-B1 có điểm cục bộ tiếp tục đạt.
- **A08-B6.** Chỉ nguồn chính xác của lượt khôi phục còn chờ đối chiếu có lý do giữ. Các revision tự lưu hết hạn cùng blob trở lại chính sách dọn riêng. Gửi lại theo MHT-06 giữ kết quả, quyền và sự kiện như A08-B3.
- **A08-Q1.** Giữ kỳ UTC và tuần ISO. Trong cùng ngữ cảnh, Doc và phiên bản, chọn và ghép mốc theo thứ tự ghi bền dù UTC trùng hoặc lùi.
- **A08-Q2.** So sánh trả đủ bốn nhóm. ID chung ngoài dãy con tăng dài nhất được tính là đổi vị trí. Thêm, bỏ và sửa giữ đúng thứ tự, vị trí và nội dung. Ca đoạn thiếu ID của A08-B4 tiếp tục đạt.

### Kiểm trước và sau bản sửa vòng 2

- `cargo test -q -p lilikan-core review_a08_` trên `ea0ddc5` đạt 4 ca vòng 1 và đỏ 4 ca mới (mã thoát 101). A08-B5 trả tip v2 khi thiếu điểm. A08-B6 giữ cả 15 revision có chung blob. A08-Q1 giữ phiên cũ sau khi UTC lùi. A08-Q2 thiếu nhóm `moved`.
- Sau bản sửa `95b6d9b`, lệnh trên đạt 8/8. Bộ thử cả workspace xác nhận điểm không gian của nhánh khác vẫn dùng đúng tip khi mở, cả khi điểm này là điểm duy nhất được lưu cho nhánh đó.
- **A08-B5.** Đọc điểm và mở Doc dùng chung cách chọn revision. Điểm không gian còn hợp lệ cho đúng Doc và nhánh có thể cấp vị trí khi thiếu điểm theo Doc. Khi thiếu điểm hợp lệ, dùng tip bản chính đã đặt. Ca lưu kiểm `expected_rev` trên đầu làm việc hoặc tip bản chính còn hiệu lực trước khi ghi.
- **A08-B6.** Ghim chính xác revision nguồn trong `doc_pins` bằng mã `version_source`, với `reason_ref` là revision khôi phục. Dọn gỡ ghim này khi đầu làm việc đã chuyển. Lượt gửi lại trong MHT-06 đối chiếu ID nguồn đã ghi, kể cả khi mở lại kho. Ca A08-B3 và ca yêu cầu xung đột tiếp tục đạt.
- **A08-Q1.** Kỳ ngày theo UTC và tuần ISO bắt đầu thứ Hai. Dùng thứ tự ghi bền của revision và thứ tự checkpoint khi cùng revision để ghép trong từng ngữ cảnh/Doc/phiên bản và chọn khi giờ trùng hoặc lùi.
- **A08-Q2.** `ver_compare` trả `added`, `removed`, `changed`, `moved`. Vị trí tính từ 0. Mỗi mục dùng `null` cho vị trí và nội dung ở phía vắng đoạn. Lấy ID ở mốc mới nếu có, rồi đến mốc cũ. Đoạn thiếu ID ở cả hai mốc dùng `paragraph_id: null`. Ca đổi thứ tự xác nhận độ dài dãy con tăng và cho phép một đoạn vừa sửa vừa đổi vị trí. Kiểu Req, Res và mục thay đổi sinh qua ts-rs, cầu nối sinh theo hợp đồng.
- Đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (317 ca), `git diff --check`, bộ kiểm SQLite/hợp đồng (1.868/211), mọi `tools/check_*.py` (158 mục ranh giới và kiểm mã sinh), 10 ca `tools/test_generated_ts.py`, và `pnpm run check`, `pnpm run lint`, `pnpm run format:check`.

### Bất biến cho bản viết lại vòng 4

Ghi trước khi sửa trên `817afd3`, sau rebase lên `e26b68c`. [Duyệt vòng 3](https://github.com/nguyenvanhoang0/Lilikan/pull/71#pullrequestreview-6217313012) · [Hướng sửa đã chốt](https://github.com/nguyenvanhoang0/Lilikan/pull/71#issuecomment-7475658019)

- **A08-B7.** Chọn đích ghi từ tip bản chính của Doc và nhánh, ở cả chế độ chọn tay và tự động. Đích này độc lập với phiên bản và revision của điểm cục bộ.
- **A08-B1/B5/B7.** Sau khi chọn đích, giữ neo trên cùng tip, dò neo từ revision cũ hay phiên bản khác theo `paragraph_id`, hoặc dùng đầu Doc khi thiếu điểm. Kết quả của hai phạm vi Viết tiếp, lần mở và lần lưu với `expected_rev` từ lần mở nhất quán về revision và phiên bản.

### Bảng ca và kết quả vòng 4

Bản viết lại `fe8c907` chọn tip bản chính từ N4 trước khi đọc neo trong N3. Phạm vi không gian chỉ đọc Doc và nhánh để chọn đích, rồi mới đọc vị trí. Lượt lưu xác thực `expected_rev` trên tip còn hiệu lực. Mở Viết tiếp với khóa không gian giữ nguyên đầu làm việc cho tới lượt lưu.

Mỗi ô gọi `ed_resume_get` cho Doc và không gian, `ed_doc_open`, rồi `ed_doc_save` với `expected_rev` từ lần mở. Cả tám ô xác nhận lượt lưu ghi vào bản chính và tip của bản khác giữ nguyên.

| Điểm cục bộ | Chọn tay | Tự động |
| --- | --- | --- |
| Trên tip bản chính | Dùng neo tại tip sau đổi bản chính (A08-B1) | Giữ neo tại tip |
| Trên revision cũ của bản chính | Dò neo trên tip, bật cờ đã dò (A08-B7) | Dò neo trên tip, bật cờ đã dò |
| Trên phiên bản khác | Dò neo trên tip bản chính, bật cờ đã dò | Dò neo trên tip bản chính, bật cờ đã dò |
| Thiếu điểm | Mở đầu Doc tại tip bản chính (A08-B5) | Mở đầu Doc tại tip bản chính |

- `cargo test -q -p lilikan-core review_a08_b7_` trên `ea25ea5` đỏ với mốc trên v2 thay cho tip v1 trong ô A08-B7. Sau `fe8c907`, cả tám ô đạt và `cargo test -q -p lilikan-core review_a08_` đạt 9/9 ca.
- Khi chạy toàn workspace sau rebase, bộ thử ghép N4–N5 của P-C08 trả `conflict.stale` ở bước đổi về v2 vì dùng tip v2 làm `expected_rev` sau khi đầu đã chuyển sang v1. Commit `49f6af6` sửa hai đầu vào của bộ thử để dùng đúng tip hiện hành. Ca chỉ mục, lỗi ghi Index và thử lại đều đạt.
- Đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (319 ca), `git diff --check`, kiểm SQLite/hợp đồng (1.869/211), mọi `tools/check_*.py` (158 mục ranh giới và kiểm mã sinh), 10 ca `tools/test_generated_ts.py`, cùng `pnpm run check`, `pnpm run lint` và `pnpm run format:check`.

### Câu hỏi cho chủ dự án

A08-Q1 và A08-Q2 đã có quyết định và bộ thử ở vòng 2. Việc dùng chung cách đi cây đoạn thuộc phiếu TL. [Quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/71#issuecomment-7471127159)
