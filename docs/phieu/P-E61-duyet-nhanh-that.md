# P-E61 · Duyệt nhanh ý ngay trên danh sách bằng G, S, A

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1161](https://github.com/nguyenvanhoang0/Lilikan/pull/1161). TL viết lại 31/12: A26 đã đổi sang danh sách và trang đọc; nhận P-F55. TL sửa 31/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1730.md). TL sửa 31/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0230.md). TL sửa 31/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1930.md). TL sửa 1/1 theo [kiểm định mã nguồn 1/1 1:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/0148.md), mục 3. TL sửa 1/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0330.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-T25](P-T25-danh-sach-va-trang-doc.md) ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) #1042, [P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md), [P-B46](P-B46-noi-trang-y-tuong.md) đã gộp) ([P-E52](P-E52-lenh-tauri-duyet-nhanh.md) đã gộp #1138) ([P-F73](P-F73-khung-danh-sach-va-trang-doc.md) đã gộp #1534); **Mở khóa** [P-E46](P-E46-dua-y-vao-wiki-tren-man.md)

## Mục lục đọc

**8 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E61`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 134–163 | 134–163 | 265 |
| 2 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 95–130 | 95–130 | 199 |
| 3 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 300–372 | 300–372 | 248 |
| 4 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 500–585 | 500–585 | 214 |
| 5 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 610–700 | 610–700 | 166 |
| 6 | `crates/lilikan-core/src/modules/m01_idea/lifecycle.rs` | dòng 45–86 | 45–86 | 151 |
| 7 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 640–650 | 640–650 | 334 |
| 8 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 250–261 | 250–261 | 215 |

## Mục tiêu

Tối đến, mở tab Ý tưởng: «Mới ghi · còn 10», ý đầu đang chọn, trang đọc ở bên cạnh. Bấm G, G, A: giữ hai, cất một. Ctrl+Z, ý vừa cất về đúng chỗ. Đọc tiếp bằng ↓ rồi đóng app; mở lại đúng ý đang xem. Nay muốn đổi vòng đời phải mở từng ý rồi chọn trong một ô, và không có cách nào làm liền tay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng phím và chỉ bằng chuột (ba nút «Giữ G», «Để sau S», «Lưu trữ A» ở trang đọc) | như Mục tiêu |
| 2 | Không còn ý Mới nào trong danh sách đang hiện | dừng, «Đã duyệt hết ý mới», không chọn ý ở nhóm khác; bấm A lần nữa không làm gì |
| 2b | 10 ý Mới, bắt đầu từ ý thứ 6, chấm xong ý 10 | sang ý 1: hết phía sau thì lấy ý Mới đầu tiên phía trước |
| 3 | Tự chọn một ý ở «Giữ lại» rồi bấm S | chuyển nhóm và **ở lại chính ý đó**, như [P-T25](P-T25-danh-sach-va-trang-doc.md) đã chốt |
| 4 | Nhóm theo thẻ hay theo nơi dùng; đang có chữ tìm | ý kế là ý **Mới** kế tiếp theo đúng thứ tự đang hiện, qua cả ranh giới nhóm |
| 4b | Bấm G rồi Ctrl+Z; nhóm theo thẻ, chấm ba ý liền | ý về đúng vị trí cũ; các ý khác không đổi chỗ |
| 4c | Thư viện lọc «Tất cả», một Truyện bật duyệt ý, một Truyện tắt | vẫn chia theo vòng đời. Ý của nơi đang tắt ở nhóm cuối «Chưa bật duyệt ý», không tính vào «còn N», không được chọn làm ý kế; G, S không nhận. Trang đọc của ý đó có một dòng kèm lối bật ở Bộ công cụ, thay cho nút Giữ, Để sau |
| 5 | Giữ phím G; lượt ghi trước chưa xong | một lần bấm một ý; phím sau chờ lượt trước |
| 6 | Focus ở ô tìm, ô ghi ý, trong hộp; đang ghép Telex; có Ctrl, Alt | G, S, A là chữ thường |
| 7 | Ghi lỗi | ý ở nguyên, câu báo và «Thử lại» (cùng `op_id`) ngay ở trang đọc, focus ở lại (HD-141, 144) |
| 7b | Chấm Giữ, đổi thành Để sau ở bảng cạnh bản văn, rồi Hoàn tác lượt Giữ | không đè: nói ý đã được đổi ở nơi khác, hiện giá trị nay, hỏi có vẫn hoàn tác không |
| 7c | Lượt Giữ đã ghi mà mất phản hồi, bấm «Thử lại» | xong, không báo «đã đổi ở nơi khác»: ý đã ở đúng vòng đời đích thì coi là xong, xét trước vòng đời mong đợi |
| 7d | Ý vừa vào Lưu trữ ở nơi khác | «Ý này đã vào Lưu trữ» kèm «Khôi phục», lý do riêng của lõi |
| 8 | Tắt duyệt ý (`idea.review`) ở Truyện; kho chỉ đọc; tắt Ý tưởng | danh sách không chia theo vòng đời, G và S không nhận, không có ô mờ nào; A vẫn chạy vì thuộc `idea.quick`. Chỉ đọc: nút mờ kèm lý do. Tắt hẳn: theo luật sẵn có |
| 9 | Cửa sổ hẹp, chỉ còn một cột | phím chạy ở danh sách; bấm nút ở trang đọc thì hiện ý kế |
| 10 | 1.000 ý; đang duyệt mà ghi thêm ý ở nơi khác | không giật; ý mới vào đầu nhóm, ý đang chọn không đổi |
| 10b | 60 ý Mới nằm sau 200 ý đã giữ | «còn 60» đúng ngay khi mở; không báo «Đã duyệt hết ý mới» khi còn trang chưa đọc |
| 11 | «Sửa» ở trang đọc rồi bấm ↓; lưu lỗi; đang sửa mà gõ G, S, A | lưu xong mới sang ý kế; ở lại, đủ chữ; là chữ thường |
| 12 | ⋯ của ý ở đầu trang đọc | đủ mọi lệnh đang có, gồm «Viết từ ý này» và «Sao chép để dùng riêng…» |

## Phạm vi sửa

`app/src/lib/features/ideas/`, `app/src/lib/features/idea-capture/` (bỏ lối vào màn Duyệt nhanh mẫu), `app/src/lib/bridge/`, cầu mẫu, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `crates/lilikan-core/src/modules/m01_idea/` (`lifecycle.rs`, `ideas.rs`, `commands.rs`) và bộ thử, `src-tauri/src/idea.rs`, mô tả `idea_lifecycle_set`, `idea_list` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép); tệp sinh.

## Hợp đồng

- Chủ dự án chốt 30/12 17:09: chấm ngay trên danh sách theo A26 thay cho màn từng thẻ. Dùng `idea_lifecycle_set`, `idea_archive`, `idea_restore`. Sáu lệnh `idea_review_*` không màn nào gọi: **bỏ** cả lệnh lẫn bản danh sách cũ ở `ideas.rs` (`collect_page`, `list_ideas`, `search_ideas`); các ca tìm, lọc, thẻ chuyển sang `idea_list`; ca của riêng sáu lệnh thì bỏ, kể tên ở PR. Ba bảng `local_idea_review_*` để yên (chỉ nằm trên máy, không vào gói), `review_action` trong danh mục ghi «không còn dùng»; không migration. Một commit riêng, thêm `m01_idea/`, `src-tauri/src/idea.rs`, `lenh_nen_v0.toml` vào Phạm vi (phiếu cho phép).
- `idea_lifecycle_set` thêm vòng đời **mong đợi**, không bắt buộc: lệch thì `conflict.state` kèm giá trị nay (ca 7b).
- **Thứ tự:** lõi xếp theo lần sửa gần nhất và mỗi lượt đổi vòng đời cũng là một lần sửa. Màn giữ thứ tự chụp lúc mở danh sách, chỉ xếp lại khi đổi bộ lọc hay cách nhóm; ý ghi thêm vào đầu nhóm. Không đổi cách ghi ngày sửa ở lõi.
- Truyện mới bật sẵn duyệt ý: [P-F62](P-F62-bo-cong-cu-noi-that.md) hàng 17.
- Ctrl+Z hoàn tác lượt chấm khi focus ở danh sách hay trang đọc; ở ô chữ là hoàn tác chữ. Đi chung chỗ nhớ của [P-F74](P-F74-ctrl-z-hoan-tac-luot-cau-truc.md) nếu phiếu đó đã gộp.
- Dựng trên khung danh sách và trang đọc của [P-F73](P-F73-khung-danh-sach-va-trang-doc.md); hình hàng, trang đọc, nhóm theo A26 sau [P-T25](P-T25-danh-sach-va-trang-doc.md). Ô «Vòng đời» và nút «Lưu trữ» cũ bỏ ở đây.
- Ý đang xem nhớ theo phạm vi, trong máy; ý đã mất thì chọn ý đầu của «Mới ghi».
- Trang Ý tưởng nhận `?id=<ID>`, mở đúng ý.
- Tên ý khi không có tiêu đề là dòng đầu của nội dung, cả ở câu báo.
- Nhóm theo vòng đời thì mỗi nhóm một lượt đọc riêng bằng `lifecycle_code` sẵn có. `idea_list` trả thêm cờ «nơi này có bật duyệt ý» ở mỗi hàng và số ý Mới được tính. Nhóm theo thẻ, nơi dùng thì đọc tiếp trang sau trước khi báo hết. [P-G02](P-G02-tim-y-bang-vai-tu-roi.md) cũng sửa `idea_list`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 1.000 ý.
- **Ngoài miền:** gắn thẻ khi đang chấm; chấm nhiều ý một lượt; duyệt cạnh bản văn.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Trường ở lõi, danh sách và phím
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đi hết chỉ bằng bàn phím, qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Ghi ý nhanh, bảng cạnh bản văn.

## Bàn giao

Điền trước khi mở PR.
