# P-G34 · Nhập bản thảo: đọc Word, Markdown, văn bản thuần và tách Chương (lõi, chưa ghi kho)

- **Tạo lúc** 2026-12-30 14:30 (UTC+07:00)
- **Ảnh hưởng đến** Nhập bản thảo.
- **Bản sửa của** Không có. KHO-07; đặc tả 02/12 §6; thiết kế F8 mục 6; [đối chiếu mục đích 30/12 12:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1215-nhap-xuat.md), MD-148. Chủ dự án chốt 30/12 14:09 theo đề xuất: bản đầu có, bản nhỏ nhất. TL sửa 30/12 theo mô phỏng [#1428](https://github.com/nguyenvanhoang0/Lilikan/pull/1428). TL sửa 30/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1430.md). TL chốt 30/12 theo mô phỏng vòng 2 [#1442](https://github.com/nguyenvanhoang0/Lilikan/pull/1442).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N9) · **Mô phỏng** #1442 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A28](P-A28-nhap-goi-zip-doc-an-toan-va-tran-ti-le-nen.md), [P-B25](P-B25-editor-go-dinh-dang-dan-hoan-tac.md) đã gộp); **Mở khóa** [P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md)

## Mục lục đọc

**9 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G34`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 107–122 | 107–122 | 521 |
| 2 | `docs/thiet-ke/van-ban/F8-Ca-du-lieu-con-lai.md` | dòng 90–113 | 90–113 | 218 |
| 3 | `app/src/lib/editor/content-schema.json` | dòng 1–159 | 1–159 | 327 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/export/markdown.rs` | dòng 25–295 | 25–295 | 918 |
| 5 | `docs/phieu/P-A28-nhap-goi-zip-doc-an-toan-va-tran-ti-le-nen.md` | dòng 25–70 | 25–70 | 888 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/archive.rs` | dòng 67–156 | 67–156 | 319 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/legacy.rs` | dòng 37–54 | 37–54 | 78 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/limits.rs` | dòng 1–76 | 1–76 | 213 |
| 9 | `docs/phat-trien/hop-dong/loi.toml` | dòng 28–30 | 28–30 | 224 |

## Mục tiêu

Đưa vào tệp Word 60 Chương viết ba năm nay: lõi trả đúng 60 Chương theo thứ tự, mỗi Chương có tên, số tiếng, dòng đầu, chữ đậm nghiêng còn nguyên, kèm danh sách những gì không giữ được. Phiếu này chỉ **đọc và tách**, chưa ghi gì vào kho.

## Bất biến

1. **Không mất chữ.** Mọi chữ thấy được trong thân tệp nguồn đều nằm trong kết quả, đúng thứ tự; bộ thử so chữ trần hai bên. Thứ không giữ được dạng thì giữ chữ và kể ra. **Ngoại lệ, luôn kể ra:** nhãn số ở đầu tên («Chương 1:»), mục lục do Word tạo, đầu trang, chân trang.
2. Tệp nguồn chỉ đọc. Không tải gì qua mạng, không mở tệp mà tài liệu trỏ tới, không chạy macro.
3. Kết quả luôn hợp lệ với `content-schema.json`, mỗi khối có ID riêng.
4. Cùng một tệp, cùng cách tách thì ra cùng kết quả (trừ ID khối).
5. Tệp lạ, hỏng hay cố ý phá: báo lỗi có mã, không treo, không ngốn quá trần bộ nhớ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | `.docx` 60 Chương, tên đặt kiểu Heading 1 | 60 Chương; tên là chữ của đề mục **sau khi bỏ nhãn số**: «Chương 1: Cầu Bến Gió» thành «Cầu Bến Gió», vì app tự ghi số |
| 2 | Không dùng kiểu đề mục, chỉ gõ «Chương 1», «CHƯƠNG 12: Cầu Bến Gió», «Hồi thứ ba», «Chapter 4» thành một đoạn riêng | tách theo dòng đó; tên là phần sau số, không có thì trống. Câu văn thường bắt đầu bằng «Chương 5 của đời anh…» thì không tách |
| 3 | Heading 1 là «Quyển 1», «Phần hai»; Heading 2 là Chương | gợi ý: đề mục cấp 1 là Quyển, cấp 2 là Chương |
| 4 | Chữ trước Chương đầu tiên; tệp không có dấu hiệu Chương nào | thành một mục «Phần đầu», mặc định nhập thành **bản thảo** của Truyện để không chiếm số Chương; cả tệp là một Chương |
| 5 | Đậm, nghiêng, xuống dòng mềm, đề mục nhỏ trong Chương, dòng `***`, `* * *`, `---`, `#` đứng riêng | giữ; dòng ngăn thành dấu phân cảnh; đề mục nhỏ về hai cấp mà app có |
| 6 | Danh sách, bảng, chú thích cuối trang | danh sách: mỗi mục một đoạn, giữ số hay gạch đầu dòng; bảng: mỗi hàng một đoạn; chú thích: gom ở cuối Chương, có số. Kể số lượng |
| 7 | Ảnh, bình luận, hộp chữ, đầu trang, chân trang, phông, cỡ, màu | bỏ và kể: ảnh, bình luận ghi số lượng; **hộp chữ thì giữ chữ** |
| 8 | Theo dõi thay đổi | lấy bản sau khi nhận hết: chữ thêm có, chữ đã xóa không; kể ra |
| 9 | `.md` do Lilikan xuất ([P-A19](P-A19-xuat-chuong-markdown.md)); chọn nhiều tệp cùng lúc | nhiều tệp: mỗi tệp một Chương, tên từ dòng `#`, xếp theo **số** ở tên tệp (`2` trước `10`); `NT-` là ngoại truyện, xếp sau; `KS-`, `LT-` có cờ bỏ chọn sẵn và kể ra. Một tệp duy nhất có nhiều dòng `#`: tách như `.docx`. Xuất rồi nhập lại ra cùng nội dung; dòng «# Chương 26» do [P-G29](P-G29-tep-xuat-mang-so-chuong.md) ghi cho Chương chưa tên thì về lại chưa tên |
| 10 | `.txt` UTF-8, UTF-8 có BOM, UTF-16 có BOM; CRLF; đoạn cách nhau một dòng trống, hoặc mỗi dòng một đoạn, hoặc bị ngắt dòng cứng ở 80 cột | đọc đúng dấu; tự nhận cách chia đoạn; ngắt cứng thì nối lại |
| 11 | Bảng mã cũ TCVN3, VNI-Windows, hay Word dùng phông `.VnTime`, `VNI-Times` | **báo** «tệp dùng bảng mã cũ», không nhập chữ hỏng, không tự chuyển (chốt 11/12) |
| 12 | Chữ tổ hợp dấu rời (NFD) | chuẩn hóa về NFC như khi dán |
| 13 | `.doc` cũ, `.docx` có mật khẩu, tệp đổi đuôi, ZIP phình to, XML lồng sâu | `io.unreadable` kèm `detail.reason`: `legacy_doc`, `encrypted`, `wrong_format`, `limit`, `xml_depth`; câu nói cách làm tiếp (với `.doc`: mở bằng Word, lưu lại thành `.docx`) |
| 14 | 3.000 Chương, 5 triệu từ, mẫu dựng bằng mã với mỗi `w:r` khoảng 6 tiếng (phần chữ gần 300 MB) | dưới 10 giây ở bản phát hành; bộ nhớ dưới 2 lần phần chữ đọc ra |
| 15 | Mục lục ở đầu tệp: do Word tạo; gõ tay (các dòng «Chương N» liền nhau, giữa chúng không có chữ) | do Word tạo: bỏ và kể; gõ tay: không tách, **giữ** làm chữ thường của «Phần đầu» |
| 16 | Đề mục dài quá 200 ký tự | tên cắt còn 200, chữ đủ thành đoạn đầu của Chương |
| 17 | Tệp Word có 80 ảnh, 400 MB | nhập được: ảnh không đọc nên không tính vào trần |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (một thư mục mới cho đọc tệp rời) và bộ thử; `Cargo.toml`, `crates/lilikan-core/Cargo.toml`, `Cargo.lock` (`quick-xml`, đã có trong tệp khóa; phiếu cho phép); `docs/phat-trien/hop-dong/loi.toml` (chỉ thêm các lý do ở ca 13 vào mô tả `io.unreadable`; ca 11 dùng `io.legacy_encoding` sẵn có); `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (`goi.tep_roi_byte_toi_da` = 1 GiB, `goi.tep_roi_ti_le_toi_da` = 100, `goi.tep_roi_so_chuong_toi_da` = 5.000; phiếu cho phép); `app/public/licenses.json` nếu phép kiểm giấy phép đòi. Không migration, không lệnh.

## Hợp đồng

- Hàm đọc nhận `impl Read + Seek` và tên tệp (kèm hàm bọc cho đường dẫn), trả danh sách khối kèm báo cáo; hàm tách nhận danh sách khối và **cách tách** (theo đề mục cấp n, theo dòng «Chương N», theo ngắt trang, không tách), trả Quyển, Chương. Hai hàm rời nhau để đổi cách tách không phải đọc lại tệp.
- Lõi gợi ý sẵn một cách tách kèm số Chương mỗi cách cho ra.
- Loại Chương: «Ngoại truyện», «Phụ lục» ở đầu tên thì đánh dấu, việc dùng dấu đó ở P-G35.
- Kết quả có sẵn hai cờ cho [P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md): «Phần đầu» và «bỏ chọn sẵn». Đọc ZIP dùng lại phần duyệt mục lục an toàn ở `import/archive.rs`, tách khỏi `MANIFEST` và nhận trần truyền vào. Hai trần chỉ đếm **những phần thật sự đọc** (chữ, kiểu, chú thích), đọc theo luồng; ảnh không đọc, không đếm. Bộ đọc XML tắt thực thể ngoài.
- Trần 100:1 là số tạm: tệp Word sửa nhiều lần đã tới khoảng 21:1. Đo bằng ba tệp thật ở bộ mẫu, ghi ở Bàn giao.
- **Markdown tự viết,** không thêm thư viện: đúng tập mà `export/markdown.rs` sinh ra (đề mục, đậm nghiêng, dấu phân cảnh, ngắt dòng, `<br>`, `<!---->`, thực thể, ký tự thoát) cộng danh sách và `***`. Thứ ngoài tập giữ nguyên chữ.
- Đề mục còn lại trong Chương: cấp 1, 2 thành cấp 2; cấp 3 trở xuống thành cấp 3.
- Giữ kết quả bằng kiểu Rust, không bằng `serde_json::Value`.
- Mẫu thử: dựng `.docx` nhỏ bằng mã trong bộ thử, đúng cấu trúc Word sinh ra (chữ chia nhiều `w:r`, `w:proofErr`, kiểu thừa kế, tên kiểu tiếng Việt «Đầu đề 1»); kèm tối đa ba tệp thật dưới 50 KB xuất từ LibreOffice.
- Gạch chân, gạch ngang, liên kết giữ khi [P-F07](P-F07-gach-chan-gach-ngang-lien-ket.md) đã gộp; chưa thì giữ chữ và kể ra.
- Tỷ lệ nén tính trên byte nén của **các phần đọc**, không lấy cỡ cả tệp ZIP như `archive.rs` dòng 150. Mẫu ở ca 14 phải đa dạng chữ, để không vượt trần vì lặp.
- `tham_so_mac_dinh.toml` đang có PR khác sửa: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-13; tiếng Việt, Anh, Nhật, Hàn, Trung.
- **Ngoài miền:** `.doc`, `.odt`, `.rtf`, `.epub`, PDF; chuyển bảng mã cũ; lấy ảnh vào kho.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Đọc `.docx`, `.md`, `.txt`
- [x] Tách Chương
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; Bất biến 1 kiểm ở mọi mẫu.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1461 đã duyệt Đạt.

## Không làm

Ghi vào kho, lệnh Tauri, giao diện.

## Bàn giao

**Trạng thái:** đủ 17 ca, đã sửa theo báo cáo vòng 1, chờ duyệt vòng 2 ở PR #1461. Đã đọc 9/9.

- **Điểm nối cho P-G35** (`n1_vault/manuscript/`): `read_manuscript_file`, `read_manuscript` đọc tệp; `suggest_split`, `split`, `split_files` tách; `Manuscript::chapter_content` dựng cây nội dung **từng Chương**, mỗi lần gọi cấp ID mới. Chương có sẵn cờ `front_matter`, `unselected`. Báo cáo có hai phần: `Manuscript::report` và `Split::report`.
- **Bộ thử:** `manuscript/tests/`, chú thích đầu mỗi bộ ghi số ca. Bảng ca → bộ thử ở thân PR. Mẫu thật: ba tệp LibreOffice trong `tests/samples/`. **Chưa thử với tệp do chính Word lưu.**
- **Ca 14** (bản phát hành, máy ảo Linux 4 nhân): đọc và tách dưới 2 giây, bộ nhớ thêm khoảng 50 MB (trần của phiếu: 10 giây, 2 lần phần chữ). Bộ thử để `#[ignore]`, lệnh ở đầu `tests/scale.rs`; chưa đo trên Windows.
- **Tỷ lệ nén** của ba tệp thật: 8:1, 4:1, 4:1; mẫu ca 14 là 13:1. Trần 100:1 còn xa.
- **Dùng chung:** `import/archive.rs` tách phần duyệt thư mục ZIP khỏi `MANIFEST`, hành vi gói nhập không đổi.
- **Mở ngoài mục lục:** phần còn lại của `import/archive.rs`, `directory.rs`, `file_errors.rs` (dùng lại bộ đọc và ánh xạ lỗi); `word-count.ts` (đếm tiếng cùng quy tắc bản 1); P-G29, P-G35.
- **Chạm PR khác:** `tham_so_mac_dinh.toml` với #1365, #1409, #1423, #1433: bên gộp sau lấy `main`.
- **Sửa vòng 1:** 3 Chặn, 7 Nên sửa, 2 trong 3 gợi ý về mã. 11 bộ thử hồi quy viết trước, đều đỏ trên mã cũ (`cargo test -p lilikan-core --lib manuscript`: 42 đạt, 11 hỏng), nay xanh; bảng trả lời ở PR.
  - Bất biến 3: mọi khoảng trắng đầu chú thích, trải qua mấy nút cũng cắt; nút hết chữ thì bỏ.
  - Ngắt cứng: bề ngang là chỗ nhiều cặp dòng liền nhau cùng nói tới nhất, trong khoảng 40–120 cột, không còn là dòng dài nhất. Cận 40 giữ thơ không chấm câu khỏi bị nối.
  - Bất biến 5: kiểu và danh sách tính vào cùng trần bộ nhớ với các đoạn.
  - `words.rs` không đọc tệp ca của app nữa mà chép bảy ca, nên không phải sửa `tools/ci_scope.sh`.
- **Tiêu hao:** 2 phiên; không đo được % hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp nhất):

1. Độ sâu XML tối đa chưa có tham số; đang là hằng 256 ở `manuscript/limits.rs`. Có đưa vào `tham_so_mac_dinh.toml` không?
2. Đoạn trống giữa hai đoạn trong Word được giữ như trong tệp, chỉ dọn ở hai đầu Chương. Tác giả quen bấm Enter hai lần sẽ thấy dòng trống trong app. Có bỏ không?
3. Tách theo ngắt trang chỉ là một lựa chọn, không bao giờ được gợi ý sẵn.
4. Nhập nhiều tệp mà tệp không có dòng `#` hay «Chương N»: Chương chưa có tên, không lấy tên tệp.
5. «Phụ lục 1» không có tên riêng thì giữ nguyên làm tên, vì app không đánh số phụ lục. Chương tên «Phần hai», «Tập 3: Gió» cũng giữ cả nhãn.
6. Muốn Rust và app dùng chung tệp ca đếm tiếng thì thêm `word-count-cases.json` vào `tools/ci_scope.sh`; người làm không được sửa `tools/`. TL có muốn không?

**Đóng phiếu (TL, 30/12):** PR #1461 đã gộp vào `main` qua PR ghép #1572. Sáu câu ở Bàn giao đã trả lời ở PR; hai việc sang P-G35, P-F66.
