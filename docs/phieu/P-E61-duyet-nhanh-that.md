# P-E61 · Duyệt nhanh ý ngay trên danh sách bằng G, S, A; Truyện mới bật sẵn

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng.
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1161](https://github.com/nguyenvanhoang0/Lilikan/pull/1161). TL viết lại 31/12: A26 đã đổi sang danh sách và trang đọc; nhận P-F55. TL sửa 31/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1730.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F73](P-F73-khung-danh-sach-va-trang-doc.md), [P-T25](P-T25-danh-sach-va-trang-doc.md) ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) #1042, [P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md), [P-B46](P-B46-noi-trang-y-tuong.md) đã gộp) ([P-E52](P-E52-lenh-tauri-duyet-nhanh.md) đã gộp #1138); **Mở khóa** [P-E46](P-E46-dua-y-vao-wiki-tren-man.md)

## Mục lục đọc

**8 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E61`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 134–163 | 134–163 | 265 |
| 2 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 95–130 | 95–130 | 116 |
| 3 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 300–372 | 300–372 | 251 |
| 4 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 500–585 | 500–585 | 169 |
| 5 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 610–700 | 610–700 | 203 |
| 6 | `crates/lilikan-core/src/modules/m01_idea/lifecycle.rs` | dòng 45–86 | 45–86 | 151 |
| 7 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 640–650 | 640–650 | 334 |
| 8 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 248–259 | 248–259 | 121 |

## Mục tiêu

Tối đến, mở tab Ý tưởng: «Mới ghi · còn 10», ý đầu đang chọn, trang đọc ở bên cạnh. Bấm G, G, A: giữ hai, cất một. Ctrl+Z, ý vừa cất về đúng chỗ. Đọc tiếp bằng ↓ rồi đóng app; mở lại đúng ý đang xem. Nay muốn đổi vòng đời phải mở từng ý rồi chọn trong một ô, và không có cách nào làm liền tay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng phím và chỉ bằng chuột (ba nút «Giữ G», «Để sau S», «Lưu trữ A» ở trang đọc) | như Mục tiêu |
| 2 | Chấm ý cuối của «Mới ghi» | dừng, «Đã duyệt hết ý mới», không chọn ý ở nhóm khác; bấm A lần nữa không làm gì |
| 3 | Tự chọn một ý ở «Giữ lại» rồi bấm S | chuyển nhóm, chọn ý kế trong nhóm đó theo thứ tự đang hiện |
| 4 | Nhóm theo thẻ hay theo nơi dùng; đang có chữ tìm | ý kế là ý **Mới** kế tiếp theo đúng thứ tự đang hiện, qua cả ranh giới nhóm |
| 5 | Giữ phím G; lượt ghi trước chưa xong | một lần bấm một ý; phím sau chờ lượt trước |
| 6 | Focus ở ô tìm, ô ghi ý, trong hộp; đang ghép Telex; có Ctrl, Alt | G, S, A là chữ thường |
| 7 | Ghi lỗi | ý ở nguyên, câu báo và «Thử lại» (cùng `op_id`) ngay ở trang đọc, focus ở lại (HD-141, 144) |
| 7b | Chấm Giữ, đổi thành Để sau ở bảng cạnh bản văn, rồi Hoàn tác lượt Giữ | không đè: nói ý đã được đổi ở nơi khác, hiện giá trị nay, hỏi có vẫn hoàn tác không |
| 8 | Tắt duyệt ý (`idea.review`) ở Truyện; kho chỉ đọc; tắt Ý tưởng | danh sách không chia theo vòng đời, G và S không nhận, không có ô mờ nào; A vẫn chạy vì thuộc `idea.quick`. Chỉ đọc: nút mờ kèm lý do. Tắt hẳn: theo luật sẵn có |
| 9 | Cửa sổ hẹp, chỉ còn một cột | phím chạy ở danh sách; bấm nút ở trang đọc thì hiện ý kế |
| 10 | 1.000 ý; đang duyệt mà ghi thêm ý ở nơi khác | không giật; ý mới vào đầu nhóm, ý đang chọn không đổi |

## Phạm vi sửa

`app/src/lib/features/ideas/`, `app/src/lib/features/idea-capture/` (bỏ lối vào màn Duyệt nhanh mẫu), `app/src/lib/bridge/`, cầu mẫu, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `crates/lilikan-core/src/modules/m01_idea/lifecycle.rs` và bộ thử, `src-tauri/src/idea.rs`, mô tả `idea_lifecycle_set` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một trường, phiếu cho phép); tệp sinh. Cộng Phạm vi sửa của Phần 2.

## Hợp đồng

- Chủ dự án chốt 30/12 17:09: chấm ngay trên danh sách theo A26 thay cho màn từng thẻ. Dùng `idea_lifecycle_set`, `idea_archive`, `idea_restore`. Sáu lệnh `idea_review_*` để yên ở lõi, không màn nào gọi.
- `idea_lifecycle_set` thêm vòng đời **mong đợi**, không bắt buộc: lệch thì `conflict.state` kèm giá trị nay (ca 7b).
- Ctrl+Z hoàn tác lượt chấm khi focus ở danh sách hay trang đọc; ở ô chữ là hoàn tác chữ. Đi chung chỗ nhớ của [P-F74](P-F74-ctrl-z-hoan-tac-luot-cau-truc.md) nếu phiếu đó đã gộp.
- Dựng trên khung danh sách và trang đọc của [P-F73](P-F73-khung-danh-sach-va-trang-doc.md); hình hàng, trang đọc, nhóm theo A26 sau [P-T25](P-T25-danh-sach-va-trang-doc.md). Ô «Vòng đời» và nút «Lưu trữ» cũ bỏ ở đây.
- Ý đang xem nhớ theo phạm vi, trong máy; ý đã mất thì chọn ý đầu của «Mới ghi».
- Trang Ý tưởng nhận `?id=<ID>`, mở đúng ý.
- Tên ý khi không có tiêu đề là dòng đầu của nội dung, cả ở câu báo.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 1.000 ý.
- **Ngoài miền:** gắn thẻ khi đang chấm; chấm nhiều ý một lượt; duyệt cạnh bản văn.

## Phần 2 · Truyện mới bật sẵn duyệt ý (từ P-F55 cũ)

Tạo Truyện bằng «Viết tự do» hay «Kết hợp», mở Ý tưởng: danh sách chia theo vòng đời, chấm được bằng G, S, A (chủ dự án chốt 30/12 17:09), không phải tìm chỗ bật. Nay chỉ «Lập kế hoạch» có.

| # | Tình huống | Được |
|---|---|---|
| 11 | Tạo Truyện với từng cách viết | ba cách đầu có, «Tự chọn từ đầu» không |
| 12 | Truyện tạo trước phiếu này | giữ nguyên |
| 13 | Tắt rồi đổi sang cách viết khác | vẫn tắt |
| 14 | Thư viện chưa áp bộ nào | ý ở Thư viện cũng có |
| 15 | Truyện, Thư viện **đã áp** «Viết tự do» hay «Kết hợp» trước phiếu này | theo nội dung mới của bộ, vì lượt áp chỉ lưu tên bộ: nêu ở Bàn giao; mục tác giả tự tắt vẫn tắt |

- Phạm vi: `docs/phat-trien/sqlite/danh_muc_ma.toml` (`[kit_base]`: thêm `idea.review` vào `free`, `mix`; phiếu cho phép); bộ thử `n6_framework/configuration/` và `n1_vault/rebuild/tests/`; `docs/phat-trien/hop-dong/` phần `mau-cong-cu/cfg_tools_cases.json`; cầu mẫu (`app/src/lib/bridge/sample-tools.ts`); tệp sinh.
- Khoảng 23 ca Rust đổi kỳ vọng, đúng ở hai bộ này; kể tên ở Bàn giao, không đổi ca nào khác.
- Bộ công cụ sẽ ghi Ý tưởng ở mức «Nâng cao» cho Truyện mới, vì `idea.review` thuộc mức đó. **Giữ vậy tới khi chủ dự án chốt** có đưa tính năng này về mức Cơ bản không.
- **Làm sớm:** nay chưa ai áp được bộ nào ngoài mặc định, đổi danh mục sau bản có [P-E04](P-E04-noi-bo-cong-cu.md) thì Truyện đang dùng đổi theo.
- Bảng A10 còn ghi không bật sẵn: ghi Chỗ lệch.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Trường ở lõi, danh sách và phím
- [ ] Phần 2
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của hai Bảng ca; ca 1 đi hết chỉ bằng bàn phím, qua lệnh thật.
- [ ] Phần 2: ca 11, 15 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Ghi ý nhanh, bảng cạnh bản văn.

## Bàn giao

Điền trước khi mở PR.
