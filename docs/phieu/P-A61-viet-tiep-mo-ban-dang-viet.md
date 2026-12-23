# P-A61 · Viết tiếp mở lại đúng bản và đoạn đang viết

- **Tạo lúc** 2026-12-23 14:08 (UTC+07:00)
- **Ảnh hưởng đến** [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) «Mở tài liệu và Viết tiếp»; Studio; thẻ Viết tiếp của [P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md) khi nối lệnh.
- **Bản sửa của** Không có. Câu 2 của mô phỏng #649; chủ dự án đồng ý mở phiếu 23/12 14:01. Sửa 23/12 (TL) theo mô phỏng [#677](https://github.com/nguyenvanhoang0/Lilikan/pull/677), chủ dự án đồng ý 19:04: phạm vi cho các chỗ dựng `EdDocOpenReq`, đọc điểm khi revision đã dọn hay phiên bản đã Lưu trữ, lý do khi rơi về bản chính, lối mở không kèm `workspace_key` giữ như cũ.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N6, N10) · **Mô phỏng** #677 đã duyệt 23/12 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A08](P-A08-don-lich-su-va-so-sanh.md), [P-A09](P-A09-mo-kho-va-viet-tiep.md) đã gộp); **Mở khóa** phiếu nối thẻ Viết tiếp (dự kiến)

**Đã chốt** (chủ dự án, 23/12 14:22): Viết tiếp mở **bản đang viết dở lần trước**, kể cả khi khác bản chính, theo A24 §5 và quyết định #105 ngày 22/12. Quyết định này thay quy tắc 06–07/12 ở 09 (Viết tiếp luôn mở bản chính, chỉ dò lại chỗ đứng). Ví dụ: bản chính là v1, tối qua viết dở ở v2; hôm nay bấm Viết tiếp vào v2, chữ mới ghi tiếp vào v2. Quy tắc cũ sinh ra để đích mở luôn là đích ghi được; phiếu này giữ điều đó ở Bất biến 1.

## Mục lục đọc

**11 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A61`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 260–282 | 260–282 | 707 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 236–293 | 236–293 | 178 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 470–523 | 470–523 | 191 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 318–487 | 318–487 | 620 |
| 5 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 513–579 | 513–579 | 221 |
| 6 | `crates/lilikan-core/src/foundation/n4_versions/tests/resume.rs` | dòng 346–361 | 346–361 | 52 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 251–316 | 251–316 | 227 |
| 8 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 580–654 | 580–654 | 228 |
| 9 | `crates/lilikan-core/src/foundation/n4_versions/mod.rs` | dòng 198–246 | 198–246 | 128 |
| 10 | `crates/lilikan-core/src/foundation/n4_versions/storage.rs` | dòng 85–116 | 85–116 | 88 |
| 11 | `src-tauri/src/editor.rs` | dòng 66–89 | 66–89 | 93 |

## Mục tiêu

Chương 1 có bản chính v1 do tác giả chọn tay. Tối qua tác giả viết dở ở v2, đoạn 4. Sáng nay bấm Viết tiếp: vào v2, đoạn 4, gõ và lưu được ngay. Mở Chương từ mục lục vẫn vào v1. Đoạn 4 đã bị xóa thì đứng ở đoạn 3; v2 đã vào Lưu trữ thì vào v1 và nói rõ vì sao.

## Bất biến

1. **Mở đâu ghi được đó.** Nội dung, phiên bản, revision và chỗ đứng trả về thuộc cùng một tip còn dùng; lần lưu kế với đúng revision đó phải đạt.
2. **Hai lối mở tách nhau.** Mở thông thường luôn vào bản chính. Chỉ Viết tiếp đọc phiên bản của điểm đã lưu. «Mở thông thường» là lời gọi có `workspace_key`, `continue_writing = false`; app chỉ gọi lối này. Lời gọi không có `workspace_key` (nay chỉ bộ thử dùng) vẫn đọc đầu làm việc như cũ, không đổi.
3. **Phiên bản của điểm còn dùng thì mở tip của phiên bản đó**, kể cả khi điểm trỏ revision cũ hơn hay đã bị dọn.
4. **Mất đoạn thì về đoạn gần nhất còn lại:** đoạn đứng trước gần nhất theo revision của điểm, không có thì đoạn đứng sau. Revision đó đã bị dọn thì về đầu Doc.
5. **Rơi về bản chính thì có lý do.** Phiên bản ở Lưu trữ hoặc đã mất: vào bản chính, đầu Doc, kết quả nêu lý do và ID phiên bản cũ. Chưa có điểm: bản chính, không lý do.
6. **Mở không ghi.** Mở, đọc không đổi điểm, bản chính hay đầu làm việc; `record_open`, `record_main_pane` vẫn ghi như nay. Lưu chữ mới vào v2 khi bản chính tự động thì v2 thành bản chính, đúng luật N4 hiện có. Đổi bản chính vẫn dời điểm như nay.
7. **Không nới quyền lưu.** Lưu vào tip của phiên bản không phải bản chính, không phải đầu làm việc chỉ nhận khi `expected_rev` đúng là tip đó; mọi revision khác vẫn `conflict.stale`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | v2, đoạn 4; lưu đạt, bản chính vẫn v1 |
| 2 | Như ca 1, mở từ mục lục | v1 |
| 3 | Điểm ở revision cũ của v2; revision đó đã bị dọn | tip của v2; đoạn cùng ID nếu còn |
| 4 | Đoạn 4 bị xóa; đoạn 1–4 bị xóa | đoạn 3; đoạn 5 |
| 5 | Đoạn bị xóa và revision của điểm đã bị dọn | đầu Doc của v2 |
| 6 | v2 vào Lưu trữ | v1, đầu Doc, có lý do |
| 7 | Chưa có điểm trên máy | v1, đầu Doc, không lý do |
| 8 | Điểm không gian ở Doc A bản v2, Doc A vào Lưu trữ | Doc ở khung chính, lý do như nay |
| 9 | Bản chính tự động, điểm ở phiên bản vừa tạo chưa có chữ mới | phiên bản đó; bản chính tự động không đổi |
| 10 | Đặt v1 làm bản chính khi đang ở v2 | điểm sang v1, như nay |
| 11 | Khung khác vừa lưu vào v2 sau khi mở | lưu với revision cũ: `conflict.stale` |
| 12 | Điểm không gian ở v2, đóng Doc sau khi đọc v1 tạo điểm Doc ở v1 | Lấy điểm và Viết tiếp cùng mở v2, cùng revision và neo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` (`resume.rs`, `mod.rs`), hàm đọc tip của `n4_versions/`, bộ thử hai phần; `src-tauri/src/editor.rs` và kiểu TS sinh lại; đoạn quyết định 06–07/12 ở `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md`. Không migration: `local_resume_points` đã có `version_id`. Thêm trường làm vỡ mọi chỗ dựng `EdDocOpenReq` bằng tay (khoảng 29 tệp thử ở `n1_vault`, `n2_library`, `n5_search`, `m02_wiki`, `m04_tl`, `m09_pub`, `m10_tr` và `tests/`) cùng `StudioPage.svelte`, `sample-commands.ts`, `writing-session.test.js`: được sửa, **chỉ điền giá trị mặc định**, không đổi ca.

## Hợp đồng

- Theo xác nhận #689, lấy điểm và mở Viết tiếp dùng chung cách chọn. Ưu tiên điểm không gian cùng Doc và nhánh, nếu không dùng điểm Doc. Chỉ xét điểm đã chọn, kể cả khi dự phòng qua khung chính. Giữ lý do mất Doc cũ, báo dự phòng phiên bản của Doc thực mở.
- Studio gửi `continue_writing: current.resume !== null` khi khởi động, mở từ mục lục hay tìm kiếm gửi `false`.

- `EdDocOpenReq` thêm `continue_writing: bool`, mặc định `false` (`#[serde(default)]`). `true` thì đi lối Viết tiếp và cần `workspace_key`, thiếu thì `input.invalid` ở `workspace_key`. Studio chỉ gửi `true` khi vào từ Viết tiếp.
- `EdResumeGetRes`, `EdDocOpenRes` thêm `fallback` (trống khi mở đúng chỗ): `nearest_paragraph`, `document_start`, `main_version`; và `lost_version_id` khi là `main_version`, cả khi phiên bản ở Lưu trữ lẫn khi đã mất. `EdResumeGetRes.reason` khi đó là `notfound.archived` hoặc `notfound.object` để phân biệt, `point_source` vẫn `saved_point` vì Doc còn; sửa chú thích của `reason` theo nghĩa mới. `nearest_paragraph` đặt con trỏ ở đầu đoạn (`offset = 0`). `resume_relocated` giữ nghĩa cũ.
- **Đọc điểm:** `saved_resume` nay lọc bằng `can_resume_at`, nên mất cả dòng điểm khi revision đã dọn (ca 3, 5) hoặc phiên bản vào Lưu trữ (ca 6). Tách việc đọc dòng điểm khỏi việc kiểm còn dùng được.
- Ca cũ `review_a08_b7…` và `review_resume_uses_the_document_start…` khẳng định quy tắc cũ: sửa theo quy tắc mới, nêu tên ca trong PR.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06, MHT-12. Doc tới 5.000 đoạn, 60 phiên bản. Ngoài miền: điểm Viết tiếp theo tài khoản hay đồng bộ giữa hai máy; đoạn bị gộp hoặc tách (dò theo ID như nay).

## Tiến độ

- [x] Kế hoạch: bất biến, ca đỏ
- [x] Chọn đích và dò đoạn
- [x] Lưu vào phiên bản của điểm, adapter, Bàn giao

## Nghiệm thu

- [x] Mười hai ca của Bảng ca đạt; ca 1, 3–6, 9, 12 đỏ trước khi sửa.
- [x] 09 ghi quy tắc mới, đoạn 07/12 chuyển thành ghi chú «thay bởi P-A61».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thẻ Viết tiếp và ba dải ở giao diện (P-B76 và phiếu nối dây); điểm ở khung phụ; đổi cách tính bản chính tự động.

## Bàn giao

**Đã đọc** 12/12 mục bước + 11/11 mục phiếu, tiếp tục 5/5, Rust 1/1, TS 1/1. Ngoài mục lục đã tra xác nhận #689, mô phỏng #677, mẫu PR, SO_HUU và danh mục để chốt phạm vi. Đọc thêm các đoạn liên quan trong N3 (hợp đồng, lọc điểm, body), N4 (đọc tip, lịch sử, lưu và bộ thử), DDL điểm, revision, đối tượng, các chỗ dựng kiểu và Studio để kiểm nhánh kế thừa, lỗi dữ liệu và nguồn mở. Xem ca nhật ký trong `src-tauri/src/tests/activity.rs` để phân tích lần kiểm nhanh.

**Đã xong** năm điều kiện #689.

1. Lấy điểm và mở Viết tiếp ưu tiên điểm không gian cùng Doc, nhánh. Dự phòng khung chính giữ lý do cũ lẫn ID phiên bản mất của Doc mới.
2. Studio chỉ gửi true khi có điểm khởi động. Tauri kiểm khóa trước khi nhận quyền.
3. Đọc qua lịch sử nhìn thấy. Dọn revision giữ bản, blob hỏng báo lỗi. Ghi điểm và đổi bản chính giữ quy tắc cũ.
4. Lưu kiểm đúng tip hoạt động tại Doc và nhánh. Đã thử gửi lại, chốt phiên, nhánh khác, revision cũ và bản Lưu trữ. Ghi thân mô-đun vẫn kiểm đầu làm việc.
5. Cả hai lối mở dò đoạn trước rồi sau. Mất bản về đầu bản chính. Đã cập nhật 09.

**Kiểm** 12/12 ca bảng, 30 ca Rust tập trung, 39 ca phiên viết. Ca 1, 3–6, 9, 12 đỏ trên mã cũ. Ca 2, 7, 8, 10, 11 hồi quy. Đã kiểm lại quyết định, nguyên nhân đỏ, cách chọn đích chung và hành vi đã chốt.

Rust fmt, Clippy, toàn bộ cargo test (1.967 đạt, 4 bỏ qua), SQLite, hợp đồng, mọi tools/check_*.py và app check, lint, format:check, node đều đạt. Ca đóng tab qua 3/3 lần với Chromium 156 cục bộ.

**Còn mở** Duyệt mã. Theo dõi CI trên PR, không tạo commit riêng để tick CI. Thẻ và dải thông báo thuộc phiếu sau.

**Tiêu hao** 2 phiên. Công cụ không hiển thị % hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh chính xác.

**Câu hỏi cho chủ dự án** Không còn. TL đã xác nhận thay quy tắc 07/12 và nối Studio lúc khởi động.
