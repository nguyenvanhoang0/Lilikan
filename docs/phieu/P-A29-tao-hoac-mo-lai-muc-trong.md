# P-A29 · Thêm Truyện, Quyển, Chương, Bản thảo: tạo-hoặc-mở lại mục trống

- **Tạo lúc** 2026-12-15 09:40 (UTC+07:00)
- **Ảnh hưởng đến** [17 §6.10](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) (quy tắc mới), [09 · N2](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) (Thêm Quyển), `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `lib_story_create`, `lib_volume_create`, `lib_chapter_create`, `ed_doc_create`; kiểu `Res` thêm `reused`), `docs/phieu/README.md`
- **Bản sửa của** Không có (cơ chế mới theo yêu cầu chủ dự án 15/12: giữ mục trống khi thoát, bấm Thêm thì mở lại mục trống, tránh tạo nhiều mục rỗng).

- **Làn** A · **Bước** Đợt 2 (dọn nền) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N6) · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A03](P-A03-cau-truc-thu-vien.md), [P-A04](P-A04-vong-ghi-ban-van.md), [P-A12](P-A12-chuong-co-doc-trong.md) (đã gộp); **Mở khóa** phiếu giao diện báo «Đã mở lại … còn trống» (TL mở sau khi phiếu này gộp)

> Hiện `lib_story_create`, `lib_volume_create`, `lib_chapter_create` và `ed_doc_create` luôn tạo dòng mới với tên `''`. Bấm Thêm nhiều lần sinh nhiều mục rỗng. Phiếu này làm cho bốn lệnh kiểm trong cùng giao dịch ghi: đã có mục trống cùng loại ở đúng chỗ chứa thì trả mục đó (`reused = true`), chưa có thì tạo như cũ. Không đổi DDL. Không tự xóa gì khi thoát: mục trống được giữ đến khi tác giả xóa.

## Mục lục đọc

**3 mục · khoảng 3.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A29`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.10. Tạo-hoặc-mở lại mục trống | 549–564 | 980 |
| 2 | `docs/phieu/P-A12-chuong-co-doc-trong.md` | Mục tiêu | 6–11 | 92 |
| 3 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 23–40 | 2.109 |

Ngoài bảng: Bàn giao của P-A03, P-A04 và P-A12 (chữ ký hàm, không mở lại mã, theo [phien-code.md](../quy-trinh/phien-code.md) §3); `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` và `0003_n3_soan_thao.sql` chỉ để tra cột.

## Mục tiêu

Bấm Thêm Truyện, Quyển, Chương hoặc Bản thảo khi chỗ chứa đã có một mục cùng loại còn trống thì nhận lại đúng mục đó, không tạo mục thứ hai. Kiểm bằng: gọi `lib_volume_create` hai lần liền với hai `op_id` khác nhau trên cùng Truyện → hai lần cùng `volume_id`, lần hai `reused = true`, bảng `volumes` có một dòng.

## Bất biến

1. **«Trống» là trạng thái dẫn xuất, không thêm cột.** Điều kiện từng loại theo [17 §6.10](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) dòng «Trống» (Chương cũng phải chưa lưu trữ và không rời mạch, cùng Quyển chứa nó). Thiếu một vế thì coi là không trống. Ví dụ: Quyển tên `''` nhưng có một Chương → không trống; Bản thảo mọi revision chỉ có dấu cách → trống; Bản thảo từng gõ «a» rồi xóa hết → không trống vì một revision đã có chữ. **Lịch sử đã dọn (15/12, TL):** revision sớm nhất còn lại của Doc có `parent_revision_id` khác rỗng mà revision cha không còn trong `doc_revisions` (DDL 0004 ghi cha là ID yếu, có thể đã dọn) → không trống, vì không còn chứng minh được mọi revision chỉ có khoảng trắng. Ví dụ: gõ «a», xóa hết, dọn lịch sử còn revision cuối (rỗng, cha đã dọn) → không trống; Bản thảo chưa dọn có revision đầu không cha → xét như thường.
2. **Kiểm và tạo trong cùng một giao dịch ghi.** Không đọc trạng thái ở giao dịch riêng rồi mới tạo. Ví dụ: hai cửa sổ cùng bấm Thêm Quyển trên Truyện chưa có Quyển → một Quyển; một bên nhận `reused = true`.
3. **Mở lại không ghi gì.** Không dòng đối tượng mới, không dòng sổ thao tác, không `structure.created`, không `doc.created`, không tiêu số Chương, không đổi `updated_utc_ms`. Ví dụ: `reused = true` → số dòng và số sự kiện không đổi.
4. **Gửi lại cùng `op_id`.** Lệnh đã *tạo mới*: trả đúng kết quả lần đầu (`reused = false`), kể cả khi mục đã được viết hay đổi tên ở giữa và sau khi đóng rồi mở lại kho; không tạo thêm mục. Lệnh đã *mở lại*: không để dấu vết (bất biến 3, không đổi DDL), nên gửi lại chạy lại phép kiểm: mục còn trống thì cùng mục, `reused = true`; mục đã được viết thì tạo mục mới, `reused = false`. Với Bản thảo, lần gửi lại chỉ so loại và ngữ cảnh, không so tên và ngôn ngữ. Ví dụ: lần đầu tạo mới, tác giả gõ chữ, gửi lại → cùng ID, `reused = false`, không Doc thứ hai; lần đầu mở lại Quyển trống, tác giả viết vào đó, gửi lại → Quyển mới.
5. **Mỗi loại một chỗ chứa riêng.** Truyện và Bản thảo độc lập: Thư viện. Quyển, Bản thảo trực tiếp trong Truyện, Chương ngoài Quyển: một Truyện. Chương trong Quyển: một Quyển. Bản thảo trong Quyển chưa có lệnh Thêm nên ngoài phiếu này (15/12, TL: tách phiếu riêng). Mục trống ở chỗ chứa khác không được nhận. Ví dụ: Truyện A có Quyển trống, Thêm Quyển ở Truyện B tạo Quyển mới.
6. **Dữ liệu cũ nhiều mục trống: nhận mục tạo gần nhất**, hòa thì theo khóa thứ tự; không dọn, không gộp. Ví dụ: ba Quyển trống → nhận Quyển tạo sau cùng; hai Quyển kia còn nguyên. **Chương là ngoại lệ:** chỉ nhận Chương trống khi nó là Chương cuối của mạch và nằm đúng chỗ chứa được yêu cầu; không thì tạo Chương mới ở cuối. Ví dụ: Chương 3 trống, tác giả đang viết Chương 6 → Thêm tạo Chương 7, Chương 3 còn nguyên.
7. **Chỉ lệnh Thêm áp quy tắc.** Nhân đôi, sao chép, dời, nhập gói, dựng lại và `lib_draft_to_chapter` không tự mở lại hay xóa mục trống. Ví dụ: nhập gói có Quyển trống → Quyển vào kho nguyên; Thêm Quyển sau đó nhận chính nó.
8. **Không tự xóa mục trống.** Thoát, đóng kho, dọn lịch sử, phục hồi không lưu trữ hay xóa mục trống; không thêm bước dọn nào. Ví dụ: tạo Quyển, đóng ứng dụng, mở lại → Quyển còn.

## Bảng ca

| # | Ca gốc | Thao tác | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|---|
| 1 | N2 | `lib_volume_create` trên Truyện chưa có Quyển | không ngắt | Tạo mới, `reused = false`, một dòng `volumes`, một `structure.created` |
| 2 | N2 | `lib_volume_create` lần hai, `op_id` khác, Quyển đầu còn trống | liền sau ca 1 | Cùng `volume_id`, `reused = true`, không dòng mới, không sự kiện mới |
| 3 | N2 | Đặt tên Quyển rồi `lib_volume_create` | tên khác `''` | Tạo Quyển mới, `reused = false` |
| 4 | N2 | Thêm Chương vào Quyển rồi `lib_volume_create` | Quyển đầu có một Chương | Tạo Quyển mới; Quyển đầu không còn trống |
| 5 | N2 | `lib_story_create` hai lần liền | `op_id` khác | Cùng `story_id`, `reused = true`; bản chụp mặc định N6 không ghi lần hai |
| 6 | N2 | Truyện đã có Wiki hoặc thiết lập riêng, rồi `lib_story_create` | Truyện đầu không còn trống | Tạo Truyện mới |
| 7 | N2, N3 | `lib_chapter_create` hai lần liền cùng chỗ chứa | Chương đầu có Doc trống | Cùng `chapter_id` và `doc_id`, `reused = true`; số Chương không tăng, không `doc.created` |
| 8 | N2, N3 | Gõ chữ vào Doc của Chương rồi `lib_chapter_create` | Doc có chữ | Tạo Chương mới đứng sau Chương cuối |
| 9 | N2 | `lib_chapter_create` ở Quyển B khi Chương cuối của mạch là Chương trống ở Quyển A | hai chỗ chứa | Tạo Chương mới ở Quyển B; Chương trống ở Quyển A còn nguyên |
| 10 | N3 | `ed_doc_create` bản thảo độc lập hai lần | Doc đầu chỉ có đoạn trống | Cùng `doc_id`, `reused = true`, không revision mới |
| 11 | N3 | Doc gõ «a» rồi xóa hết, rồi `ed_doc_create` | revision cũ có chữ | Tạo Bản thảo mới |
| 12 | N3 | Doc chỉ có dấu cách rồi `ed_doc_create` | revision toàn khoảng trắng | Nhận lại, `reused = true` |
| 13 | N3 | Bản thảo trống có ghi chú, neo, ghim hoặc phiên bản thứ hai | một trong bốn | Không còn trống; tạo Bản thảo mới |
| 14 | N6 | Hai cửa sổ cùng gọi Thêm Quyển | hai giao dịch chồng nhau | Một Quyển; một bên `reused = true` |
| 15 | N2 | Gửi lại cùng `op_id` sau khi viết vào mục vừa tạo | có viết giữa hai lần | Cùng ID, `reused` như lần đầu, không mục thứ hai |
| 16 | N2 | Gửi lại cùng `op_id` sau đóng, mở lại kho | mở lại kho | Cùng kết quả lần đầu |
| 17 | N8 | Ba Quyển trống cũ trong một Truyện, rồi `lib_volume_create` | dữ liệu cũ | Nhận Quyển tạo sau cùng; hai Quyển còn lại nguyên |
| 18 | N2 | Đóng kho khi có Truyện, Quyển, Bản thảo trống rồi mở lại | không viết gì | Cả ba còn nguyên |
| 19 | N8 | Kho dựng lại từ bộ tệp (P-A17) có Quyển trống | dựng lại kho | Quyển vào kho nguyên; `lib_volume_create` sau đó nhận chính nó |
| 20 | N2 | Mở lại Quyển trống (`reused = true`), không viết gì, gửi lại cùng `op_id` | mục còn trống | Cùng `volume_id`, `reused = true`, không dòng mới |
| 21 | N2 | Mở lại Quyển trống, viết vào Quyển (thêm Chương), gửi lại cùng `op_id` | mục đã được viết | Tạo Quyển mới, `reused = false`; Quyển cũ nguyên |
| 22 | N3 | `ed_doc_create` tạo Bản thảo, đặt tên, gửi lại cùng `op_id` | tên đã đổi | Cùng `doc_id`, `reused = false`, không `conflict.state` |
| 23 | N2 | Chương 3 trống nhưng Chương 6 là Chương cuối, rồi `lib_chapter_create` | Chương trống giữa mạch | Tạo Chương 7; Chương 3 nguyên; số Chương liền |
| 24 | N2 | Chương trống đã lưu trữ, hoặc nằm trong Quyển lưu trữ hay rời mạch, rồi `lib_chapter_create` | ba biến thể | Tạo Chương mới; Chương kia không được nhận |
| 25 | N3 | Gõ «a», xóa hết, dọn lịch sử còn revision cuối, rồi `ed_doc_create` | cha của revision còn lại đã dọn | Tạo Bản thảo mới |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (`story.rs`, `volume.rs`, `chapter.rs`, hàm dùng chung kiểm «trống» thêm tệp riêng) và `crates/lilikan-core/src/foundation/n3_editor/` (chỉ ca dùng kiểm Doc trống, tạo-hoặc-mở lại Bản thảo và nhận lần gửi lại `create_doc` chỉ so loại và ngữ cảnh; không đổi vòng ghi bản văn của P-A04). N2 đọc trạng thái trống của Doc qua ca dùng của N3, không đọc bảng `docs`, `doc_revisions` trực tiếp (một chủ ghi, một chủ đọc theo `so_chu_so_huu.toml`). Cần chạm chỗ khác: ghi lý do trong PR.

## Hợp đồng

Thêm `reused: bool` vào `LibStoryCreateRes`, `LibVolumeCreateRes`, `LibChapterCreateRes`, `EdDocCreateRes`. Không đổi tên lệnh, không mã lỗi mới. Mô tả bốn lệnh ở `lenh_nen_v0.toml` đã ghi quy tắc; kiểu TS sinh bằng `cargo test` (hoặc `python3 tools/gen_ts.py`) và phải commit. Không đổi DDL v0: nếu thấy cần cột hay bảng mới, dừng và hỏi TL.

## Điểm nối

- `P-A03` (Truyện, Quyển, Chương, đánh số) → sửa `story.rs`, `volume.rs` thêm bước kiểm trống trước khi chèn; giữ nguyên đường tạo mới.
- `P-A12` (Chương có Doc trống) → `lib_chapter_create` đã tạo Chương và Doc cùng giao dịch; thêm nhánh nhận lại Chương có Doc trống. Nhánh gửi lại theo `chapter_docs` đã có (`recorded`) vẫn chạy trước nhánh trống.
- `P-A04` (vòng ghi bản văn) → N3 thêm ca dùng đọc «Doc trống» và bản thảo trống cùng chỗ chứa; ca dùng chạy trong giao dịch của bên gọi.
- `lib_draft_to_chapter` → không đổi; bản thảo được dời thành Chương thì không còn là bản thảo trống của chỗ chứa cũ.
- Phiếu giao diện (mở sau): đọc `reused` để mở mục và báo nhẹ; không thuộc phiếu này.

## Dữ liệu

Không migration. Không cột cờ «trống». Trạng thái trống tính từ bảng đã có (`stories`, `volumes`, `chapters`, `chapter_docs`, `objects`, `docs`, `doc_revisions`, bảng ghi chú, neo, ghim, thiết lập theo phạm vi).

## Miền hỗ trợ

- Trong miền: kho đã qua migration hiện hành; mục tạo bằng bốn lệnh trên; kho dựng lại từ bộ tệp bằng P-A17.
- **Ngoài miền:** dữ liệu do công cụ ngoài ghi trực tiếp vào SQLite; tên mục `''` do cách khác ngoài lệnh tạo (không có ở v0).
- **Đã chốt (15/12, chủ dự án):**
  1. Giữ mục trống khi thoát; bấm Thêm mở lại mục trống cùng loại ở đúng chỗ chứa; mỗi loại một mục trống mỗi chỗ chứa.
  2. Chương cũng theo quy tắc (không chỉ Truyện, Quyển, Bản thảo).
  3. Dữ liệu cũ nhiều mục trống: nhận mục tạo gần nhất, không tự dọn.
- **Đã chốt (15/12, TL, chủ dự án đồng ý):**
  1. Lịch sử đã dọn làm mất dấu revision cũ thì coi Bản thảo là không trống (bất biến 1, ca 25).
  2. Thêm Bản thảo trong Quyển tách sang phiếu riêng; P-A29 chỉ áp quy tắc cho lệnh Thêm đang có, không đổi `EdDocCreateReq`.
  3. «Thiết lập riêng» của Truyện là dòng `scope_settings` có `target_kind = 'story'`; bản chụp mặc định lúc tạo là `story_received_defaults` (DDL 0007), không tính là thiết lập riêng.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến, ca đỏ và hồi quy ứng 25 ca, chỗ nghi ngờ (nhất là điều kiện «trống» của Truyện và Bản thảo)
- [x] Hàm kiểm trống dùng chung và ca dùng đọc Doc trống của N3; nhận lần gửi lại Bản thảo chỉ so loại và ngữ cảnh (ca 10–13, 22, 25)
- [x] `lib_volume_create`, `lib_story_create` (ca 1–6, 17, 18, 20)
- [x] `lib_chapter_create` (ca 7–9, 23, 24)
- [x] Đồng thời, gửi lại, mở lại kho (ca 14–16, 19–21)
- [x] Ghi Bàn giao (chữ ký hàm, điều kiện «trống» đã cài, chỗ lệch so với §6.10 nếu có)

## Nghiệm thu

- [x] 25 ca có bộ thử, chạy trên mã cũ trước khi sửa
- [x] Gọi bốn lệnh hai lần liền: số dòng và số sự kiện không đổi ở lần hai
- [x] Kiểu TS sinh ra đã commit; bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Giao diện (khóa dịch `t()`, thông báo «Đã mở lại …»); tự dọn hay gộp mục trống cũ; tạo Wiki, Ý tưởng, Timeline (cách tạo riêng); đổi DDL; đổi `lib_draft_to_chapter`; hộp chọn khi có nhiều mục trống; dòng sổ cho lần mở lại (cần migration đổi `structure_ops.op_kind`); ca nhập gói qua P-A25 (nối vào P-A25 hoặc phiếu sau khi P-A25 gộp); Thêm Bản thảo trong Quyển, gồm `volume_id` cho `ed_doc_create` và ghi vị trí qua N2 ([P-A30](P-A30-them-ban-thao-trong-quyen.md)).

## Bàn giao

- Đã đọc 6/6 mục bước + 3/3 mục phiếu. Đọc báo cáo vòng 1 và quyết định TL trên #247. Xem P-A30 và phần đổi quy trình ở #265 để xác định phạm vi. Tra đường đọc ngắt mềm, hàng ghi N1, bộ lệnh mẫu và fixture các ca 14, 18, 24. Đọc hai fixture nhập gói lỗi sau rebase để xác định vì sao thiếu ID thứ hai.
- Đã xong — Lịch sử chỉ chứa đoạn trắng, kể cả `hardBreak`, vẫn đủ điều kiện mở lại. Một revision có chữ hoặc mất cha vẫn loại Doc. Bản giả trả ID Truyện, Chương và Doc hiện có khi mở lại, giữ nguyên trạng thái lưu và giữ kết quả gửi lại lượt tạo. Mẫu cũ thiếu bằng chứng lịch sử thì tạo Chương mới. Ca 18 giữ ba mục trống ở hai Truyện theo ID. Ca 14 đợi cả hai lượt vào hàng ghi, ca 24 kiểm vòng đời ở đúng chỗ chứa và trong cả mạch. Ca 17 kiểm thời điểm tạo, khóa thứ tự, rồi ID, đều giảm dần.
- Kiểm — Hai ca Rust ngắt mềm, fixture ca 18 và ca Chromium B2 đỏ trước khi sửa. Ca 18 vẫn là hồi quy. Hai fixture P-A25 nay đặt tên mục đầu để lượt Thêm tạo ID thứ hai, giữ nguyên kiểm tra nhập gói. SQLite, hợp đồng, `tools/check_*.py`, pnpm, Node và 62 ca Chromium đạt. Ca đo dấu gõ khi đổi Doc của Tauri trượt hai lượt Rust song song, đạt khi chạy riêng và trong lượt chạy một luồng. CI hiện trên PR.
- Còn mở — Bản cập nhật §6.10 thuộc tài liệu TL, Thêm Bản thảo trong Quyển thuộc P-A30.
- Tiêu hao — 5 lượt tính cả phiên sửa vòng 1. Số đo hạn mức 5 giờ và đỉnh ngữ cảnh chưa có.

**Quyết định TL** — `contracts::doc_references` được đọc tham chiếu theo khóa ngoại và sổ chủ bảng trong giao dịch của bên gọi, kể cả mô-đun tắt. Các phép đọc nghiệp vụ đi qua chủ bảng. Giữ hạng Cơ chế. [Quyết định vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/247#issuecomment-7736216262)

**Câu hỏi cho chủ dự án** — Không có trong P-A29.
