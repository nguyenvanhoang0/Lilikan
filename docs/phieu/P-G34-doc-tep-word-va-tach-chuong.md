# P-G34 · Nhập bản thảo: đọc Word, Markdown, văn bản thuần và tách Chương (lõi, chưa ghi kho)

- **Tạo lúc** 2026-12-30 14:30 (UTC+07:00)
- **Ảnh hưởng đến** Nhập bản thảo.
- **Bản sửa của** Không có. KHO-07; đặc tả 02/12 §6; thiết kế F8 mục 6; [đối chiếu mục đích 30/12 12:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1215-nhap-xuat.md), MD-148. Chủ dự án chốt 30/12 14:09 theo đề xuất: bản đầu có, bản nhỏ nhất.

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N9) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A28](P-A28-nhap-goi-zip-doc-an-toan-va-tran-ti-le-nen.md), [P-B25](P-B25-editor-go-dinh-dang-dan-hoan-tac.md) đã gộp); **Mở khóa** [P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md)

## Mục lục đọc

**5 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G34`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 107–122 | 107–122 | 521 |
| 2 | `docs/thiet-ke/van-ban/F8-Ca-du-lieu-con-lai.md` | dòng 90–113 | 90–113 | 218 |
| 3 | `app/src/lib/editor/content-schema.json` | dòng 1–150 | 1–150 | 314 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/export/markdown.rs` | dòng 25–246 | 25–246 | 733 |
| 5 | `docs/phieu/P-A28-nhap-goi-zip-doc-an-toan-va-tran-ti-le-nen.md` | dòng 25–70 | 25–70 | 888 |

## Mục tiêu

Đưa vào tệp Word 60 Chương viết ba năm nay: lõi trả đúng 60 Chương theo thứ tự, mỗi Chương có tên, số tiếng, dòng đầu, chữ đậm nghiêng còn nguyên, kèm danh sách những gì không giữ được. Phiếu này chỉ **đọc và tách**, chưa ghi gì vào kho.

## Bất biến

1. **Không mất chữ.** Mọi chữ thấy được trong thân tệp nguồn đều nằm trong kết quả, đúng thứ tự; bộ thử so chữ trần hai bên. Thứ không giữ được dạng thì giữ chữ và kể ra.
2. Tệp nguồn chỉ đọc. Không tải gì qua mạng, không mở tệp mà tài liệu trỏ tới, không chạy macro.
3. Kết quả luôn hợp lệ với `content-schema.json`, mỗi khối có ID riêng.
4. Cùng một tệp, cùng cách tách thì ra cùng kết quả (trừ ID khối).
5. Tệp lạ, hỏng hay cố ý phá: báo lỗi có mã, không treo, không ngốn quá trần bộ nhớ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | `.docx` 60 Chương, tên đặt kiểu Heading 1 | 60 Chương, tên đúng chữ của đề mục |
| 2 | Không dùng kiểu đề mục, chỉ gõ «Chương 1», «CHƯƠNG 12: Cầu Bến Gió», «Hồi thứ ba», «Chapter 4» thành một đoạn riêng | tách theo dòng đó; tên là phần sau số, không có thì trống. Câu văn thường bắt đầu bằng «Chương 5 của đời anh…» thì không tách |
| 3 | Heading 1 là «Quyển 1», «Phần hai»; Heading 2 là Chương | gợi ý: đề mục cấp 1 là Quyển, cấp 2 là Chương |
| 4 | Chữ trước Chương đầu tiên; tệp không có dấu hiệu Chương nào | thành một mục «Phần đầu», mặc định giữ; cả tệp là một Chương |
| 5 | Đậm, nghiêng, xuống dòng mềm, đề mục nhỏ trong Chương, dòng `***`, `* * *`, `---`, `#` đứng riêng | giữ; dòng ngăn thành dấu phân cảnh; đề mục nhỏ về hai cấp mà app có |
| 6 | Danh sách, bảng, chú thích cuối trang | danh sách: mỗi mục một đoạn, giữ số hay gạch đầu dòng; bảng: mỗi hàng một đoạn; chú thích: gom ở cuối Chương, có số. Kể số lượng |
| 7 | Ảnh, bình luận, hộp chữ, đầu trang, chân trang, phông, cỡ, màu | bỏ và kể: ảnh, bình luận ghi số lượng; **hộp chữ thì giữ chữ** |
| 8 | Theo dõi thay đổi | lấy bản sau khi nhận hết: chữ thêm có, chữ đã xóa không; kể ra |
| 9 | `.md` do Lilikan xuất ([P-A19](P-A19-xuat-chuong-markdown.md)); chọn nhiều tệp cùng lúc | mỗi tệp một Chương, tên từ dòng `#`; xếp theo số ở tên tệp; xuất rồi nhập lại ra cùng nội dung |
| 10 | `.txt` UTF-8, UTF-8 có BOM, UTF-16 có BOM; CRLF; đoạn cách nhau một dòng trống, hoặc mỗi dòng một đoạn, hoặc bị ngắt dòng cứng ở 80 cột | đọc đúng dấu; tự nhận cách chia đoạn; ngắt cứng thì nối lại |
| 11 | Bảng mã cũ TCVN3, VNI-Windows, hay Word dùng phông `.VnTime`, `VNI-Times` | **báo** «tệp dùng bảng mã cũ», không nhập chữ hỏng, không tự chuyển (chốt 11/12) |
| 12 | Chữ tổ hợp dấu rời (NFD) | chuẩn hóa về NFC như khi dán |
| 13 | `.doc` cũ, `.docx` có mật khẩu, tệp đổi đuôi, ZIP phình to, XML lồng sâu | mỗi loại một lỗi, câu nói cách làm tiếp (với `.doc`: mở bằng Word, lưu lại thành `.docx`) |
| 14 | 3.000 Chương, 5 triệu từ | dưới 10 giây ở bản phát hành; bộ nhớ dưới 5 lần cỡ tệp đã giải nén |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (một thư mục mới cho đọc tệp rời) và bộ thử; `Cargo.toml`, `Cargo.lock` (`quick-xml`, đã có trong tệp khóa; phiếu cho phép); `docs/phat-trien/hop-dong/loi.toml` (mã lỗi của ca 11, 13; phiếu cho phép); `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (`goi.tep_roi_byte_toi_da` = 100 MiB sau giải nén, `goi.tep_roi_so_chuong_toi_da` = 5.000); `app/public/licenses.json` nếu phép kiểm giấy phép đòi. Không migration, không lệnh.

## Hợp đồng

- Hàm đọc nhận byte và tên tệp, trả danh sách khối kèm báo cáo; hàm tách nhận danh sách khối và **cách tách** (theo đề mục cấp n, theo dòng «Chương N», theo ngắt trang, không tách), trả Quyển, Chương. Hai hàm rời nhau để đổi cách tách không phải đọc lại tệp.
- Lõi gợi ý sẵn một cách tách kèm số Chương mỗi cách cho ra.
- Loại Chương: «Ngoại truyện», «Phụ lục» ở đầu tên thì đánh dấu, việc dùng dấu đó ở P-G35.
- Đọc ZIP dùng lại phần đọc an toàn của gói. Bộ đọc XML tắt thực thể ngoài.
- Mẫu thử: dựng `.docx` nhỏ bằng mã trong bộ thử, đúng cấu trúc Word sinh ra (chữ chia nhiều `w:r`, `w:proofErr`, kiểu thừa kế, tên kiểu tiếng Việt «Đầu đề 1»); kèm tối đa ba tệp thật dưới 50 KB xuất từ LibreOffice.
- Gạch chân, gạch ngang, liên kết giữ khi [P-F07](P-F07-gach-chan-gach-ngang-lien-ket.md) đã gộp; chưa thì giữ chữ và kể ra.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-13; tiếng Việt, Anh, Nhật, Hàn, Trung.
- **Ngoài miền:** `.doc`, `.odt`, `.rtf`, `.epub`, PDF; chuyển bảng mã cũ; lấy ảnh vào kho.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Đọc `.docx`, `.md`, `.txt`
- [ ] Tách Chương
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; Bất biến 1 kiểm ở mọi mẫu.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Ghi vào kho, lệnh Tauri, giao diện.

## Bàn giao

Điền trước khi mở PR.
