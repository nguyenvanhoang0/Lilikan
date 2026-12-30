# P-G25 · Bản dịch của một Chương thuộc về Chương đó, và đọc được Chương nào đã dịch, cần rà (lõi)

- **Tạo lúc** 2026-12-30 09:37 (UTC+07:00)
- **Ảnh hưởng đến** Đối chiếu bản dịch, Thư viện, sao lưu.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 9:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0914-ban-dich.md), MD-127, phần lõi của MD-129. Bảng `chapter_docs` có sẵn vai `translation`, chỉ bộ thử ghi.

- **Làn** D · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N7), Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B50](P-B50-noi-doi-chieu-ban-dich.md); **Mở khóa** [P-F58](P-F58-noi-mo-va-tao-ban-dich.md)

## Mục lục đọc

**6 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G25`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 10–45 | 10–45 | 240 |
| 2 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 1–124 | 1–124 | 497 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/draft_placement.rs` | dòng 1–60 | 1–60 | 223 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 1–60 | 1–60 | 198 |
| 5 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 156–224 | 156–224 | 177 |
| 6 | `docs/phieu/P-B50-noi-doi-chieu-ban-dich.md` | dòng 70–100 | 70–100 | 822 |

## Mục tiêu

Dịch xong 40 Chương: danh sách bản thảo của Quyển không có 40 mục trùng tên. Dời Chương 12 sang Quyển 2, lưu trữ Quyển 1: bản tiếng Anh đi theo đúng Chương của nó. Hỏi một lượt là biết Chương nào chưa dịch, đã rà, cần rà. Nay bản dịch là một bản thảo rời, ở lại Quyển cũ, và có thể bị đưa vào mạch truyện thành Chương 2.

## Bất biến

1. Doc chính của Chương không bao giờ là bản dịch; tạo, gắn, bỏ bản dịch không đổi Doc chính, số Chương, thứ tự kể.
2. Bản dịch có vai `translation` ở đúng một Chương. Dời, Lưu trữ, khôi phục, xóa Chương thì nó đi cùng.
3. Không mất bản dịch khi bỏ liên kết: nó về lại bản thảo.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Tạo bản dịch của một Chương; đánh dấu một bản thảo có sẵn | vai `translation` ghi **cùng giao dịch** với liên kết nguồn; rời danh sách bản thảo |
| 2 | Bản dịch của một bản thảo rời | vẫn là bản thảo; bản thảo gốc thành Chương thì bản dịch theo vào Chương |
| 3 | Đổi nguồn sang Chương khác; gỡ liên kết | sang Chương mới; về bản thảo ở Quyển của Chương |
| 4 | Dời Chương, dời Quyển, Lưu trữ, khôi phục, Hoàn tác, xóa vĩnh viễn, xem trước số lượng | bản dịch đi cùng, đếm đủ |
| 5 | Đưa bản dịch «vào Truyện», gom nháp, dời nhiều bản thảo ([P-A97](P-A97-ban-thao-doi-duoc-va-giu-thu-tu.md)) | không nhận bản dịch, nêu lý do |
| 6 | Hai bản dịch cùng ngôn ngữ của một Chương | được, xếp theo lúc tạo |
| 7 | Ghi lần đăng cho bản tiếng Anh ở nơi đăng tiếng Anh | được; Tiến độ tiếng Việt không đổi |
| 8 | Bản dịch tạo trước phiếu này (chỉ có liên kết nguồn) | lượt đọc coi như đã gắn, hoặc được gắn khi mở kho; kế hoạch chọn |
| 9 | Đọc trạng thái mọi Chương theo một ngôn ngữ | mỗi Chương: chưa có, chưa rà, đã rà, cần rà, thiếu bản nguồn; số câu SQL không theo số Chương |
| 10 | Tìm kiếm, số tiếng của Chương và Truyện, mục tiêu, xuất Truyện | không cộng bản dịch vào bản gốc; xuất vẫn chỉ lấy Doc chính |
| 11 | Sao lưu, phục hồi, nhập gói cũ và mới, Sao chép Truyện | đủ vai và liên kết |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/`, `crates/lilikan-core/src/foundation/n2_library/` và bộ thử; `crates/lilikan-core/src/modules/m09_pub/` chỉ chỗ từ chối ngôn ngữ; codec gói nếu thiếu vai; `src-tauri/src/translation.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (**một** lệnh đọc `tr_story_status`, phiếu cho phép); tệp sinh. Migration chỉ khi ca 8 cần, tối đa một.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** kèm bảng mọi chỗ đọc `chapter_docs` (gần 30 tệp) và chỗ nào nay ngầm coi mỗi Chương một Doc.
- N2 là chủ ghi `chapter_docs`: M10 gọi ca dùng của N2 trong cùng giao dịch.
- `lib_draft_list` chuyển sang hàm đọc dòng đầu theo lô mà P-B50 đã thêm ở N4, bỏ bản chép `first_text` (câu 4 ở [#1175](https://github.com/nguyenvanhoang0/Lilikan/pull/1175)).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.000 Chương, 20 bản dịch mỗi Chương.
- **Ngoài miền:** xuất cả Truyện theo bản dịch (chờ chủ dự án); bản dịch ở nhánh phụ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 5, 7 đỏ trước khi sửa.
- [ ] Số đo lượt đọc trạng thái ở 1.000 Chương.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
