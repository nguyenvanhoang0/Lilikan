# 🔴 MD-417 · nháp rời và nháp ngoài Quyển không bao giờ ra ở Tìm kiếm · đối chiếu mục đích 9:22 ngày 02/01/2027 (UTC+7)

Nguồn: `bao-cao-doi-chieu-muc-dich/2027-01-02/0922-tim-kiem.md` trên nhánh `bao-cao-doi-chieu-muc-dich` (PR #1200). Chưa phiếu nào nhận (`so.md` ghi «mở»). Kiểm trên main a2e3d5c5: `n5_search/matches.rs` vẫn coi một bài là nháp chỉ khi có dòng ở `doc_placements` (`p.doc_id IS NOT NULL`), và khi chỉ lọc «Nháp» thì danh sách bài vẫn lấy từ `doc_placements`. Mã chưa sửa.

### MD-417 · 🔴 · Nháp rời và nháp ngoài Quyển không bao giờ ra ở Tìm kiếm

- **Tài liệu muốn:** TK-01, mức Cơ bản: «Tìm tiêu đề và nội dung đã lưu… gồm nháp Thư viện, nháp Truyện/Quyển và Chương» (09 `:475`). Người viết theo mạch dựa vào «Nháp độc lập, ghi nhanh, tìm kiếm» (HS `:90`).
- **Hiện đang:** lõi chỉ coi một bài là nháp khi nó có dòng ở `doc_placements` (`crates/lilikan-core/src/foundation/n5_search/matches.rs:320`). Nháp tạo ngoài Quyển thì không có dòng đó; danh sách nháp đã tính tới điều này (`n2_library/drafts.rs:125`, `LEFT JOIN`), Tìm kiếm thì không. Màn luôn gửi bộ lọc «Chương, Nháp», nên các bài này bị bỏ. Đã thử trên lõi thật:

  | Nháp | Trong kho | Tìm theo chữ |
  |---|---|---|
  | rời, ở Thư viện (cả tìm theo tên) | có, hiện ở tab Bản thảo | **0** |
  | nằm thẳng trong Truyện, ngoài Quyển | có | **0** |
  | tạo trong một Quyển | có | 1 |
  | rời, sau khi «Dời vào Truyện…» | có | 1 |

  Mức Nâng cao cũng vậy. Bộ thử không bắt được vì ca mẫu tự thêm dòng vị trí (`n5_search/tests/projectors/sources.rs:271`), và cầu giả ở các ca màn luôn trả nháp. P-C18 `:70` đã hỏi đúng chuyện này ngày 18/12; không thấy câu trả lời hay phiếu nào nhận.
- **Tác giả gặp gì:** lần đầu mở app, việc được mời là «Tạo nháp» (P-E78). Viết sáu cảnh rời trong một tháng, nhớ có cảnh «đò lật», tìm: «Không có đoạn hay hồ sơ nào khớp». Cạnh đó là «Chỉ mục đã cập nhật» và câu «Mới tìm trong bản hiện tại của các Chương và bản thảo», nên tác giả tin là đã tìm đủ và cảnh đó đã mất, rồi viết lại. Người có Truyện cũng gặp: nháp để ngoài Quyển không ra, nháp trong Quyển thì ra.
- **Đề xuất nhỏ nhất:** tính là nháp khi bài là `prose` và không thuộc Chương nào, như danh sách nháp đang làm; không đòi có vị trí. Đã thử trong bản sao: bỏ vế `p.doc_id IS NOT NULL` ở `matches.rs:320` thì cả bốn dòng trên ra đúng, số đếm đúng, không phải dựng lại chỉ mục (chưa chạy được bộ thử N5 với bản sửa này: máy hết bộ nhớ lúc biên dịch). Còn một chỗ thứ hai: khi **chỉ** lọc «Nháp» thì danh sách bài lấy từ `doc_placements` (`matches.rs:191`), vẫn ra 0. Ca thử phải tạo nháp bằng `ed_doc_create`, không tự thêm vị trí.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi N5 cỡ S, làm ngay, trước bản beta (P-C30). Cùng tệp với P-G08 (`san_sang`): làm chung thì P-G08 phải lên trước.
- **Ai quyết:** TL.

