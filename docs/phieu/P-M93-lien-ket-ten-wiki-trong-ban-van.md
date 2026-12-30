# P-M93 · Xác nhận tên trong bản văn trỏ tới hồ sơ Wiki, liên kết đi theo khi sửa chữ

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** vùng viết (gạch dưới tên, đợt 5); số chỗ dùng ở [P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md); gói ngữ cảnh của M10 ([P-M30](P-M30-doi-chieu-thuat-ngu-va-goi-ngu-canh.md)).
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo mô phỏng [#1020](https://github.com/nguyenvanhoang0/Lilikan/pull/1020), vòng 2 [#1036](https://github.com/nguyenvanhoang0/Lilikan/pull/1036); phần tên lặp trong đoạn tách ra [P-A79](P-A79-neo-khi-chu-trich-lap.md). Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Phiếu lõi của đợt 5, bước «xác nhận liên kết» ([Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)). `wiki.v1.linked_profiles` đã đọc `wiki_text_links` từ P-M33 nhưng chưa có mã nào ghi bảng này. Mô phỏng [#1144](https://github.com/nguyenvanhoang0/Lilikan/pull/1144), câu 6 (TL 29/12).

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Schema · **Mô phỏng** #1036 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M33](P-M33-wiki-v1-ho-so-lien-ket-trong-doc.md) đã gộp) ([P-A79](P-A79-neo-khi-chu-trich-lap.md) đã gộp #1112); **Mở khóa** codec và lệnh liên kết tên Wiki (dự kiến)

## Mục lục đọc

**11 mục · khoảng 4.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M93`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 20–237 | 20–237 | 670 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 1–429 | 1–429 | 1.388 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 204–269 | 204–269 | 220 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/scope.rs` | dòng 19–119 | 19–119 | 475 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle/purge.rs` | dòng 60–96 | 60–96 | 195 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/profile/names.rs` | dòng 158–239 | 158–239 | 250 |
| 7 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 112–127 | 112–127 | 82 |
| 8 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | dòng 9–56 | 9–56 | 543 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/parts/anchor_save.rs` | dòng 26–120 | 26–120 | 269 |
| 10 | `crates/lilikan-core/src/modules/m04_tl/parts/issues.rs` | dòng 6–60 | 6–60 | 174 |
| 11 | `crates/lilikan-core/src/modules/m04_tl/chapter_scenes.rs` | dòng 414–432 | 414–432 | 68 |

## Mục tiêu

Ở Chương 12, tác giả xác nhận «Ông Sáu» trong câu đầu là hồ sơ Ông Sáu. Gõ thêm nửa câu phía trước rồi lưu: liên kết vẫn nằm đúng ở chữ «Ông Sáu». Đổi đích sang «Sáu lái đò» rồi hoàn tác. Từ chối «Bà Tư» thì chỗ đó không bị hỏi lại.

## Bất biến

1. **Chữ thuộc bản văn, liên kết thuộc Wiki.** Xác nhận không sửa Doc, không tạo revision.
2. **Mỗi chỗ một neo.** Neo do N3 tạo trên revision đang xem, chủ `m02_wiki`, vai `wiki_name`. Bản văn đã sang revision khác: `conflict.stale`, không ghi; Wiki tự so `expected_rev` với đầu làm việc, vì `anchor::create` nhận cả bản cũ còn đọc được.
3. **Quyết định theo lần gắn của neo.** Có hai loại: xác nhận (phải có hồ sơ), từ chối (không gắn hồ sơ nào: «không phải ai trong số này»). Đọc lấy quyết định mới nhất có số lần gắn không vượt lần hiện hành, đúng như `linked_profiles`.
4. **Đổi quyết định** ở cùng lần gắn thì sửa hàng đang có (bảng chỉ cho một hàng mỗi lần gắn); đã sang lần gắn mới thì thêm hàng. Ví dụ: xác nhận ở lần 1, chữ dời làm neo sang lần 2, đổi đích → hàng mới ở lần 2.
5. **Đi theo khi sửa chữ.** Lưu bản văn thì neo tìm lại chỗ theo N3. N3 báo mất hay mơ hồ đều ghi neo thành `lost`; khi đó liên kết không tính, chỉ hiện ở phần «mất chỗ» của danh sách. Không tự gắn lại. Neo được gắn lại (qua `relink`) thì quyết định cũ dùng tiếp. Từ [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md): lượt lưu đưa đúng chữ về đúng chỗ cũ thì tự gắn lại, theo luật của phiếu đó.
6. **Không chồng nhau**, chỉ xét neo vai `wiki_name`; hai vùng kề nhau được. Vùng mới giao với một liên kết đang xác nhận: `conflict.state`. Trùng khít với vùng đã từ chối: dùng lại neo đó.
7. **Vùng hợp lệ** nằm trong một đoạn, có ít nhất một chữ hoặc số sau khi bỏ khoảng trắng hai đầu. Không đòi chữ phải trùng tên hồ sơ: «ông lão chèo đò» trỏ tới Ông Sáu được. Trùng tên hoặc bí danh thì lưu thêm `name_id`: đọc `wiki_names` của chính hồ sơ đích, so cùng khóa bỏ dấu, ưu tiên khớp cả dấu, rồi tên chính trước bí danh. Tên chỉ có ở `title` thì để trống.
8. **Hồ sơ đích** thuộc Truyện đó hoặc Thư viện, đang dùng; lưu ID hiện hành sau gộp. Hồ sơ vào Lưu trữ sau đó: liên kết giữ nguyên.
9. **Gửi lại** cùng `op_id` được nhận ra trước mọi phép kiểm khác và cho đúng một neo, cùng trạng thái cuối. Lượt tạo hàng mới: khác nội dung `conflict.state`. Lượt sửa tại chỗ không có dấu riêng nên chỉ bảo đảm trạng thái cuối; màn giữ quyết định trước đó từ danh sách để làm Hoàn tác. Trước đó chưa có quyết định thì Hoàn tác là `clear`: xóa các hàng quyết định của neo, neo ở lại nhưng danh sách bỏ qua. Gửi lại `relink_text_link` khi neo đã gắn đúng vùng, đúng `expected_rev`: thành công, không ghi thêm.
10. **Chỉ Doc thuộc Truyện.** Bản thảo ở Thư viện: `input.invalid`, trường `target`, vì có liên kết thì N2 không cho đưa bản thảo vào Truyện.
11. **Hồ sơ Dùng chung** chưa có trong Truyện thì thêm quan hệ dùng chung trong cùng giao dịch, sau khi đã kiểm hồ sơ theo điều 8.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | như Mục tiêu; `linked_profiles` đếm đúng |
| 2 | Xác nhận trên revision cũ | `conflict.stale`, không có neo mồ côi |
| 3 | Gõ thêm trước, sau, ngay trong tên rồi lưu | hai ca đầu theo; ca sau neo thành `lost` |
| 4 | Xóa cả câu, lưu; gắn lại neo vào câu viết lại | không tính; tính lại, cùng quyết định |
| 5 | Đổi đích trước và sau khi neo sang lần gắn mới | một hàng được sửa; hai hàng, đọc hàng mới |
| 6 | Từ chối một vùng chưa từng có quyết định; rồi xác nhận lại cùng vùng | một hàng không có hồ sơ; cùng neo, một liên kết |
| 7 | Vùng giao một phần với liên kết khác | `conflict.state`, không ghi |
| 8 | Vùng qua hai đoạn; vùng toàn khoảng trắng | `input.invalid` |
| 9 | Hai chỗ «Sáu» trong một đoạn, tên có dấu chồng dạng NFC và NFD | mỗi chỗ một neo, offset đúng theo N3; gõ thêm «Sáu ơi, » đầu đoạn rồi lưu thì cả hai vẫn ở đúng chữ cũ |
| 10 | Hồ sơ của Truyện khác; đang Lưu trữ; đã gộp | `input.invalid`; `notfound.archived`; lưu ID hiện hành |
| 11 | Gộp hồ sơ đích, hoàn tác gộp | đọc theo chuyển hướng; về như cũ |
| 12 | Gỡ bí danh mà liên kết đang ghi `name_id` | liên kết còn, `name_id` theo luật sẵn có của M2 |
| 13 | Xóa vĩnh viễn hồ sơ (bộ thử) | liên kết đi theo, bản văn nguyên |
| 14 | Tắt `wiki.prof`: xác nhận; đọc; lưu bản văn | `module.off`; `contract.provider_off`; lưu được, neo vẫn dời |
| 15 | Hết hạn chờ rồi gửi lại cùng `op_id` | một neo, một liên kết |
| 16 | Chương 20.000 chữ, 500 liên kết: lưu, đọc | ghi số đo; số câu SQL khi đọc không tăng theo số liên kết; đo thêm khi cả 500 ở một đoạn và gõ ở đầu đoạn |
| 17 | Gắn lại neo đã mất vào vùng mới; gắn vào vùng đang có liên kết khác | cùng neo, quyết định cũ dùng tiếp; `conflict.state` |
| 18 | Đổi quyết định khi neo đang mất | `conflict.state`, không ghi |
| 19 | Bản thảo ở Thư viện | `input.invalid`, không có neo |
| 20 | Hồ sơ Dùng chung chưa có trong Truyện; hoàn tác | có quan hệ dùng chung; quan hệ giữ nguyên |
| 21 | Từ chối, rồi xóa vĩnh viễn hồ sơ từng được gợi ý | vẫn là đã từ chối |
| 22 | Hoàn tác lần xác nhận đầu tiên | chỗ đó không còn quyết định, được gợi ý lại |
| 23 | Gửi lại `relink_text_link` cùng `op_id`, cùng vùng | cùng kết quả, một lần gắn mới |
| 24 | Hồ sơ Dùng chung đang Lưu trữ, chưa có trong Truyện | `notfound.archived`, không có neo hay quan hệ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (tệp mới cho liên kết) và bộ thử. Neo chỉ gọi qua API công khai của `n3_editor::anchor`; cần sửa N3 thì dừng, nêu ở kế hoạch. Một migration mới ở `docs/phat-trien/sqlite/workspace/m02_wiki/` cùng tệp mẫu, tệp sinh đi kèm; không lệnh Tauri.

## Hợp đồng

- Hàm ghi quyết định có sẵn **bản nhận `&Transaction`** ngay từ đầu, bản nhận `&Vault` gọi nó: [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md) ghi nhiều quyết định trong một giao dịch.
- `decide_text_link(vault, req, now)`: `req { op_id, target, expected_rev, place, decision }`; `place` là vùng mới hoặc `anchor_id` có sẵn; `decision` là `confirm { profile_id }`, `reject` hoặc `clear`. Trả `anchor_id`, `link_id` và quyết định trước đó để màn làm Hoàn tác.
- `list_text_links(tx, target)`: neo, vùng hiện hành, trạng thái gắn, quyết định, hồ sơ hiện hành và tên; xếp theo vị trí trong bản văn. Gồm cả chỗ đã từ chối, để màn không hỏi lại.
- `relink_text_link(vault, op_id, anchor_id, range, expected_rev, now)`: gắn lại neo đang `lost`, giữ quyết định; `list_text_links` trả neo mất ở phần riêng kèm chữ trích.
- `WikiAnchorSave` cài `AnchorSaveHook` với chủ `m02_wiki`. Luôn nhận bản văn có neo của Wiki, kể cả khi Wiki tắt, để neo không cũ. Phiếu lệnh đăng ký nó cạnh `TimelineAnchorSave` ở adapter; phiếu này chỉ dùng trong bộ thử. Cả hai loại `NeedsRelink` đều gọi `mark_lost`; `Relinked` thì không ghi gì vào `wiki_text_links`.
- Migration dựng lại `wiki_text_links` để `profile_id` trống được, kèm `CHECK`: xác nhận thì phải có hồ sơ, từ chối thì để trống. Giữ các ràng buộc và chỉ mục khác, chép hàng cũ nếu có. Bản hiện tại đặt `NOT NULL` nên không ghi được từ chối.
- `link_id` là `op_id` khi tạo hàng mới.
- **Sao lưu chưa mang `wiki_text_links`** ([P-M34](P-M34-codec-goi-wiki.md) để lại), nên phiếu lệnh phải chờ phiếu codec.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12; Chương 20.000 chữ, 500 liên kết.
- **Ngoài miền:** gợi ý tên tự động và chấm điểm; liên kết trong bản dịch; một chỗ trỏ hai hồ sơ.

## Tiến độ

- [x] Kế hoạch: không nộp riêng, theo lam-tu-dong.md mục 4; bảng ca → bộ thử ở thân PR
- [x] Ca đỏ theo Bảng ca
- [x] Quyết định, đọc danh sách, điểm nối khi lưu
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa; ca 3, 4, 9 đi qua đường lưu thật của N3.
- [x] Các ca `linked_profiles` của P-M33 và ca neo của Timeline vẫn đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1182 đã duyệt Đạt.

## Không làm

Codec và lệnh Tauri; vẽ gạch dưới trong vùng viết; ứng viên tên (`wiki_candidate`), Duyệt Wiki sau Chương; thay chữ khi đổi tên hồ sơ; tự gắn lại neo đã mất khi chữ xuất hiện lại.

## Bàn giao

- **Đã đọc** 11/11 mục phiếu, 12/12 bước bắt đầu, 1/1 Rust, báo cáo mô phỏng #1036. Đọc thêm: `anchor.rs` từ dòng 238 (kiểm vùng, chữ trích), `adoption.rs`, `names.rs`, `lifecycle.rs` (khuôn M2, chuyển hướng), `shared_refs.rs` (điều kiện của quan hệ dùng chung), `m04_tl/parts.rs` (khuôn lùi một lượt lỗi).
- **Đã xong** `text_links.rs` (`decide_text_link`, `decide_text_link_in` nhận `&Transaction`, `relink_text_link`, `list_text_links`), `text_links/reader.rs`, migration `0006_tu_choi_lien_ket_khong_ho_so.sql`. `WikiAnchorSave` đã có từ P-M94, dùng lại nguyên. Không sửa N3.
- **Sửa ngoài tệp mới** `lifecycle/purge.rs`: xóa vĩnh viễn hồ sơ đang là đích thì xóa cả quyết định cũ hơn của neo, nếu không đích đã bị thay sẽ sống lại. Bộ thử P-M33 và phạm vi: chỉ đổi cách dựng hàng từ chối (bỏ hồ sơ, theo `CHECK` mới), kỳ vọng giữ nguyên.
- **Ca đỏ** Mọi hàm đều mới, nên gỡ từng phép kiểm rồi chạy lại: 20/20 lần gỡ làm đỏ đúng ca của nó.
- **Số đo ca 16** (bản debug, Linux, 20.000 chữ, 500 liên kết): 10 chỗ mỗi đoạn, lưu 31 ms, đọc 7 ms; cả 500 ở một đoạn và gõ ở đầu đoạn, lưu 1,6 s, đọc 6 ms. Phần lưu là N3 dò neo. Chưa đo bản release hay Windows. Số câu SQL khi đọc bằng nhau với 2 và 40 liên kết.
- **Điểm nối** P-K05 gọi `decide_text_link_in`; lượt lỗi tự lùi phần của nó, bên gọi đi tiếp được. P-E45 đăng ký `WikiAnchorSave`; trước đó lưu trong app chưa kéo neo theo. P-K04 chép `profile_id` trống ở hàng từ chối. Lỗi nêu `target`, `place`, `anchor_id`, `profile_id`, `decision`, `start`, `end`.
- **Câu hỏi cho TL** (đã chọn cách hẹp)
  1. Gắn lại neo mất vào đúng chỗ đang bị từ chối: trả `conflict.state`, vì mỗi chỗ một neo. Muốn dùng thì đổi quyết định của chỗ đó.
  2. Hồ sơ Dùng chung khi Thư viện tắt Wiki mà Truyện bật: vẫn xác nhận được, chỉ xét công tắc của Truyện.
  3. `clear` với một vùng mới: `input.invalid`, trường `decision`.
- **Tiêu hao** 1 phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 29/12):** PR #1182 đã gộp vào `main` qua PR ghép #1238. TL trả lời: giữ cả ba. Chặn ghi ở Chương Lưu trữ làm ở [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md).
