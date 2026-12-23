# P-M27 · Wiki theo phạm vi: tham chiếu hồ sơ Dùng chung và sao chép thành hồ sơ riêng

- **Tạo lúc** 2026-12-19 14:30 (UTC+07:00)
- **Ảnh hưởng đến** lệnh Wiki (P-B42), tìm hồ sơ trong Truyện (TK-02), [P-M34](P-M34-codec-goi-wiki.md) (gói mang tham chiếu và dấu nguồn).
- **Bản sửa của** Không có. Viết từ dự kiến đợt 3 (17/12, 7B bước 1 phạm vi). Chủ dự án đồng ý 19/12 14:14. Sửa 19/12 theo báo cáo định kì 14:30–16:30 (#409), chủ dự án đồng ý 20:38. Sửa 20/12 theo mô phỏng [#444](https://github.com/nguyenvanhoang0/Lilikan/pull/444), chủ dự án đồng ý 10:55 (mục Chốt 20/12). Sửa 20/12 theo báo cáo định kì 09:30–16:30 (#409), chủ dự án đồng ý 19:26. Sửa 21/12 theo báo cáo định kì 01:30: Mở khóa trỏ phiếu lệnh tham chiếu và sao chép Wiki, không phải P-B42. Sửa 21/12 theo mô phỏng #488: bỏ cụm «mục con» trong câu đổi ref khi sao chép. Sửa 21/12 theo mô phỏng #488 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo báo cáo định kì 09:30: bỏ `position` của `wiki_names`, không chép `wiki_text_links`.

- **Làn** D · **Bước** Đợt 3 (3b) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M34](P-M34-codec-goi-wiki.md) đã gộp 20/12 #399, [P-M18](P-M18-wiki-tao-ho-so-ten-bi-danh-luu-tru.md), [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md) đã gộp); **Mở khóa** phiếu lệnh tham chiếu và sao chép Wiki (chưa viết)

## Mục lục đọc

**5 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M27`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | 1. Mức cơ bản · Hồ sơ, tra cứu và nguồn | 709–738 | 796 |
| 2 | `docs/phieu/P-A34-dung-chung-va-ban-sao-co-nguon.md` | Bàn giao | 64–72 | 301 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/shared_refs.rs` | dòng 1–150 | 1–150 | 637 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/provenance.rs` | dòng 1–111 | 1–111 | 401 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 1–120 | 1–120 | 466 |

## Mục tiêu

Hồ sơ «Hạnh» ở Dùng chung. Truyện A tham chiếu Hạnh: tìm hồ sơ trong Truyện A thấy Hạnh (TK-02), liên kết trong Truyện A trỏ đúng ID của Hạnh. Truyện B cần dị bản: «Sao chép thành hồ sơ riêng» tạo Hạnh' trong Truyện B với ID mới, đủ tên, bí danh, loại, mục, giá trị trường, thẻ và dấu nguồn trỏ Hạnh; sửa Hạnh' không đổi Hạnh. Gỡ tham chiếu của Truyện A khi hồ sơ còn được dùng ở A thì bị từ chối kèm danh sách chỗ dùng.

## Bất biến

1. Tham chiếu là dòng `scope_shared_refs` (N2, P-A34) qua `add_shared_ref`/`remove_shared_ref`; M2 không tự ghi bảng N2. Chỉ hồ sơ ở phạm vi Thư viện mới tham chiếu được.
2. Danh sách và tìm hồ sơ của một Truyện = hồ sơ của Truyện ∪ hồ sơ Dùng chung Truyện đang tham chiếu; hồ sơ Dùng chung chưa tham chiếu không hiện.
3. Gỡ tham chiếu khi Truyện còn dùng hồ sơ (liên kết, ref trường, chỗ dùng đã xác nhận) trả `conflict.state` kèm danh sách chỗ dùng; không xóa liên kết lặng lẽ.
4. Sao chép tạo hồ sơ mới trong phạm vi đích, cùng giao dịch: dòng `objects` mới, mọi phần con chép với ID mới, ref trường trỏ hồ sơ ngoài phạm vi đích thì giữ nếu đích là Dùng chung đã tham chiếu, không thì bỏ và ghi vào kết quả; dấu nguồn qua `record_provenance`. Tag trùng tên chuẩn hóa dùng tag sẵn có của đích (quyết định TL #396); đích có nhiều tag khớp sau chuẩn hóa (gói P-M34 nạp tên thô, `UNIQUE (scope_id, name)` theo tên thô) thì lấy tag có `name` nhỏ nhất theo thứ tự byte (sửa 20/12 19:26).
5. Không có hồ sơ nào đổi ID; đổi tên hồ sơ Dùng chung giữ mọi liên kết của các Truyện tham chiếu.
6. Tham chiếu và sao chép là ghi của tính năng `wiki.prof` (mức cơ bản, khớp 09 WIKI-03 «Wiki dùng chung… Cơ bản»), kiểm ở Truyện đích trong giao dịch ghi; đọc không cần tính năng bật. `wiki.canon` chỉ dành cho phần Canon nguồn (chủ dự án chọn 19/12 20:38).

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, tham chiếu | Truyện A tìm thấy Hạnh |
| 2 | Hồ sơ Dùng chung chưa tham chiếu | không hiện ở Truyện A |
| 3 | Sao chép Hạnh vào Truyện B | Hạnh' đủ phần con, ID mới, có dấu nguồn |
| 4 | Sửa Hạnh' | Hạnh không đổi |
| 5 | Hạnh có ref trường trỏ hồ sơ Thư viện X; sao chép vào B chưa tham chiếu X | ref bỏ, kết quả nêu X |
| 6 | Gỡ tham chiếu khi A còn liên kết tới Hạnh | `conflict.state`, danh sách chỗ dùng |
| 7 | Tham chiếu hồ sơ của Truyện khác (không phải Dùng chung) | `input.invalid` |
| 8 | `wiki.prof` tắt ở Truyện B (`wiki.canon` tắt không ảnh hưởng) | tham chiếu và sao chép trả `module.off` kèm `detail = "wiki.prof"`; danh sách đã có vẫn đọc được |
| 9 | Sao chép Hạnh có trường «role» kiểu tùy chọn sang Truyện B đã có «role» kiểu chữ | Hạnh' không có giá trị «role», kết quả báo bỏ; phần còn lại đủ |
| 10 | Hạnh có ref trường trỏ chính Hạnh | Hạnh' trỏ Hạnh' |
| 11 | Thẻ «Straße» ở Hạnh, Truyện B có thẻ «STRASSE» | dùng thẻ sẵn có của B |
| 12 | Thẻ «Straße» ở Hạnh, Truyện B có cả «STRASSE» và «strasse» | dùng «STRASSE» (nhỏ nhất theo byte) |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (tệp mới cho phạm vi và sao chép, bộ thử), `crates/lilikan-core/src/common/` (chuẩn hóa tên thẻ dùng chung) và chỗ gọi ở `modules/m01_idea/tags.rs`. Gọi N2, N1 qua hàm công khai; không sửa `foundation/`.

## Hợp đồng

Không lệnh Tauri (P-B42). Không migration. Mã lỗi có sẵn.

**Chốt 20/12** (mô phỏng [#444](https://github.com/nguyenvanhoang0/Lilikan/pull/444), chủ dự án đồng ý 10:55):

- **Đọc khi tắt:** `WikiReadProvider` giữ `contract.provider_off` khi `wiki.prof` tắt; `find_by_name`, `profiles_list` gồm hồ sơ Dùng chung đã tham chiếu qua `scope_shared_refs`. Đọc ở ca 8 là hàm đọc nội bộ của M2. Tìm hồ sơ Dùng chung qua N5 từ Truyện tham chiếu (TK-02 phía `n5_search`) tách phiếu sau.
- **Chỗ dùng khi gỡ tham chiếu (Bất biến 3):** v0 chỉ kiểm bảng M2 thuộc Truyện A (`wiki_text_links` đã xác nhận ở lần gắn mới nhất thuộc ngữ cảnh A, `wiki_attribute_refs` từ hồ sơ của A). Danh sách trả qua `fields[]` của `conflict.state`: mỗi loại chỗ dùng một mục, `field` là loại (`text_link`, `attribute_ref`), `reason_key = "in_use"`; số lượng ở `detail` chẩn đoán.
- **Định nghĩa trường khi sao chép:** tự tạo `wiki_type_catalog`, `wiki_section_catalog`, `wiki_attribute_defs`, `wiki_attribute_options` thiếu ở đích (tùy chọn trùng tên dùng lại ID đích). `attribute_code` có ở đích mà khác `value_kind`: bỏ giá trị đó và báo trong kết quả sao chép, không chặn cả lượt.
- **Chuẩn hóa tên thẻ:** chuyển `normalized_name` (`m01_idea/tags.rs:213-220`, quyết định TL #396) lên `crates/lilikan-core/src/common/` để M1 và M2 dùng chung; `m01_idea/tags.rs` chỉ đổi chỗ gọi.
- **Phần con khi sao chép:** chép mọi `wiki_names` với ID mới (bảng không có cột `position`; sửa 21/12, báo cáo định kì 09:30); `wiki_text_links` không chép vì thuộc ngữ cảnh của Truyện nguồn; `body_doc_id`, `cover_asset_id` để `NULL` ở v0; ref trường trỏ chính Hạnh đổi sang Hạnh' (báo cáo định kì 15:30). `wiki_attribute_refs` chỉ trỏ hồ sơ (`ref_kind = "wiki_profile"`); mục `wiki_sections` không có dòng `objects` nên không có ref nào trỏ mục (sửa 21/12, mô phỏng #488).
- `require_profile_enabled` (`profile.rs:222-230`) đổi `module.off` thành `conflict.state`: ngoài phạm vi phiếu, hàm mới dùng `module.off` như ca 8.

**Chốt 21/12** (mô phỏng #488, chủ dự án đồng ý 09:03):

- **Đếm chỗ dùng khi gỡ tham chiếu:** `wiki_text_links` lọc như `linked_profiles` (`wiki_reader.rs`: lần gắn không `lost`, không sau lần gắn hiện hành) trên mọi ngữ cảnh của Truyện A; tính cả liên kết trỏ hồ sơ đã chuyển hướng về Hạnh (`wiki_redirects`); tính mọi hồ sơ của A chưa xóa vĩnh viễn, kể cả hồ sơ Lưu trữ.
- **Trùng ở đích khi sao chép:** nhiều tùy chọn trùng tên thì chọn theo (`sort`, `option_id`) nhỏ nhất; thẻ nguồn trùng sau chuẩn hóa thì gộp về tên nhỏ nhất theo byte; trường `ref` chỉ chép khi khớp cả cặp (`value_kind`, `ref_kind`). Không trả `conflict.state` cho các lệch này.
- **Trường `ref` bị bỏ bớt đích:** nén `position` lại từ 0; hết đích vẫn giữ hàng `wiki_attributes` với `"[]"`; chỉ giữ đích có `presence = 'present'` và chưa xóa vĩnh viễn.
- **Sao chép:** nhận `op_id` theo khuôn `m01_idea/copy.rs`; nguồn và đích cùng phạm vi trả `input.invalid`; nguồn hợp lệ là Thư viện hoặc Truyện khác. `find_by_name` theo chuỗi `wiki_redirects` trong Thư viện cho hồ sơ đã tham chiếu.
- **Hàm đọc nội bộ khi `wiki.prof` tắt:** người làm thêm hàm liệt kê hồ sơ theo phạm vi không kiểm tính năng, dùng chung câu truy vấn với `WikiReadProvider`.

**Kết quả sao chép cho bên gọi IPC (chốt TL trên #516, vòng 1).** `CopyReport.id` là ID hồ sơ riêng. Lượt tạo trả `CopyOutcome::Created(Omissions)`. Hai danh sách rỗng nghĩa là đã chép đủ. Gửi lại cùng `op_id`, ID nguồn ban đầu và Truyện đích trả cùng ID với `CopyOutcome::Replayed`, không có báo cáo. Bên gọi không được hiểu là đã chép đủ. Nhận diện yêu cầu trước khi theo chuyển hướng có thể đã đổi.

## Miền hỗ trợ

MHT-02 và MHT-06 (gửi lại).

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Tham chiếu, danh sách theo phạm vi, sao chép
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười hai ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #516, Hà Đạt vòng 2, CI 5/5, gộp `a1dbeb7` 21/12).

## Không làm

Lệnh Tauri, giao diện; xem trước tác động khi sửa hồ sơ Dùng chung (hiện danh sách Truyện tham chiếu là đọc, thuộc giao diện); gói thư viện (đợt sau).

## Bàn giao

- **Đã đọc** 12/12 mục bắt đầu, 5/5 tiếp tục, 6/6 sửa góp ý, 5/5 phiếu và 1/1 Rust. Đọc thêm nghiệp vụ P-M27, #488, #514, #520, mẫu PR, SO_HUU và duyet-pr §2–6 để xác định phạm vi. Tra DDL Wiki, contexts, core_events, provenance và kho mẫu để kiểm dữ liệu. Đọc wiki_reader.rs, lifecycle.rs, value.rs, definition.rs, bộ thử, M1 tags.rs và copy.rs để đối chiếu chuyển hướng, giá trị, chuẩn hóa và gửi lại.
- **Đã xong** Tham chiếu qua N2, tìm và liệt kê theo phạm vi, chép từ Thư viện hoặc Truyện khác. Gỡ theo ID hiện hành hoặc ID cũ kiểm tất cả cặp cùng đích trong Truyện trước khi ghi. Chép dữ liệu hiện hành, tự trỏ về bản sao, dấu N1 giữ ID yêu cầu gốc. Gửi lại sau gộp vẫn trả cùng ID, không thêm hồ sơ, dấu hay sự kiện.
- **Điều kiện 1** Kiểm liên kết ở nhánh phụ qua chuyển hướng, ref từ hồ sơ Lưu trữ, hai nhóm và số lượng. Giữ nguyên quan hệ khi còn dùng, không chặn vì Truyện khác.
- **Điều kiện 2** Kiểm tùy chọn nhỏ nhất theo (sort, ID), nén vị trí, giữ [] khi hết đích, báo phần bỏ do đích hoặc kiểu lệch. Lỗi ghi dấu hoàn tác. Tắt Wiki vẫn đọc nội bộ, provider báo tắt.
- **Kiểm** `cargo test -p lilikan-core --lib wiki_reader::scope::review` đỏ 4/4 ở `783ff2c2`. Sau sửa, cả nhóm `wiki_reader::scope` đạt 19/19. Fmt, Clippy, cargo test, 5 bộ kiểm Python và pnpm check/lint/format:check đạt.
- **Tự kiểm §4** Đã rà quyết định TL và duyệt vòng 1. Tái hiện đúng thứ tự gộp, tìm, gỡ, chép và gửi lại. Sửa ở giao dịch M2. Đã đối chiếu các chốt kể cả #520.
- **Còn mở** Duyệt vòng 2 và CI. N5, lệnh và UI ngoài phiếu.
- **Tiêu hao** 3 phiên. Không có số đo hạn mức 5 giờ hoặc ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không còn.
