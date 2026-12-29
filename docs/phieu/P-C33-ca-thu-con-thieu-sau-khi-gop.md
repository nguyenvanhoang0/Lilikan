# P-C33 · Bổ sung ca thử còn thiếu ở lõi

- **Tạo lúc** 2026-12-29 08:15 (UTC+07:00)
- **Ảnh hưởng đến** bộ thử của lõi; không đổi hành vi app. Chạm nhiều phần nhưng không tách nữa: chỉ thêm ca thử, tách theo phần thì mỗi phiếu còn một hai ca.
- **Bản sửa của** Không có. Gom các mục Nên sửa về bộ thử ở lượt duyệt cuối của 183 PR đã gộp từ 18/12; chủ dự án đồng ý 29/12 08:09. TL sửa theo mô phỏng [#1121](https://github.com/nguyenvanhoang0/Lilikan/pull/1121) (đã chạy thử dòng 2, 22): bỏ các dòng `main` đã có ca, phần adapter và app tách sang [P-C34](P-C34-ca-thu-con-thieu-o-adapter-va-app.md). Số dòng giữ như cũ để đối chiếu báo cáo.

- **Làn** C · **Bước** Đợt 3 (dọn bộ thử) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Mô phỏng** #1121 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C33`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/tests/story_copy.rs` | dòng 500–560 | 500–560 | 225 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 165–215 | 165–215 | 184 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 750–775 | 750–775 | 77 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/children.rs` | dòng 80–131 | 80–131 | 162 |
| 5 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 270–300 | 270–300 | 188 |
| 6 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 20–40 | 20–40 | 91 |

## Mục tiêu

Mỗi dòng dưới đây là một chỗ mà mã đang đúng nhưng không bộ thử nào giữ: sửa sai ở đó thì CI vẫn xanh. Xong phiếu thì sửa sai ở chỗ nào, CI đỏ ở chỗ đó.

## Bảng ca

| # | Tệp | Ca cần thêm |
|---|---|---|
| 1 | N1 · `n1_vault/import/tests/copy_rules.rs` | P-A57 ca 9: ID trùng ID một đối tượng **khác loại** có thật ở máy; liên kết vẫn trỏ hàng ở máy (`wrong_kind` mới có vế trùng ID) |
| 2 | N1 · `n1_vault/import/tests/story_copy.rs` | P-A58 ca 12: tên Truyện ở máy khác ở gói. Giữ: tên máy, hết mục chờ. Lấy: **vẫn tên máy**, Truyện còn ở `unresolved_items` |
| 3 | N1 · `n1_vault/import/tests/outside_package/replacement/matching.rs` | P-A55 ca 7: cha khớp, **con** trả `db.busy`; xem trước và áp cùng trả lỗi đó (`read_error` mới có bản ghi độc lập) |
| 4 | N1 · `n1_vault/import/tests/outside_package/replacement.rs` | P-A48: gọi thẳng `ParentEffects::action`: cha đã thay ở việc này cho Replace, cha vừa tạo cho Add |
| 5 | N1 · `n1_vault/package/tests/review/a54.rs` | P-A54 ca 8: đọc gói cũ **ghi cố định**, không dựng bằng bộ ghi hôm nay |
| 6 | N1 · `n1_vault/import/tests/outside_package.rs` | P-A44 ca 9: đối tượng giữ chỗ khác **phạm vi** (ca sẵn có khác phần sở hữu), trả `db.integrity` |
| 7 | N2 · `n2_library/tests/draft_language.rs` | P-A59: Quyển `de`, Truyện `en`, Thư viện `fr`; bản thảo của Quyển là `de` |
| 8 | N2 · `n2_library/tests/narrative.rs` | P-A63 ca 7: dùng đúng ID lưu trữ cũ của **cùng** Chương |
| 11 | N5 · `n5_search/tests/counts.rs` | P-C18: chữ đã đổi mà chỉ mục chưa kịp; số đếm toàn phạm vi ở `limit` 1 |
| 12 | M1 · `m01_idea/tests/m17.rs` | P-M61: khôi phục nơi dùng giữ ngày tạo và mốc đã nối; so hai cột ở bảng `idea_uses`, vì `IdeaUse` không có |
| 14 | M3 · `m03_rel/tests/direct/reader.rs` | P-M56: hồ sơ của Truyện khác ra danh sách trống; cạnh ở Lưu trữ mà **hai đầu còn dùng** |
| 15 | M3 · `m03_rel/tests/direct/places.rs` | P-M53 ca 2: `other_parents` trống ở Chương 5, 6; đường đi dùng ID hiện hành sau khi gộp hồ sơ |
| 16 | M3 · `m03_rel/tests/direct/family.rs` | P-M71: một hôn nhân đã kết thúc bên cạnh một hôn nhân còn |
| 17 | M4 · `m04_tl/tests/chapter_scenes.rs` | P-M72: Chương trong Quyển ở Lưu trữ, một ca đọc, một ca ghi |
| 18 | M4 · `m04_tl/tests/reader.rs` | P-M22: đoạn của cảnh bị xóa mà neo chưa đánh dấu mất; ba mã Có mặt trên một cảnh, đúng thứ tự |
| 20 | M7 · `m07_facts/tests/states/history_cases.rs` | P-M58: hai giá trị bằng nhau không bị báo trái nhau; biên cuối ở cảnh đã mất |
| 21 | M7 · `m07_facts/tests/` | P-M68: một ca với bên cung cấp `rel.v1` giả, biên thiếu ID ra `internal.bug` |
| 22 | M8 · `m08_journey/goal_tests.rs` | P-M50: xác nhận tuần 1, tuần 2, rồi đồng hồ lùi về **đúng mili giây** của lần đầu: 0, 0; lùi về giữa hai lần: 1, 0 |
| 23 | M9 · `m09_pub/tests/b88.rs` | P-B88: chỉ có xác nhận sẵn sàng, chỉ có lần đăng; P-M62: mở lại kho, còn đúng `draft_done`, `edited` |
| 24 | M9 · `m09_pub/tests/codec/m80_package.rs` | P-M80 ca 8: bản có v1, v2; phục hồi, mốc N2 trỏ v2, không có cập nhật chờ |
| 27 | M10 · `m10_tr/tests/codec.rs`, `context.rs` | P-M30: phục hồi đủ bốn mảng xen nhau **qua chụp và phục hồi thật**, không gọi thẳng `load`; bật cặp mà tắt thuật ngữ |
| 31 | M3 · `m03_rel/skills/learned.rs` | P-M55: bản ghi cùng hồ sơ ở ngữ cảnh khác không lọt vào danh sách (lọc `context_id`) |
| 32 | M3 · `m03_rel/direct/merge.rs` | P-M55: hoàn tác gộp khi lượt học đã đổi sau gộp thì bị từ chối (phép so ảnh) |

## Phạm vi sửa

Các tệp thử ở Bảng ca (mọi làn, phiếu cho phép). Mã chạy thật chỉ được chạm hai việc ở Hợp đồng, không đổi hành vi. Đường dẫn trong bảng tính từ `crates/lilikan-core/src/foundation/` hoặc `modules/`.

## Hợp đồng

- **Chứng minh ca có tác dụng:** với mỗi ca, sửa sai tạm đúng chỗ nó canh rồi chạy cho thấy đỏ. Ghi một dòng cho mỗi ca ở thân PR. Không commit bản sửa sai.
- Ca nào `main` đã có thì ghi «đã có ở …», không thêm bản thứ hai.
- Thấy mã sai thật: dừng dòng đó, ghi cách tái hiện vào Câu hỏi cho TL, không sửa ở phiếu này.
- **Hai việc dọn mã, làm ở commit riêng và chỉ khi không PR mở nào đang sửa cùng tệp:** đổi tên `SceneRow` của `m04_tl/reader.rs` thành `NarrativeSceneRow`; tách phần lưu bản ghi của `m06_prop/closings.rs` ra tệp riêng. Vướng thì bỏ, ghi Còn mở.
- Làm N1, N2, N5 trước, rồi M1 đến M10. Gom các chỗ sửa sai tạm của cùng một phần vào một lượt dựng cho đỡ lâu.
- Dòng 23 trùng tệp với [P-E11](P-E11-gom-chuong-va-nhan-chuong.md): làm sau khi phiếu đó gộp, chưa gộp thì ghi Còn mở. Dòng 31, 32 cần [P-M55](P-M55-cay-ky-nang.md) đã gộp.
- Bộ thử thường ngày chậm thêm không quá 5 giây trên Linux.

## Miền hỗ trợ

- Trong miền: các ca ở bảng.
- **Ngoài miền:** adapter và app ([P-C34](P-C34-ca-thu-con-thieu-o-adapter-va-app.md)); lấy tên Truyện của gói khi nhập (hành vi mới); các lỗi trên màn ([P-E56](P-E56-don-loi-nho-tren-man.md)), hai lỗi lõi ([P-A85](P-A85-ten-viec-la-va-ban-moi-nhat-sau-khi-don.md)).

## Tiến độ

- [x] N1, N2, N5
- [x] M1 đến M10, trừ dòng 23 chờ #1095
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mỗi dòng của Bảng ca có ca thử hoặc lý do; có bằng chứng đỏ khi mã sai.
- [x] Ghi thời gian bộ thử trước và sau.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1165 đã duyệt Đạt.

## Không làm

Đổi hành vi; sửa kỳ vọng sẵn có.

## Bàn giao

- **Đã đọc:** 6/6. Đọc thêm: báo cáo mô phỏng #1121; ở mỗi dòng, bộ thử sẵn có và đúng hàm mà ca canh, để sửa sai tạm.
- **Đã xong:** 29 ca mới cho 22 trên 23 dòng. Mỗi ca đã thấy đỏ khi sửa sai tạm đúng chỗ nó canh; bảng từng ca ở thân PR #1165. Không thấy mã sai thật. `SceneRow` của `m04_tl/reader.rs` đã đổi tên ở commit riêng.
- **Mã chạy thật ngoài việc đổi tên:** `import/apply/children.rs` thêm khai báo mô-đun thử, vì dòng 4 gọi thẳng `ParentEffects::action` là hàm `pub(super)`. Ca vì thế nằm ở `import/apply/children/tests.rs`.
- **Chỗ ca giữ hẹp hơn chữ trong bảng:**
  - Dòng 4: hai lối Replace, Add đã có ca cũ bắt; ca mới giữ thêm thứ tự ưu tiên khi nhóm con dùng lại được.
  - Dòng 5: bản ghi chép nguyên byte từ mẫu D03, kê khai viết tay theo dạng D03; không phải gói do bản app cũ xuất ra.
  - Dòng 17, ca đọc: có hai lớp chặn nên ca giữ mã lỗi, không bắt được việc mất riêng một lớp.
- **Kiểm:** bộ đầy đủ ở `AGENTS.md` đạt trên Linux, sau khi lấy `main` có đợt gộp #1143. Lõi 3.077 ca, 8 bỏ qua, 0 đỏ (ba ca `p_c13_…` cần quyền tệp nên chạy bằng người dùng thường, không phải root). Tích hợp 184, Tauri 358. CI chưa có kết quả khi ghi dòng này.
- **Thời gian bộ thử:** (đo trước khi lấy `main` mới) lõi 113 và 122 giây trước, 123 và 131 giây sau; hai lượt giống nhau đã lệch 9 giây nên không kết luận được từ đây. Riêng 29 ca mới: 3,7 đến 4,1 giây ở 1 luồng, 6,7 giây ở 4 luồng.
- **Còn mở:** dòng 23 chờ #1095 gộp. Tách phần lưu bản ghi của `m06_prop/closings.rs` bỏ theo Hợp đồng, vì #1122 đang sửa tệp đó.
- **Tiêu hao:** một phiên, không đo được % hạn mức.

**Câu hỏi cho TL:** hạn «chậm thêm không quá 5 giây» tính theo cách nào? Ca mới đạt khi chạy 1 luồng, vượt 1,7 giây ở 4 luồng vì các ca dựng kho tranh nhau. Đã giữ đủ ca, không bớt để đạt số.

**Đóng phiếu (TL, 29/12):** PR #1165 đã gộp vào `main` qua PR ghép #1185. TL trả lời: hạn 5 giây tính khi chạy một luồng; giữ đủ ca.
