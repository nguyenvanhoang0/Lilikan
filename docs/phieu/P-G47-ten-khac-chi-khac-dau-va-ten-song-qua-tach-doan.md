# P-G47 · Tên trong Wiki: ghi được tên chỉ khác dấu; tên đã xác nhận còn chỗ khi tách, nối, dời đoạn (lõi)

- **Tạo lúc** 2026-12-31 01:00 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Soạn thảo; [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md), [P-E47](P-E47-ten-wiki-trong-vung-viet.md), [P-E48](P-E48-man-duyet-wiki-sau-chuong.md).
- **Bản sửa của** Không có. TL viết 31/12 theo [đối chiếu mục đích 23:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/2312-ho-so-wiki.md). MD-202; [đối chiếu mục đích 0:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0011-ten-trong-ban-van.md), MD-207. TL sửa 31/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0130.md). TL sửa 1/1 theo mô phỏng [#1732](https://github.com/nguyenvanhoang0/Lilikan/pull/1732).

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** #1732 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-G36](P-G36-canh-giu-cho-theo-hai-dau.md) đã gộp #1462); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G47`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/profile/names.rs` | dòng 95–160 | 95–160 | 265 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 417–467 | 417–467 | 165 |
| 3 | `app/src/lib/editor/extensions.ts` | dòng 197–227 | 197–227 | 113 |
| 4 | `docs/phieu/P-G36-canh-giu-cho-theo-hai-dau.md` | dòng 26–70 | 26–70 | 891 |
| 5 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 118–127 | 118–127 | 433 |

## Mục tiêu

Duyệt xong tên ở Chương 12. Hôm sau đọc lại, chia ba đoạn dài cho dễ đọc: mọi tên vẫn nối đúng hồ sơ. Thanh giả trai, lấy tên Thành: ghi được «Thành» là tên khác. Nay cứ Enter giữa đoạn là tên ở nửa sau mất chỗ, và app nói «Thành» là «Trùng tên chính».

## Bất biến

1. Một tên đã xác nhận chỉ dời chỗ khi chữ của nó còn nguyên và chỗ mới là **duy nhất**: phép so hai bản của đoạn chỉ ra đúng một vị trí. Chữ đó có thêm ở chỗ khác trong đoạn hay trong Chương thì không tính là không chắc; chỉ ca 4 mới tìm theo nguyên văn cả đoạn. Không chắc thì để mất chỗ như nay.
2. Chỗ đã **từ chối** đi theo cùng luật: tách đoạn xong không bị hỏi lại.
3. Tìm kiếm vẫn khớp không dấu như nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bốn đoạn, bảy tên đã xác nhận: Enter giữa đoạn, trước hai tên | bảy tên còn chỗ |
| 1b | Đoạn có «Hạnh» ba lần, Enter giữa lần hai và lần ba | cả ba còn chỗ |
| 2 | Enter ở **đầu** đoạn để chừa một dòng trống | như ca 1 |
| 3 | Backspace nối đoạn vào đoạn trên | như ca 1 |
| 4 | Cắt cả đoạn, dán xuống cuối Chương | theo sang, khi đúng nguyên đoạn đó chỉ có một chỗ |
| 5 | Cắt một câu, dán sang đoạn khác; chép đoạn thành hai bản | để mất chỗ, hay ở lại bản cũ: không đoán |
| 6 | Tách rồi Hoàn tác, lưu | như trước khi tách |
| 7 | Tách đúng giữa một tên («Ông / Sáu») | mất chỗ, vì chữ không còn nguyên |
| 8 | Hồ sơ «Thanh», thêm tên khác «Thành»; «Tú» thêm «Tư»; «Hòa» thêm «Hoà» | thêm được |
| 8b | **Sửa** tên khác «Thanh Lan» thành «Thành Lan» khi tên chính là «Thanh Lan» | được |
| 9 | «thanh», «THANH», cùng chữ ở dạng tổ hợp khác | vẫn là trùng, trả như nay (`wiki_alias_add`: `name_id`; `wiki_alias_edit`: `conflict.state`) |
| 10 | Tạo hồ sơ mới tên «Thành» khi đã có «Thanh» | không báo trùng; gõ tìm «thanh» ra cả hai. Màn tạo hồ sơ nay lấy kết quả tìm đầu tiên: chỉ coi là trùng khi `exact` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/profile/names.rs`, phần gắn lại chỗ của liên kết tên ở `m02_wiki/`, `crates/lilikan-core/src/foundation/n3_editor/anchor/` và bộ thử; `src-tauri/src/tests/wiki/`; mô tả `wiki_alias_add`, `wiki_profile_find` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép); cầu mẫu; tệp sinh. Không migration. Giao diện chỉ sửa `app/src/lib/features/wiki-browse/new-profile.ts` (ca 10) và ca thử của nó.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Ca 1 đến 3 dùng lại phép tách, nối đoạn mà [P-G36](P-G36-canh-giu-cho-theo-hai-dau.md) viết thành hàm chung cho cảnh; không viết phép thứ hai. Gọi thẳng phép so đoạn ở `anchor/scan/flow.rs`; **không** thêm `wiki_name` vào `span_roles()`, vì luật đó giữ chỗ cả khi chữ bên trong đổi, trái ca 7.
- Ca 4: đoạn dán giống hệt và chỉ có một chỗ thì mọi tên trong đoạn giữ nguyên vị trí trong đoạn, kể cả hai chỗ «Hạnh» cùng đoạn.
- Ca 8 đến 10: so tên của Wiki theo dạng chuẩn NFC và chữ thường, **giữ dấu**, như [P-F17](P-F17-tag-cua-ho-so-wiki.md) đã chốt cho tag. Phép bỏ dấu chỉ còn dùng cho tìm kiếm.
- Dời đoạn sang Chương khác: [P-A99](P-A99-chia-chuong-loi.md), [P-G45](P-G45-chuyen-doan-sang-chuong-khac.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12; Chương 20.000 tiếng, 500 tên: ghi thời gian lưu trước và sau.
- **Ngoài miền:** ghi chú gắn đoạn; tự nhận hai cách viết là một người.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1 đến 4 và 8 đỏ trước khi sửa. Ca 1 đến 6 dựng từ bản văn mà trình soạn thật tạo ra.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1753 đã duyệt Đạt.

## Không làm

Giao diện gắn lại tên ([P-E47](P-E47-ten-wiki-trong-vung-viet.md)).

## Bàn giao

- **Đã đọc** 5/5 mục phiếu, 12/12 bước bắt đầu, 1/1 ma-rust, mô phỏng #1732. Đọc thêm: `anchor/scan/flow.rs`, `edit.rs`, `hunks.rs`, `span.rs` (dùng lại phép so đoạn), `text_links.rs` (`choose_returning`), `common/tag_name.rs` (khóa so tên của P-F17).
- **Đã xong** Mười hai ca của Bảng ca. Không migration, không lệnh mới, không đổi kiểu TS.
- **Cách làm** Điểm nối có thêm `AnchorSaveHook::paragraph_roles`, mặc định trống; M2 khai vai của tên. `scan/follow.rs` hỏi phép so đoạn của P-G36 (`Alignment::trace` ở `flow.rs`): chữ của tên còn nguyên và chỉ có một chỗ thì dời, không thì mất chỗ. Ca 4 tìm nguyên văn cả đoạn trong các đoạn vừa tới. Chỗ đã từ chối là cùng vai nên đi theo cùng luật.
- **Tự lưu chen giữa lúc cắt và lúc dán:** tên mất chỗ ở lượt đầu rồi trở lại khi đoạn được dán nguyên văn ở đúng một chỗ.
- **So tên** Dùng `normalized_name` của P-F17: NFC, chữ thường, giữ dấu, gộp khoảng trắng.
- **Kỳ vọng đổi** `wiki-write.spec.js`: «ong sau» không còn báo trùng «Ông Sáu» (ca 10); «hanh», «hat» đổi thành «HẠNH», «hạt». `adoption.rs`: hai bí danh chỉ khác dấu nay giữ cả hai.
- **Ngoài phạm vi** Một dòng tên tệp mẫu ở `tools/ci_scope.sh` (phien-code.md §3 cho phép).
- **Số đo** (bản gỡ lỗi, Linux, 20.000 tiếng, 500 tên, 10 tên mỗi đoạn; mã cũ một lượt, mã mới ba lượt): gõ 33 ms → 33–53 ms; Enter giữa đoạn 32 → 68–79 ms (mã cũ mất 5 tên, nay 0); nối lại 32 → 53–72 ms. Cả 500 tên trong một đoạn: gõ 2,1 → 1,6–2,5 s, tách 0,7 → 1,2–1,5 s (mã cũ mất 250 tên). Chưa đo Windows.
- **Kiểm** Bộ kiểm ở `AGENTS.md` đạt trên Linux. Ba ca N5 về tệp chỉ đọc đỏ khi chạy bằng root, đạt bằng người dùng thường. Playwright: 152 ca Wiki, Bảng lệnh và tên đạt, ca mới 10/10; không chạy cả bộ giao diện. Chưa có kết quả CI.
- **Tiêu hao** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp)

1. Dời chỗ xuống đoạn trong **một** lượt lưu (nối hai đoạn rồi tách ở chỗ khác): tên ở phần cuối có thể mất chỗ, vì phép so chung chỉ đọc một lượt tách hoặc nối. Có mở rộng `flow.rs` không? Cảnh cũng dùng phép này.
2. Cắt, tự lưu, rồi dán: app so với nguyên văn đoạn ở lần gắn gần nhất. Đoạn đã sửa sau lần gắn đó mà tên không đổi vị trí thì không nhận ra, tên vẫn mất chỗ.
3. Nguồn trích của hồ sơ (`citations`) giữ luật cũ. Có cho đi theo đoạn như tên không?

**Đóng phiếu (TL, 1/1):** PR #1753 đã gộp vào `main` qua PR ghép #1819. Tên trong Wiki ghi được tên chỉ khác dấu; tên đã xác nhận còn chỗ khi tách, nối, dán.
