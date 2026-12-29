# P-C33 · Bổ sung ca thử còn thiếu sau các lượt duyệt

- **Tạo lúc** 2026-12-29 08:15 (UTC+07:00)
- **Ảnh hưởng đến** bộ thử của lõi, adapter và app; không đổi hành vi app.
- **Bản sửa của** Không có. Gom các mục Nên sửa về bộ thử ở lượt duyệt cuối của 183 PR đã gộp từ 18/12; chủ dự án đồng ý 29/12 08:09.

- **Làn** C · **Bước** Đợt 3 (dọn bộ thử) · **Cỡ** M · **Hạng** Thẳng · **Dấu** — · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C33`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/quy-uoc-ma.md` | dòng 1–80 | 1–80 | 1.201 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/tests/story_copy.rs` | dòng 500–560 | 500–560 | 193 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 165–215 | 165–215 | 184 |

## Mục tiêu

Mỗi dòng dưới đây là một chỗ mà mã đang đúng nhưng không bộ thử nào giữ: sửa sai ở đó thì CI vẫn xanh. Xong phiếu thì sửa sai ở chỗ nào, CI đỏ ở chỗ đó.

## Bảng ca

| # | Tệp | Ca cần thêm |
|---|---|---|
| 1 | N1 · `n1_vault/import/tests/copy_rules.rs` | P-A57 ca 9: ID chỉ có ở máy trùng ID một đối tượng **khác loại** đang được chép; liên kết vẫn trỏ hàng ở máy |
| 2 | N1 · `n1_vault/import/tests/story_copy.rs` | P-A58 ca 12: tên Truyện ở máy khác ở gói; Giữ ra tên máy, Lấy ra tên gói |
| 3 | N1 · `n1_vault/import/tests/outside_package/replacement/matching.rs` | P-A55 ca 7: cha khớp, con trả `db.busy`; xem trước và áp cùng trả lỗi đó |
| 4 | N1 · `n1_vault/import/tests/outside_package/replacement.rs` | P-A48: chạy tiếp sau khi thay xong báo Replace, cha mới tạo báo Add |
| 5 | N1 · `n1_vault/package/tests/review/a54.rs` | P-A54 ca 8: đọc gói cũ **ghi cố định**, không dựng bằng bộ ghi hôm nay |
| 6 | N1 · `n1_vault/import/tests/outside_package.rs` | P-A44 ca 9: đối tượng giữ chỗ khác phạm vi, trả `db.integrity` |
| 7 | N2 · `n2_library/tests/draft_language.rs` | P-A59: Quyển `de`, Truyện `en`, Thư viện `fr`; bản thảo của Quyển là `de` |
| 8 | N2 · `n2_library/tests/narrative.rs` | P-A63 ca 7: dùng đúng ID lưu trữ cũ của **cùng** Chương |
| 9 | N2 · `n2_library/tests/updates.rs` | P-A49: gửi lại lượt đặt bìa Quyển, đổi tên Chương; mỗi cặp một sự kiện |
| 10 | N2 · `n2_library/tests/review_commands.rs` | P-A72 ca 10: thêm một việc của Wiki khi tắt cả hai mô-đun |
| 11 | N5 · `n5_search/tests/counts.rs` | P-C18: chữ đã đổi mà chỉ mục chưa kịp; số đếm toàn phạm vi ở `limit` 1 |
| 12 | M1 · `m01_idea/tests/m17.rs` | P-M61: khôi phục nơi dùng giữ ngày tạo và mốc đã nối |
| 13 | M2 · `m02_wiki/package_tests/gender.rs` | P-M60 ca 7: gói cũ không có mã, máy đã có «Nữ»; dùng lại lựa chọn sẵn có |
| 14 | M3 · `m03_rel/tests/direct/reader.rs` | P-M56: hồ sơ của Truyện khác ra danh sách trống; cạnh ở Lưu trữ mà hai đầu còn dùng |
| 15 | M3 · `m03_rel/tests/direct/places.rs` | P-M53 ca 2: `other_parents` trống ở Chương 5, 6; đường đi dùng ID hiện hành sau khi gộp hồ sơ |
| 16 | M3 · `m03_rel/tests/direct/family.rs` | P-M71: một hôn nhân đã kết thúc bên cạnh một hôn nhân còn |
| 17 | M4 · `m04_tl/tests/chapter_scenes.rs` | P-M72: Chương trong Quyển ở Lưu trữ, một ca đọc, một ca ghi |
| 18 | M4 · `m04_tl/tests/reader.rs` | P-M22: đoạn của cảnh bị xóa mà neo chưa đánh dấu mất; ba mã Có mặt trên một cảnh, đúng thứ tự |
| 19 | M5 · `m05_cal/tests.rs` | P-M46: ca quay lui kiểm đúng lỗi được gài |
| 20 | M7 · `m07_facts/tests/states/history_cases.rs` | P-M58: hai giá trị bằng nhau không bị báo trái nhau; biên cuối ở cảnh đã mất |
| 21 | M7 · `m07_facts/tests/` | P-M68: một ca với bên cung cấp `rel.v1` giả, biên thiếu ID ra `internal.bug` |
| 22 | M8 · `m08_journey/goal_tests.rs` | P-M50: xác nhận A, B, A cách nhau một tuần: không tính ở tuần nào |
| 23 | M9 · `m09_pub/tests/b88.rs` | P-B88: chỉ có xác nhận sẵn sàng, chỉ có lần đăng; P-M62: mở lại kho, còn đúng `draft_done`, `edited` |
| 24 | M9 · `m09_pub/tests/codec/m80_package.rs` | P-M80 ca 8: bản có v1, v2; phục hồi, mốc N2 trỏ v2, không có cập nhật chờ |
| 25 | M10 · `m10_tr/tests/codec/reviews.rs` | P-M74: chỉ máy thứ nhất sửa thì lượt rà cũng rơi |
| 26 | M10 · `m10_tr/tests/review.rs` | P-M74: `input.invalid` nêu trường `source_revision_id` |
| 27 | M10 · `m10_tr/tests/codec.rs`, `context.rs` | P-M30: phục hồi đủ bốn mảng xen nhau; bật cặp mà tắt thuật ngữ |
| 28 | Adapter · `src-tauri/src/tests/idea.rs` | P-B41: `idea_list` với `tag_id` và con trỏ, `limit` 1 |
| 29 | Adapter · `src-tauri/src/tests/wiki.rs` | P-B42: trang đầu bỏ hẳn `after`; P-M81: tắt Wiki với hồ sơ **có thật**, sáu lệnh ghi trả `module.off` |
| 30 | App · `app/tests/` | P-B74: Thay tất cả, gõ thêm, hoàn tác hai lần; P-B94: đóng muộn của `ImageViewer`; P-C26: `readOnly()` đổi theo kho |

## Phạm vi sửa

Các tệp thử ở Bảng ca (mọi làn, phiếu cho phép). Mã chạy thật chỉ được chạm hai việc ở Hợp đồng, không đổi hành vi. Đường dẫn trong bảng tính từ `crates/lilikan-core/src/foundation/` hoặc `modules/`.

## Hợp đồng

- **Chứng minh ca có tác dụng:** với mỗi ca, sửa sai tạm đúng chỗ nó canh rồi chạy cho thấy đỏ. Ghi một dòng cho mỗi ca ở thân PR. Không commit bản sửa sai.
- Ca nào `main` đã có thì ghi «đã có ở …», không thêm bản thứ hai.
- Thấy mã sai thật: dừng dòng đó, ghi cách tái hiện vào Câu hỏi cho TL, không sửa ở phiếu này.
- **Hai việc dọn mã, làm ở commit riêng và chỉ khi không PR mở nào đang sửa cùng tệp:** đổi tên `SceneRow` của `m04_tl/reader.rs` thành `NarrativeSceneRow`; tách phần lưu bản ghi của `m06_prop/closings.rs` ra tệp riêng. Vướng thì bỏ, ghi Còn mở.
- Bộ thử thường ngày chậm thêm không quá 5 giây trên Linux.

## Miền hỗ trợ

- Trong miền: các ca ở bảng.
- **Ngoài miền:** các lỗi trên màn ([P-E56](P-E56-don-loi-nho-tren-man.md)), hai lỗi lõi ([P-A85](P-A85-ten-viec-la-va-ban-moi-nhat-sau-khi-don.md)).

## Tiến độ

- [ ] N1, N2, N5
- [ ] M1 đến M10
- [ ] Adapter, app
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mỗi dòng của Bảng ca có ca thử hoặc lý do; có bằng chứng đỏ khi mã sai.
- [ ] Ghi thời gian bộ thử trước và sau.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hành vi; sửa kỳ vọng sẵn có.

## Bàn giao

Điền trước khi mở PR.
