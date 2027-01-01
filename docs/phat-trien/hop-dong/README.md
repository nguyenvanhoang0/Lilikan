# Lilikan · Hợp đồng giao tiếp và bộ mẫu

- **Tạo lúc** 2026-12-14 09:41 (UTC+07:00)
- **Ảnh hưởng đến** [P-C12](../../phieu/P-C12-tim-co-dau-khong-dau-dung-unicode.md#bảng-ca) và [P-C15](../../phieu/P-C15-mo-dung-ban-va-doan-tu-ket-qua-tim.md) dùng chung bộ truy vấn tìm mẫu thay cho đáp án tự đặt; [CI](../../../.github/workflows/kiem.yml) chạy thêm `kiem_tim_mau.py`.
- **Bản sửa của** Không có.

Thư mục này giữ hợp đồng giao tiếp v0 (`lenh_nen_v0.toml`, `loi.toml`, kiểm bằng `kiem_hop_dong.py`), hợp đồng đọc (`doc/`, `json/`, `gia/`) và các bộ mẫu dùng chung (`mau-bo-tep/` với `kiem_bo_tep.py`, `mau-tim/` với `kiem_tim_mau.py`).

## Ca chung của Bộ công cụ (P-E04)

`mau-cong-cu/cfg_tools_cases.json`: mỗi ca bắt đầu từ kho mới có một Truyện và một Quyển, áp lần lượt `steps` rồi so tính năng đang bật, mục tự chỉnh và mô-đun gốc còn thiếu ở ba phạm vi. Bộ thử `tools_cases.rs` của N6 giữ đáp án theo lõi; cầu mẫu của giao diện đọc cùng tệp.

`mau-ke/shelf_edited_sort.json`: cách sắp «Sửa gần nhất» của Kệ và lần sửa cuối trên thẻ. Bộ thử `tests/shelf.rs` của N2 giữ đáp án theo lõi; cầu mẫu của giao diện đọc cùng tệp (phiếu P-E73).

`mau-bo-cuc/ipc.json`: chuỗi lệnh `ed_layout_get`, `ed_layout_set`, `lib_doc_place_get` cùng bản trả hay mã lỗi (P-E68). `layout.rs` của adapter chạy trên lõi, `saved-layout.test.js` chạy trên cầu mẫu.

## Ca chung của Timeline (P-F27)

`mau-timeline/tl_write_cases.json`: một chuỗi lệnh ghi của Timeline, cảnh và Arc, kèm kết quả hoặc mã lỗi của từng lượt và bảng đọc lại sau cùng. Bộ thử `timeline.rs` của `src-tauri` chạy chuỗi này trên kho thật; cầu mẫu của giao diện chạy cùng tệp ở `sample-timelines.test.js`.

`mau-tim/khoa_doan.json`: khóa từng đoạn có chữ của một mốc. Bộ thử `tests/unicode.rs` của N5 giữ đúng khóa mà lệnh tìm trả về; Xem nhanh của màn Tìm kiếm chạy cùng tệp ở `search-lines-keys.spec.js` (P-F43).

## Ca chung của tag Wiki (P-F17)

`mau-tag-wiki/wiki_tag_cases.json`: mỗi ca bắt đầu từ kho có hai Truyện `story` (hồ sơ `sau`, `hai`) và `other` (hồ sơ `khach`), làm lần lượt `steps` (gắn, bỏ, lưu trữ, sao chép sang `other`; `error` là mã lỗi phải nhận) rồi so tag của từng hồ sơ và danh sách tag đang dùng ở hai Truyện. `src-tauri/src/tests/wiki/tags.rs` giữ đáp án qua IPC trên kho thật; `sample-wiki.test.js` chạy cùng ca trên cầu mẫu.

## Ca chung của Viết tiếp khi chỗ đang viết đã vào Lưu trữ (P-F20)

`mau-viet-tiep/resume-archive.json`: bản trả của `ed_resume_get` khi Chương, Quyển hay bản thảo đang viết đã vào Lưu trữ; ID của mục thay bằng `<item>`. Bộ thử `resume_archive.rs` của `src-tauri` giữ đáp án theo lõi thật; cầu mẫu của giao diện so cùng tệp ở `sample-resume.test.js`.

## Bộ truy vấn tìm mẫu (P-D04)

`mau-tim/kho_mau.json` là kho giả 3 Truyện, 12 Doc, phủ các ca Unicode, ranh giới đoạn, dời Doc, bản chính, IME và chỉ mục trễ. `doan` là nội dung của revision đã công bố ban đầu. `ban_cho_chi_muc` là nội dung của tip mới đã lưu và đang chờ chỉ mục. Chỉ dò các đoạn có revision và ngữ cảnh đã lập chỉ mục khớp với bản chính đã lưu. `mau-tim/truy_van_mau.json` có 52 truy vấn `TM-01`…`TM-52`, mỗi truy vấn ghi nhóm `ca_c12`, phạm vi `kho`, `truyen` hoặc `doc`, và đáp án dạng danh sách `{doc_id, doan, offset_utf16}`. Phạm vi `kho` gom các Truyện của bộ mẫu. Trạng thái mặc định là `hien_hanh`. `truoc_doi` đưa Doc đã dời về Truyện cũ, `truoc_luu` giữ tip cũ và `sau_lap_chi_muc` công bố revision mới đã lưu. `kiem_tim_mau.py` tính kết quả bằng thư viện chuẩn và [bo_dau.py](../sqlite/bo_dau.py) phiên bản 1 trên bản truy vấn đã bỏ đáp án, rồi mới so. Truy vấn có dấu so khóa NFC gập hoa thường, truy vấn không dấu so khóa bỏ dấu. Từ được tách như `unicode61`, cụm phải nằm trong một đoạn và truy vấn thiếu token trả danh sách rỗng. Mỗi đoạn cho một kết quả với offset UTF-16 của lượt khớp đầu trên đoạn gốc. Mẫu và bộ kiểm Python xếp hạng khớp dấu trước rồi giữ thứ tự theo vị trí kho trong mỗi hạng. Khi đối chiếu với N5, kiểm thứ tự các hạng rồi so tập kèm số lần xuất hiện của `(Doc, đoạn, offset UTF-16)` trong từng hạng. N5 xếp kết quả theo P-C12. Bộ kiểm chặn truy vấn trúng tiêu đề để bộ thử nạp cả tiêu đề vẫn dùng được đáp án. Khi thêm truy vấn, tính tay đáp án rồi dùng `python3 kiem_tim_mau.py` để đối chiếu.
