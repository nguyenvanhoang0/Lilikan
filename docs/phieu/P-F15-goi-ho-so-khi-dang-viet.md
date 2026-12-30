# P-F15 · Đang viết, gõ «@ông sáu» là ra hồ sơ, đọc ngay ở khung bên

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Bảng lệnh, Wiki.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2212-ho-so-wiki.md), MD-30. Phần đọc hồ sơ ở khung phụ tách từ [P-E49](P-E49-cong-cu-o-khung-phu.md). **Làm sớm:** nay app báo «Không có kết quả khớp» với hồ sơ có thật. Thêm ca 11 theo câu 1 của báo cáo đó, chủ dự án đồng ý 29/12 23:05. TL sửa 30/12 theo [đối chiếu mục đích 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-83: giá trị tại Chương ở P-F36. TL sửa 30/12 theo mô phỏng [#1351](https://github.com/nguyenvanhoang0/Lilikan/pull/1351).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1351 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md), [P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md) đã gộp); **Mở khóa** [P-F36](P-F36-ho-so-hien-gia-tri-tai-chuong-dang-viet.md)

## Mục lục đọc

**9 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F15`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/wiki-browse/live.ts` | dòng 1–200 | 1–200 | 883 |
| 2 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 1–153 | 1–153 | 754 |
| 3 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 20–34 | 20–34 | 198 |
| 4 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | dòng 112–124 | 112–124 | 321 |
| 5 | `app/src/lib/features/command-palette/live.ts` | dòng 57–140 | 57–140 | 308 |
| 6 | `app/src/lib/features/command-palette/palette.ts` | dòng 100–234 | 100–234 | 545 |
| 7 | `app/src/lib/features/command-palette/StudioPalette.svelte` | dòng 60–120 | 60–120 | 188 |
| 8 | `app/src/app/StudioPage.svelte` | dòng 253–271 | 253–271 | 76 |
| 9 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 579–627 | 579–627 | 220 |

## Mục tiêu

Viết tới Chương 40, quên mắt Ông Sáu màu gì. Ctrl+P, gõ «@ông sáu», Ctrl+Enter: hồ sơ mở ở khung bên, đọc được ngay, con trỏ ở bài không đổi chỗ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, cả «@ong sau», tên khác «Sáu Đò» | như Mục tiêu |
| 2 | Enter | mở trang hồ sơ; Quay lại về đúng Chương, đúng con trỏ |
| 3 | Ở Bảng lệnh (Ctrl+Shift+P), gõ tên không có «@»; ở Mở nhanh (Ctrl+P) thì phải có «@» (A24) | hồ sơ xếp nhóm riêng sau Chương và bản thảo |
| 4 | Hai hồ sơ cùng tên | hàng ghi loại và Truyện hoặc Dùng chung |
| 5 | Truyện tắt Wiki | không có nhóm hồ sơ; gõ «@» thì nói Wiki đang tắt |
| 6 | Hồ sơ đã gộp; ở Lưu trữ | mở hồ sơ đích; không hiện |
| 7 | Cửa sổ hẹp không đủ chỗ cho khung bên | hỏi như luật 25/12 |
| 8 | Bấm liên kết sang hồ sơ khác trong khung bên | đổi trong khung đó, không đổi trang |
| 9 | Đổi tên hồ sơ ở trang Wiki rồi quay lại khung | khung đọc lại |
| 10 | 5.000 hồ sơ | gợi ý hiện dưới 200 ms, gõ không khựng; **Chương hiện ngay, không chờ hồ sơ**; hồ sơ có trạng thái đang đọc và lỗi riêng |
| 10b | Khung chính là bản thảo ở Thư viện; Wiki bị tắt khi khung hồ sơ đang mở | tìm hồ sơ Dùng chung; khung nói Wiki đang tắt, bản văn không đổi |
| 11 | Truyện chưa bật Dữ kiện theo mốc | nhóm ở trang hồ sơ và khung bên ghi «Tình trạng»; bật thì «Tình trạng tại mốc» |

## Phạm vi sửa

`app/src/lib/features/command-palette/`, `app/src/lib/features/studio-tabs/` (loại khung chứa một màn chỉ đọc), `app/src/lib/features/wiki-browse/`, `app/src/app/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Gợi ý đọc bằng `wiki_profile_list` (không dùng `wiki_profile_find`: chỉ khớp trọn tên), đọc hết trang rồi lọc ở giao diện theo tên và tên khác đã bỏ dấu, theo Truyện đang viết cộng hồ sơ Dùng chung đã dùng ở Truyện.
- Khung bên chỉ **đọc**; «Soạn» mở trang Wiki như nay. Khung giữ loại màn và tham số để [P-E68](P-E68-soan-thao-nho-bo-cuc.md) lưu và [P-E49](P-E49-cong-cu-o-khung-phu.md) mở rộng, không đổi dạng.
- **Tên nhóm (ca 11)** theo cờ `wiki.time` của Truyện chứa hồ sơ, đọc bằng `cfg_scope_get`; hồ sơ Dùng chung lấy theo Truyện đang viết khi mở ở khung bên, theo Thư viện khi mở từ Thư viện. Chưa đọc được cờ thì ghi «Tình trạng». Khác A1.2 #40: ghi Chỗ lệch. Nay khóa `wiki_browse.group.status` ghi cứng.
- Khung hồ sơ là một loại của `Frame`, cùng cách `snapshot` của P-E25: mọi vòng đi qua `frames` ở `StudioPage` phải bỏ qua nó. Khung truyền hàm mở hồ sơ, không dùng `href`; không có nút sửa của P-E05.
- Dòng chân có «@ Wiki», bỏ «# thẻ» vì thẻ chưa làm.
- Chưa làm xong phần gợi ý thì không được để nhãn «Chỉ hồ sơ Wiki».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** soạn hồ sơ ở khung bên; Timeline ở khung bên (P-E49); chèn liên kết vào bài ([P-E47](P-E47-ten-wiki-trong-vung-viet.md)).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa; đi hết bằng bàn phím.
- [x] Được đổi ca «@ không ra gì» ở `studio-palette.spec.js` (giữ phần «#») và ba chỗ chờ «Tình trạng tại mốc» ở `wiki-browse.spec.js`, `wiki-live.spec.js`.
- [ ] **Người kiểm:** Telex ở ô tìm trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1434 đã duyệt Đạt.

## Không làm

Đổi cách xếp hạng Chương và bản thảo.

## Bàn giao

Người làm: Hope23232 · Claude Code. Đã đọc 9/9.

- **Kết quả** «@» ở Bảng lệnh và Mở nhanh tìm hồ sơ theo tên và tên khác; Enter mở trang, Ctrl+Enter mở khung bên chỉ đọc, focus và con trỏ ở lại bài. Tên đúng chữ đã gõ đứng đầu, để Enter không mở nhầm «Con gái Ông Sáu».
- **Cách làm** `command-palette/profiles.ts` đọc hồ sơ riêng, nhớ danh sách của lần mở trước. `Frame.screen` (mã màn, tham số dạng chữ) là loại khung mới, `docId` rỗng; tìm khung bằng cả `screen`. Khung dựng lại `WikiProfileView` với prop `beside`, không có trang thứ hai.
- **Ca đỏ** `tests/studio-profiles.spec.js`: 18 ca đỏ trên mã cũ, ca 5 và 10 đỏ ở phần hồ sơ. Ca 1, 6–11 thử thêm bằng cách phá đúng chỗ trong mã mới: đều đỏ đúng dòng của nó.
- **Số đo** 5.000 hồ sơ trên cầu mẫu: từ phím gõ tới lúc vẽ xong gợi ý dưới 200 ms (ca 10 đo). Lõi trên Linux, bản tối ưu không LTO, đọc hết 10 trang cỡ 500: 216 ms khi có tóm tắt, 917 ms khi mọi hồ sơ trống tóm tắt. Nên **lần mở đầu tiên** ở kho cỡ đó, hồ sơ ra sau hơn 200 ms, trong lúc ấy có dòng «Đang đọc hồ sơ Wiki…»; từ lần sau có ngay danh sách đã nhớ. Chưa đo trên Windows.
- **Đọc ngoài mục lục** `CommandPalette.svelte`, `WikiProfile.svelte`, `StudioTabs.svelte`, phần dựng khung của `StudioPage.svelte`: phải sửa; `wiki_reader.rs` 489–578: phạm vi của `wiki_profile_list`.
- **Chỗ lệch bản sao** A1.2 #40: nhóm ghi «Tình trạng» khi chưa bật Dữ kiện theo mốc (ca 11). A24: dòng chân bỏ «# thẻ»; hàng hồ sơ thêm Truyện hoặc Dùng chung (ca 4). A23 không vẽ hồ sơ ở khung bên: dựng theo trang hồ sơ, bớt lề. Bản sao canvas `1798520565-0dc5`; phần hình ở [nợ hình](../phat-trien/no-hinh/P-F15.md).
- **Chạm PR đang mở** #1398 (`WikiProfile`, `WikiProfileView`, khóa `wiki_browse.profile.compose` trùng tên trùng chữ), #1410, #1413 (`StudioPage`, `tabs.ts`, `StudioTabs`): bên gộp sau lấy main.
- **Còn mở** Người kiểm: Telex ở ô tìm trên Windows.
- **Câu hỏi cho TL** 1) Ca 10 có tính lần mở đầu tiên của kho 5.000 hồ sơ không? Nếu có thì cần lõi trả danh sách gọn chỉ có tên (phiếu lõi), vì phiếu này không sửa Rust. 2) «Soạn» ở khung bên mở trang hồ sơ như phiếu ghi. Khi #1398 gộp, có nên mở thẳng trang soạn không?
- **Tiêu hao** một phiên.

**Đóng phiếu (TL, 30/12):** PR #1434 đã gộp vào `main` qua PR ghép #1500. Hai mục Nên sửa (Bảng lệnh khi đọc hồ sơ lỗi, trả lời cũ của `readFeatures`) sang P-F77.
