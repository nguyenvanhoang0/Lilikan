# P-A19 · Xuất Chương ra Markdown

- **Làn** A · **Bước** Đợt 2 (2c, làm sớm vì không phụ thuộc phiếu nào) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** P-T01, P-T03 (đã xong); **Mở khóa** P-B24 (lệnh xuất)

## Mục lục đọc

**6 mục · khoảng 5.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A19`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.1. Các phạm vi và gói trao đổi | 525–541 | 581 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.8. Văn bản Unicode và tiếng Việt: bất biến và bảng ca | 478–522 | 1.725 |
| 3 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | 2. Danh mục yêu cầu Writing Studio › dòng ED-07 | 32–32 | 90 |
| 4 | `app/src/lib/editor/content-schema.json` | toàn tệp | 1–159 | 327 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/jobs.rs` | toàn tệp | 1–256 | 813 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | toàn tệp | 1–409 | 1.511 |

Ngoài bảng: `docs/phat-trien/sqlite/danh_muc_ma.toml` mục `[n1.package]` (`export_format = ["package", "md"]`) và `docs/phat-trien/hop-dong/lenh_nen_v0.toml` dòng `vault_export` (adapter ở P-B24, không làm ở đây).

## Mục tiêu

Tác giả xuất một Chương, một Quyển hoặc cả Truyện ra các tệp Markdown UTF-8 đọc được ngoài Lilikan, đúng thứ tự Chương, đúng bản chính tại một mốc, chạy như việc nền có tiến độ và thử lại không tạo tệp trùng. Kiểm bằng: xuất Truyện mẫu 3 Chương rồi so từng tệp với đáp án tính sẵn byte-từng-byte.

## Cách biểu diễn (đã chốt 12/12, TL; chủ dự án có thể đổi trước khi giao)

Cây nội dung của editor hiện chỉ có `paragraph`, `heading` (cấp 2, 3), `sceneBreak`, `hardBreak` và hai dấu `bold`, `italic` (xem `content-schema.json`). Đặc tả ED-07 để mở cách biểu diễn; TL chốt cho đúng phạm vi đó:

| Nút | Markdown | Ví dụ |
|---|---|---|
| Tên Chương | một dòng `# <tên>` đầu tệp, sau là dòng trống | `# Chương 1 · Ra khơi` |
| `paragraph` | văn bản của đoạn, kết thúc bằng một dòng trống | `Ren trả kiếm.` |
| `heading` cấp 2, 3 | `##`, `###` rồi dấu cách | `## Cảnh đầu` |
| `sceneBreak` | một dòng `* * *` giữa hai dòng trống | `* * *` |
| `hardBreak` | dấu `\` rồi xuống dòng khi hai dòng cùng đoạn đều có nội dung. Dùng `<br>` tĩnh ở đề mục, đầu/cuối khối hoặc cạnh dòng trống | `## Đầu<br>Sau` |
| `bold`, `italic`, cả hai | `**x**`, `*x*`, `***x***` | `**Ren**` |
| Ký tự đặc biệt của Markdown | thêm `\` trước `\ * _ [ ] < > `` và trước `#`, `-`, `+`, `1.` đầu dòng | `\*` |
| Chữ Unicode | giữ nguyên byte đã lưu (không đổi NFC, NFD; theo quyết định P-T03 dán giữ nguyên byte) | `ấ` NFD vẫn NFD |
| Tệp | UTF-8 không BOM, xuống dòng `\n`, kết thúc bằng đúng một `\n` | |

Ảnh, bảng, liên kết, gạch chân: **ngoài miền** vì editor v0 chưa có nút đó; khi editor thêm, phiếu của nút đó thêm hàng vào bảng này. Tab và dấu cách ở biên dòng dùng `&#9;` và `&#32;` để bộ đọc CommonMark giữ đúng ký tự. Dấu `*` hay `_` trong chữ được thoát bằng `\`. Dấu nhấn sát biên dùng chú thích rỗng khi một trong hai quy tắc phân loại ký tự yêu cầu. CommonMark 0.31.2 tính cả nhóm dấu câu và ký hiệu Unicode. Bộ đọc Python ghim dùng quy tắc phân loại cũ. [Quyết định sau duyệt vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/169#issuecomment-7663854739) Các ngắt biểu diễn bằng `<br>` cần trình đọc cho phép HTML nội tuyến. [Quyết định sau duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/169#issuecomment-7644395670)

## Bất biến

1. **Một mốc, một bản.** Chốt trước khi chuyển đổi: thứ tự `chapter_placements`, vai trò Doc, ngôn ngữ và `revision_id` cụ thể; đổi bản chính trong lúc xuất không đổi kết quả (17 §7.1). Ví dụ: xuất Chương ở revision 12 trong lúc đổi bản chính sang revision 20 → tệp ra nội dung 12.
2. **Đúng thứ tự.** Tệp được đánh số theo vị trí hiển thị của Chương trong phạm vi; Chương Lưu trữ không xuất trừ khi chọn. Ví dụ: 3 Chương vị trí 1, 2, 3 → `001-…md`, `002-…md`, `003-…md`. Số ở tên tệp đổi theo [P-G29](P-G29-tep-xuat-mang-so-chuong.md): là số Chương trong Truyện, không theo phạm vi xuất.
3. **Tên tệp an toàn trên Windows.** Tên lấy từ tên Chương, bỏ `\ / : * ? " < > |`, cắt khoảng trắng đầu cuối, bỏ dấu chấm cuối, thay tên dành riêng (`CON`, `NUL`, `COM1`…) bằng tên có hậu tố `_`, cắt để đường dẫn đầy đủ không quá 240 đơn vị UTF-16, giữ tiếng Việt có dấu; tên rỗng thì dùng `Chương`. Ví dụ: `Chương 2: Ra khơi?` → `002-Chương 2 Ra khơi.md`.
4. **Thử lại không nhân đôi.** Cùng `job_id` và phạm vi: kiểm tệp đã công bố của lượt trước (tên và băm), dùng lại tệp đúng, ghi tiếp tệp thiếu; không tạo `…(1).md`. Ví dụ: ngắt sau tệp 2 trong 3 → chạy lại ghi tệp 3, tệp 1, 2 giữ nguyên.
5. **Ghi bằng tệp tạm rồi đổi tên.** Mỗi tệp ghi vào `.tmp` cùng thư mục rồi đổi tên; ngắt giữa chừng không để tệp dở mang tên đích. Ví dụ: ngắt giữa lúc ghi tệp 3 → không có `003-….md`, có thể có một `.tmp` được dọn ở lượt sau.
6. **Tiến độ đi cùng lô đã commit** (theo `jobs.rs`): số mục = số tệp đã công bố. Ví dụ: 3 tệp xong → `item_count` 3, pha `done`.
7. **Văn bản không đổi nghĩa.** Xuất rồi đọc lại bằng bộ phân tích CommonMark trả đúng văn bản gốc (kể cả `*`, `_`, `#` đầu dòng, `\`, ký tự ngoài mặt phẳng cơ bản). Ví dụ: `2*3 = 6_` trong đoạn → `2\*3 = 6\_` và đọc lại ra `2*3 = 6_`.

## Bảng ca

| # | Đầu vào | Kết quả bắt buộc |
|---|---|---|
| 1 | Doc: đoạn `Ren trả kiếm.` | Tệp `# <tên>` + dòng trống + `Ren trả kiếm.` + `\n` |
| 2 | Đoạn có `bold` trên `Ren`, `italic` trên `kiếm`, cả hai trên `thành` | `**Ren** trả *kiếm* ***thành***` |
| 3 | Đoạn có `hardBreak` giữa hai dòng | `dòng một\` rồi dòng hai trong cùng đoạn |
| 4 | `sceneBreak` giữa hai đoạn | `* * *` giữa hai dòng trống |
| 5 | `heading` cấp 2 và 3 | `## …`, `### …` |
| 6 | Đoạn `2*3 = 6_ #1 - a` | `2\*3 = 6\_ #1 - a` (chỉ thoát chỗ cần) và `# ` đầu dòng thoát thành `\#` |
| 7 | Chữ `ấ` NFD và `ấ` NFC trong cùng Chương | Hai dạng giữ nguyên byte khác nhau |
| 8 | 3 Chương, xuất cả Truyện | 3 tệp đánh số 001–003 theo thứ tự hiển thị, đúng đáp án tính sẵn |
| 9 | Chương Lưu trữ, không chọn | Không xuất; chọn "gồm Lưu trữ" thì xuất |
| 10 | Tên Chương `Chương 2: Ra khơi?` | `002-Chương 2 Ra khơi.md` |
| 11 | Hai Chương trùng tên | Số thứ tự phân biệt; không ghi đè |
| 12 | Ngắt sau tệp 2 trong 3, chạy lại cùng `job_id` | Tệp 1, 2 giữ nguyên (băm không đổi), ghi tệp 3; không tệp trùng |
| 13 | Đổi bản chính trong lúc xuất | Nội dung theo mốc đã chốt lúc bắt đầu |
| 14 | Hủy ở biên tệp | `op.cancelled`; chạy lại tiếp được |
| 15 | Đường dẫn đích quá dài sau khi ghép tên | Tên bị cắt theo bất biến 3; không lỗi |
| 16 | Thư mục đích không ghi được | Lỗi `io.permission`; không tạo tệp nào |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/export/` (mô-đun mới: bộ chuyển cây sang Markdown, đặt tên tệp, việc xuất) và bộ thử; một dòng khai báo mô-đun trong `n1_vault/mod.rs`. Không chạm `src-tauri/`, `app/`, migration, `n1_vault/package/` (P-A15 làm song song), `n2_library/` (chỉ đọc qua API có sẵn).

## Hợp đồng

Không đổi: lệnh `vault_export`, mã `export_format = md`, mã lỗi `io.permission`, `io.disk_full`, `op.cancelled` đã có. Lõi nhận phạm vi và thư mục đích, trả `job_id` qua `jobs.rs`; adapter ở P-B24.

## Dữ liệu

Không migration. Đọc `workspace.sqlite3`; ghi tệp ở thư mục đích do tác giả chọn; ghi `op_jobs`, `op_item_results` qua `jobs.rs`.

## Miền hỗ trợ

- Trong miền: chữ Việt có dấu NFC và NFD, emoji ghép ZWJ, khoảng trắng không ngắt (theo bộ `unicode_mau.json`); tên Chương có ký tự cấm của Windows; Truyện cỡ tiểu thuyết.
- **Ngoài miền:** ảnh, bảng, liên kết, gạch chân (editor chưa có); DOCX, PDF, HTML, EPUB; lỗi hệ tệp thật (đầy ổ, khóa tệp, đường dẫn quá 260 ký tự) ngoài việc cắt tên: ánh xạ lỗi do P-A21, kiểm ở phiếu dùng lớp giả lập đó; OneDrive, Dropbox; ổ mạng.

## Tiến độ

- [x] Bộ chuyển cây → Markdown (ca 1–7)
- [x] Đặt tên và đánh số tệp (ca 8–11, 15)
- [x] Việc xuất: mốc, tiến độ, thử lại, hủy (ca 12–14, 16)
- [x] Đáp án tính sẵn bằng Python độc lập (không dùng mã Rust để tạo đáp án)
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] 16 ca của Bảng ca đều có bộ thử; đáp án do tập lệnh Python độc lập tính
- [x] Xuất Truyện mẫu ba Chương khớp từng byte với đáp án
- [x] Bộ đọc CommonMark trong bộ thử Python xác nhận chữ gốc ở ca 6, cấu trúc ngắt dòng, dấu nhấn sát NFD và khoảng trắng ở biên. Ca dấu nhấn sát emoji ZWJ được đọc bằng cả Python CommonMark và Pandoc
- [ ] **Người kiểm:** mở một tệp xuất trên Windows bằng Notepad và một trình đọc Markdown, chữ Việt không vỡ dấu (chờ người kiểm)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (xem CI trên PR)
  - Không tick lúc đóng phiếu; PR đã gộp vào `main` sau khi CI chạy, không đối chiếu lại từng lượt (rà 16/12).

## Không làm

Lệnh Tauri và hộp chọn thư mục (P-B24); nhập Markdown và ca "xuất rồi nhập" (phiếu nhập tệp riêng, xem [miền hỗ trợ P-A18](P-A18-nhap-goi-co-xem-truoc.md#miền-hỗ-trợ)); gói thư mục `readable/` trong gói sao lưu (P-A15 quyết có ghi hay không); định dạng khác Markdown; ảnh và bảng.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 6/6 mục phiếu. Đọc thêm Cách biểu diễn và Bàn giao của P-A19, CommonMark 0.31.2 §2.1 để đối chiếu quyết định về phân loại ký hiệu.
- **Đã xong** `ba82d05` giữ đúng chữ và nút nghiêng ở cả bốn biên emoji ZWJ qua hai bộ đọc. Dấu phân cách theo hợp hai quy tắc mở/đóng. Các ca NFD hai chiều, ngắt dòng, khoảng trắng và tên tệp tiếp tục được kiểm.
- **Kiểm** `cargo test -p lilikan-core review_preserves_emoji_next_to_emphasis --lib` đỏ trước khi sửa. Pandoc đọc tệp xuất thật và hiện dấu sao ở hai biên emoji. Sau sửa, `tests/expected.py --test` đạt 26 ca xuất, đọc đúng bằng Python `commonmark==0.9.1` và Pandoc 3.1.11.1. Các lệnh AGENTS.md đạt tại máy.
- **Tự kiểm §4** Đã rà báo cáo mới nhất và quyết định của chủ dự án. Ca đỏ qua lưu, chốt việc, xuất và đọc lại. Sửa ở quy tắc tách biên cho hai bộ đọc. Ca mới phủ biên mở, biên đóng và khoảng trắng kề.
- **Còn mở** Ca mở Notepad và trình đọc Markdown trên Windows chờ người kiểm. Lõi cần từ chối đích OneDrive/Dropbox đã nhận diện trước P-B24 (MHT-09, 17 §7.5). Đợt dọn TL theo dõi truy vấn N2 và việc nối bước CommonMark vào CI. Ca xuất rồi nhập lại thuộc phiếu nhập tệp riêng.
- **Tiêu hao** 3 phiên. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không có số đo.

**Câu hỏi cho chủ dự án**

- Chương cũ thiếu Doc chính hiện trả `notfound.object` trước khi ghi. Có giữ cách báo này cho adapter P-B24 không?
