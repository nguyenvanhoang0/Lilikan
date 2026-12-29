# P-E26 · Viết tiếp và thanh trạng thái trong Soạn thảo thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** mở app, Thư viện, thanh trạng thái Soạn thảo.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Thanh trạng thái tách hai mục theo chủ dự án chốt 29/12 08:09. TL soát và mở 29/12 08:45: phiếu trước đã gộp, số dòng tính lại; chưa mô phỏng. TL sửa theo mô phỏng [#1119](https://github.com/nguyenvanhoang0/Lilikan/pull/1119). TL sửa 29/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0830.md), mục 6.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1119 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md), [P-E07](P-E07-noi-muc-tieu-viet.md) đã gộp); **Mở khóa** [P-E57](P-E57-cai-dat-soan-thao-that.md)

## Mục lục đọc

**14 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E26`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/resume/resume.ts` | dòng 1–80 | 1–80 | 349 |
| 2 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 1–60 | 1–60 | 214 |
| 3 | `src-tauri/src/editor.rs` | dòng 274–287 | 274–287 | 31 |
| 4 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 121–143 | 121–143 | 221 |
| 5 | `app/src/lib/features/resume/status.ts` | dòng 1–16 | 1–16 | 56 |
| 6 | `app/src/lib/features/resume/status.ts` | dòng 110–150 | 110–150 | 177 |
| 7 | `app/src/lib/features/settings-general/settings.ts` | dòng 20–40 | 20–40 | 53 |
| 8 | `app/src/lib/features/settings-general/live.ts` | dòng 1–60 | 1–60 | 188 |
| 9 | `app/src/lib/workspace/edit-handover.ts` | dòng 1–30 | 1–30 | 219 |
| 10 | `app/src/lib/workspace/writing-session.ts` | dòng 344–435 | 344–435 | 410 |
| 11 | `app/src/app/App.svelte` | dòng 893–920 | 893–920 | 141 |
| 12 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 199–230 | 199–230 | 101 |
| 13 | `crates/lilikan-core/src/modules/m08_journey/goal_list.rs` | dòng 63–86 | 63–86 | 114 |
| 14 | `docs/thiet-ke/van-ban/P10b-Danh-muc-cai-dat.md` | dòng 38–43 | 38–43 | 165 |

## Mục tiêu

Tác giả gõ ở khung Chương 11, đóng app. Mở lại, app vào thẳng Chương 11 đúng chỗ (Bản đồ trang §2); về Thư viện, bấm thẻ Viết tiếp cũng tới đó. Nếu bản đó không còn (bộ thử dựng bằng cách sửa kho), dải báo nói rõ mất phiên bản nào và đang mở bản nào thay.

## Phạm vi sửa

`app/src/lib/features/resume/`; chỗ gắn ở `App.svelte`, `StudioPage.svelte`, `DocPane.svelte`, `LibraryPage.svelte`; `lib/workspace/writing-session.ts`; `app/src/lib/bridge/`; `app/tests/resume.spec.js`; `features/settings-general/` để thêm mã `today_goal` và lưu `ui.status_items` ở `live.ts`; một dòng thiết lập ở `docs/phat-trien/sqlite/danh_muc_ma.toml` và tệp sinh (phiếu cho phép). Không sửa luật ở lõi.

## Hợp đồng

- Thẻ, dải báo và thanh là **phần của Thư viện và Soạn thảo**, không phải màn có tuyến: gắn thẳng, không thêm `register.ts`; giữ `register.sample.ts` cho màn mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Viết tiếp theo **khung đang sửa**, không theo bản chính (chốt 28/12 08:38).
- Chọn câu: có `lost_version_id` thì là mất phiên bản, kể cả khi mở từ khung dự phòng; `notfound.object` không nói «đang ở Lưu trữ» và không có «Xem trong Lưu trữ»; không có gì để mở thì không hiện dải.
- Thanh trạng thái: số tiếng, đang lưu, chưa lưu tính **theo từng Doc**, không lấy của khung khác.
- **Hai mục riêng trên thanh trạng thái:**
  - «Độ dài chương dự kiến», mã `chapter_goal` sẵn có: phần trăm theo số tiếng của Chương. Số dự kiến là **một thiết lập theo máy** ở Cài đặt › Soạn thảo, mặc định 2.000 tiếng (P10b; A26 đã chốt), không đặt cho từng Chương. Thêm khóa `ed.chapter_length` vào `[setting.local]`: `chu = "n3"`, `kieu = "int"`, `mac_dinh = 2000`; ô nhập ở [P-E57](P-E57-cai-dat-soan-thao-that.md). Phần trăm không chặn ở 100: [P-E56](P-E56-don-loi-nho-tren-man.md) ca 10 sửa dòng đó, phiếu này không sửa lại.
  - «Mục tiêu hôm nay», mã mới `today_goal`, tắt sẵn: đọc qua lệnh của [P-E07](P-E07-noi-muc-tieu-viet.md); mục tiêu ngày đã ghim của Truyện đang viết, không có thì của cả Thư viện (`scope = all`, lọc ở màn vì phạm vi trống trả mục tiêu của mọi Truyện), nhiều thì mục ghim trước. Đo bằng tiếng ghi «450 / 800 tiếng», đo bằng phút ghi «25 / 60 phút»; chưa đo đủ hoặc tạm dừng thì dùng câu của P-E07. Không có mục tiêu ngày hoặc tắt M8 thì ẩn.
- **Một bộ mã:** thanh đổi sang mã đã đăng ký ở `settings-general/settings.ts` (`chars`, `review_queue`, `chapter_goal`, `session_time`, `edit_right`, `last_backup`), vì mã lạ bị bỏ qua khi đọc. Bật, tắt từng mục ở Cài đặt hay ở menu trên thanh đều lưu vào `ui.status_items`.
- Mục chưa có nguồn số liệu (ngôn ngữ của Doc, số Ý tưởng, thời gian phiên): ẩn khỏi thanh.
- Tên phiên bản đã mất: luôn dùng câu không tên, vì `ver_list` chỉ trả phiên bản đang dùng; `archived` có câu riêng; `document_start` thì phiên bản vẫn còn nên hiện tên.
- Thẻ Viết tiếp không ghi số đoạn: điểm chỉ có ID đoạn.
- `findStartupResume` nay bỏ `fallback`, `reason`, `lost_version_id`: mang đủ ba trường tới dải báo.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; bốn tab, tám khung.
- **Ngoài miền:** Viết tiếp giữa hai máy; mất cùng lúc Chương đang viết và phiên bản của Doc dự phòng (lõi không cho phân biệt, chỉ nói mất phiên bản); Hoàn tác lượt dời điểm Viết tiếp.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Bật cả hai mục: mỗi mục một số, đổi Truyện thì mục tiêu hôm nay đổi theo; tắt M8 thì chỉ còn độ dài Chương.
- [ ] Bốn trường hợp mở lại: đúng chỗ; mất phiên bản; Doc ở Lưu trữ; không còn gì.
- [ ] Khung đang sửa lưu lỗi, tác giả nhìn sang khung chỉ đọc của Doc khác: thanh vẫn báo lỗi của Doc đang sửa, có Thử lại.
- [ ] Bật, tắt đủ mười ba mục ở Cài đặt: thanh đổi theo, mở lại app vẫn đúng.
- [ ] Kho có mục tiêu của Truyện khác, không có mục tiêu Thư viện: không hiện nhầm.
- [ ] Bản mẫu và bản thật cùng một bộ câu.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi cách lõi ghi điểm Viết tiếp.

## Bàn giao

Điền trước khi mở PR.
