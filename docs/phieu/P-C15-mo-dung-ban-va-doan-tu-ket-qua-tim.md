# P-C15 · Mở đúng bản và đoạn từ kết quả tìm

- **Làn** C · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** [P-C12](P-C12-tim-co-dau-khong-dau-dung-unicode.md), [P-D04](P-D04-bo-truy-van-tim-mau.md); **Mở khóa** P-B27, P-B29

## Mục lục đọc

**4 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C15`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.2. Kho chỉ mục tách khỏi kho nghiệp vụ | 329–349 | 810 |
| 2 | `docs/phieu/P-C12-tim-co-dau-khong-dau-dung-unicode.md` | Bất biến | 25–33 | 336 |
| 3 | `docs/phieu/P-D04-bo-truy-van-tim-mau.md` | Nội dung cần làm | 21–28 | 154 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | toàn tệp | 1–313 | 1.235 |

## Mục tiêu

Từ một kết quả tìm (Doc, bản, đoạn, offset), lõi trả đúng **đích mở**: bản chính hoặc bản cũ (có kèm `rev`), đoạn và vị trí trong bản đó, hoặc một lý do cụ thể khi đích không còn (Doc đã xóa mềm, bản đã bị dọn, đoạn đã đổi). Kiểm bằng truy vấn mẫu của P-D04: đích mở của mỗi kết quả trỏ đúng chữ khớp.

## Nội dung cần làm

1. Hàm lõi `resolve_search_target` trong `n5_search/` có chữ ký `resolve_search_target(vault: &Vault, hit: &SearchHit, version: SearchTargetVersion) -> Result<ResolvedSearchTarget, AppError>` (`n5_search/target.rs` trên main): `SearchHit` mang ngữ cảnh, Doc, ID revision, khóa đoạn và vùng khớp UTF-16 của kết quả tìm, `SearchTargetVersion` là lựa chọn bản cần mở. Đọc từ một ảnh chụp chỉ đọc của Workspace và trả `ResolvedSearchTarget { doc_id, revision_id, position, status }` (sửa tên trường 16/12 theo mã đã gộp).
2. Khi yêu cầu mở bản chính đã đổi, trả `da_doi` kèm vị trí của cùng chữ trong đoạn gốc được nhận diện ở bản chính, hoặc đầu Doc nếu thiếu căn cứ.
3. Ca với offset UTF-16 đúng khi đoạn chứa cặp thay thế và ZWJ.
4. Bộ thử dùng `kho_mau.json` và `truy_van_mau.json` của P-D04.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` (tệp mới) và bộ thử. Dùng API đọc N4 đã có trong phần nền. Không chạm `src-tauri/`, `app/`, migration hoặc hợp đồng đọc giữa các mô-đun.

## Hợp đồng

Trạng thái đích mở dùng `[n5.search].target_status` trong [danh mục mã](../phat-trien/sqlite/danh_muc_ma.toml). API này thuộc lõi Rust. P-B27/P-B29 nối giao diện theo phiếu tương ứng.

### Đã chốt (14/12, TL)

- **Chọn bản cần mở.** Điểm nối P-C12 là `SearchHit` của Doc: `context_id`, `source_id` là ID Doc, `revision_id`, `segment_key` và `match_utf16`. Mặc định mở đúng mốc trong hit. Chỉ theo tip bản chính khi bên gọi chọn chế độ đó. Ví dụ hit ở mốc 41, tip đã ở 42, cả hai còn đọc được → mở mặc định trả `khop` ở 41. Yêu cầu mở tip trả `da_doi` ở 42.
- **Đọc đúng ngữ cảnh.** Dùng `n4_versions::find_revision` và `read_content` để đọc mốc theo ID, `read_main_tip` để lấy tip khi được yêu cầu. Kiểm Doc thuộc ngữ cảnh hiện hành và mốc trỏ đúng Doc/ngữ cảnh trước khi đọc nội dung. Doc dời từ A sang B → hit ở B được xử lý theo B. Gửi hit cũ còn trỏ A khi Doc đã rời A, hoặc gửi mốc của Doc khác → `notfound.object`. Phép đọc thuộc phần nền và dùng cùng kết nối Workspace.
- **Vị trí theo MHT-12.** Dùng cả hai biên `[đầu, cuối)` của vùng khớp từ P-C12 trên đoạn trong revision gốc. Lấy biên đầu làm offset mở. Ví dụ chữ `X` trong `👩‍💻X` ở `[5,6)`. MHT-12 áp dụng cả NFD, dấu chồng, ZWJ, cặp thay thế và ngắt dòng hợp lệ. Kết quả khớp tiêu đề có khóa đoạn rỗng và mở đầu Doc. Vùng khớp được truyền cho đoạn phải có `đầu < cuối` và cả hai biên cụm hợp lệ, sai biên trả `input.invalid`.
- **Dời vị trí khi mở tip đã đổi.** Lấy đúng chữ từ vùng khớp của mốc nguồn còn đọc được. Tìm trong chính đoạn có cùng ID ổn định ở tip, so tương đương NFC và giữ chữ hoa, dấu khi đối chiếu. Chỉ nhận lượt khớp có cả hai biên trên cụm ký tự. Văn bản lưu và offset trả về dùng dạng gốc của tip. Nếu cùng chữ chuyển từ offset 5 sang 8 thì trả 8. Nếu có nhiều chỗ trúng, lấy offset gần offset cũ nhất, hòa thì chọn biên đầu nhỏ hơn. Thiếu đoạn, thiếu mốc nguồn hoặc mất chữ thì `da_doi` và mở đầu Doc.
- **Đích không còn.** Doc đã xóa mềm trong ngữ cảnh hợp lệ trả `bi_xoa`. Khi yêu cầu đúng revision trong hit của Doc đang hoạt động nhưng mốc đã bị dọn, trả `ban_cu_da_don`. Cả hai trả trạng thái kèm ID Doc và không có revision hay vị trí mở. Đầu Doc là vị trí mặc định của một revision còn đọc được, kể cả khi không có vùng khớp.
- **Mốc ngữ cảnh cũ sau khi dời Doc (chốt 14/12, theo duyệt vòng 1 #226).** Giữ cách từ chối: khi Doc đã dời sang B và đường nối từ tip ở B tới mốc cũ bị đứt vì mốc trung gian đã dọn (ví dụ hit ở mốc 41 của A, mốc tự lưu 42 đã dọn, tip ở B là 43), lõi trả `notfound.object`, không mở 41 từ B. Lý do: `doc_revisions.context_id` cố định theo ngữ cảnh đã ghi, `parent_revision_id` là ID yếu cho phép dọn, `doc_pins` không mang ngữ cảnh đích, và chưa có bảng dấu nguồn của lần dời (17 §2.3 nhắc ghi dấu nguồn hai bên nhưng DDL v0 chưa có). v0 cũng chưa có thao tác dời Doc giữa hai Truyện (P-C12). Mở lại câu này khi viết phiếu thao tác dời Doc: phiếu đó ghi dấu nguồn bền, rồi mới quyết định cho mở mốc cũ qua dấu nguồn, và khi ấy cân nhắc trả `ban_cu_da_don` thay vì `notfound.object` cho trường hợp mốc còn nhưng mất đường nối.

## Dữ liệu

Không migration; chỉ đọc.

## Miền hỗ trợ

- Trong miền: Doc có bản chính và bản cũ; đoạn tiếng Việt NFC, NFD và dạng trộn theo [MHT-12](../quy-trinh/mien-ho-tro.md#mht-12); Doc đã dời hoặc xóa mềm.
- **Ngoài miền:** mở bản cũ đã bị dọn theo giữ lịch sử (chỉ báo `ban_cu_da_don`); giao diện cuộn và đánh dấu (P-B27).

## Tiến độ

- [x] Kế hoạch (ca, mã `trang_thai`)
- [x] `resolve_search_target`, ca khớp và đã đổi
- [x] Ca xóa mềm, bản cũ đã dọn, offset UTF-16
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Mọi truy vấn mẫu của P-D04 có đích mở đúng chữ
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh ([CI của PR #226](https://github.com/nguyenvanhoang0/Lilikan/pull/226/checks))

## Không làm

Lệnh Tauri và điều hướng (P-B27, P-B29); tìm mới (P-C12); sửa hợp đồng đọc của mô-đun.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 4/4 mục phiếu, 5/5 mục tiếp tục và 1/1 mục `ma-rust`. Đọc thêm danh sách tự duyệt L2, mẫu PR và quyết định TL #229, #226. Tra N4, phần đọc Workspace và DDL đầu Doc để xác minh ngữ cảnh, vòng đời và lịch sử mốc. Tra N5 `doc.rs`, bộ thử P-C12 và bộ mẫu P-D04 để dựng ca cùng đường tìm thật.
- **Đã xong** `resolve_search_target` mở mốc trong hit hoặc tip bản chính theo lựa chọn. Khi tip đổi, dò cùng chữ theo NFC trong đoạn cùng ID, trả vị trí UTF-16 của bản gốc. Phân biệt Doc xóa mềm, mốc đã dọn và đích sai ngữ cảnh. Các commit mã kết thúc ở `b95fd92`.
- **Kiểm** Bảy ca đỏ trên đường đọc tip cũ và hai ca tái hiện bổ sung đã xanh. 10 ca Rust của P-C15 đạt, gồm 52 truy vấn P-D04. `quick_check.py` 6/6. Bộ đầy đủ `AGENTS.md`, bộ tìm mẫu và các kiểm tra pnpm đều đạt. Một ca ghi hoạt động Tauri đỏ lần đầu, đạt khi chạy riêng và khi chạy lại toàn bộ `cargo test`.
- **Còn mở** Duyệt PR #226. P-B27 và P-B29 nối IPC và điều hướng.
- **Tiêu hao** Hai phiên. Không có số đo % hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

Không còn. Câu hỏi về mốc 41, 42 sau khi dời Doc đã chốt ngày 14/12 (xem mục Đã chốt): giữ từ chối ở v0, quyết định lại ở phiếu thao tác dời Doc.
