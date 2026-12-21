# P-B53 · Ca B40 mép thanh không đỏ chập chờn trên Windows

- **Tạo lúc** 2026-12-19 09:05 (UTC+07:00)
- **Ảnh hưởng đến** job Giao diện (windows-latest) của mọi PR; [P-B40](P-B40-mau-thanh-theo-chu-de.md) (đã xong).
- **Bản sửa của** [P-B40](P-B40-mau-thanh-theo-chu-de.md). Chủ dự án đồng ý 19/12 09:00. Ca `B40 places the {top,bottom} rail line against the page edge` (`app/tests/rail-theme.spec.js:326`) đỏ trên Windows ở #389 (hai lượt, 6211 so với 6219), #380, #402 (6269 so với 6261), lệch đúng 8 px. Không PR nào trong số đó sửa phần thanh; chạy lại thường xanh. Sửa 20/12 theo mô phỏng [#440](https://github.com/nguyenvanhoang0/Lilikan/pull/440), chủ dự án đồng ý 08:46.

- **Làn** B · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** gỡ quy tắc tạm B40 ở `duyet-pr.md` §1

## Mục lục đọc

**5 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B53`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/tests/rail-theme.spec.js` | dòng 300–360 | 300–360 | 254 |
| 2 | `docs/quy-trinh/duyet-pr.md` | 1. Máy kiểm | 9–17 | 526 |
| 3 | `app/src/lib/ui/catalog/Navbar.catalog.svelte` | dòng 1–57 | 1–57 | 128 |
| 4 | `app/src/lib/ui/token/scrollbars.css` | dòng 1–16 | 1–16 | 32 |
| 5 | `app/src/lib/ui/catalog/CatalogPage.svelte` | dòng 122–135 | 122–135 | 41 |

## Mục tiêu

Chạy job Giao diện (windows-latest) 30 lượt liền trên cùng commit: ca B40 mép thanh xanh cả 30. Hiện mép thanh và vùng kề lệch 8 px một số lượt, đúng bằng một độ rộng có thể là thanh cuộn hoặc phần đệm chưa ổn định lúc đo.

## Phạm vi sửa

`app/tests/rail-theme.spec.js`; mã thanh ở `app/src/` chỉ khi bằng chứng cho thấy lỗi bố cục thật (ghi lý do trong PR, và khi đó lỗi là của sản phẩm, phải có ca tái hiện ổn định).

## Hợp đồng

- Bằng chứng trước: ghi hộp của thanh và vùng kề **đọc trong cùng một `evaluate()`** (hai lần `boundingBox()` rời có thể bị cuộn trang xen giữa), `scrollY`, `scrollbarGutter`, `clientWidth`/`clientHeight`, `document.fonts.status`, `scrollWidth`/`clientWidth` của mục phía trên thanh, ở lượt đỏ và lượt xanh; nêu nguyên nhân 8 px trong Bàn giao.
- Bằng chứng TL đã có (job `155722222986`, `b45341c`): `rail-theme.spec.js:343`, đáy thanh 6211, vùng kề 6219, lệch 8; tọa độ quanh 6200 px cho thấy trang đang cuộn lúc đo.
- Chạy 30 lượt: một bước tạm `pnpm exec playwright test rail-theme.spec.js --repeat-each=30` trên job Windows, gỡ trước khi xin gộp. Quy tắc tạm B40 (`duyet-pr.md` §1) **không áp** cho chính PR này.
- Chỉ sửa bộ thử; nếu bằng chứng cho thấy thanh cuộn ngang của `Tabs` hay mục catalog thật sự nhảy thì dừng, báo TL mở phiếu riêng.
- Không nới `toBeCloseTo` quá 1 chữ số thập phân; không bỏ qua ca. Đo sau khi bố cục ổn định (chờ theo điều kiện, không `waitForTimeout` cố định).
- Xong phiếu thì TL gỡ phần B40 của quy tắc tạm `duyet-pr.md` §1.

## Miền hỗ trợ

Không áp dụng mã MHT (ca kiểm giao diện, CI).

## Tiến độ

- [x] Bằng chứng lượt đỏ và lượt xanh
- [x] Sửa theo bằng chứng
- [x] 30 lượt Windows liền xanh, Bàn giao

## Nghiệm thu

- [x] Nguyên nhân 8 px nêu trong Bàn giao, kèm số đo.
- [x] 30 lượt job Giao diện Windows liền xanh ở ca B40.
- [x] `pnpm` lint, check, test và bốn lệnh kiểm ở `AGENTS.md` đạt (PR #472, Hà Đạt, gộp 1903ebd 20/12).

## Không làm

Đổi màu, token thanh; các ca B40 khác đang ổn định.

## Bàn giao

- **Đã đọc 12/12 mục bước + 5/5 mục phiếu**, thêm 1/1 ma-ts. Đọc thêm dòng sở hữu app trong SO_HUU, mẫu PR, phieu-viec §Bàn giao và duyet-pr §2–6 để tự duyệt, #440 và cấu hình Playwright, phông, job giao diện để tái hiện.
- **Đã xong** ở f6c6e3b. Chờ `document.fonts.ready` rồi đọc hai hộp đồng thời, giữ `toBeCloseTo(..., 1)` và kiểm màu. Không đổi sản phẩm. Đã gỡ bước lặp tạm.
- **Nguyên nhân 8 px.** [Đo Windows](https://github.com/nguyenvanhoang0/Lilikan/pull/472#issuecomment-7884021499) khi nhả phông giữa hai lần đọc cũ. Tokens cao 1420 → 1428, đẩy cả hai hộp xuống 8 px. Mép trên khớp 6211/6211 rồi 6219/6219, mép dưới 6261/6261 rồi 6269/6269. Đọc rời ghép hai thời điểm nên đỏ. scrollY giữ 0, gutter auto, khung 1280 × 800, Tokens rộng 1180/1180, Tabs cao 174.
- **Kiểm** [Windows f6c6e3b](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50604975142/job/156148153049) đạt 30/30 lượt liên tiếp (450/450), toàn bộ 361/361. Linux cục bộ 361/361 bằng Chromium hệ thống, quick_check 6/6, check, lint, format:check và mọi kiểm Python đạt. Máy thiếu sudo và Cargo, dùng CI cho Rust. Rust Linux đạt, Windows còn đỏ B33/B34 ở lượt đo.
- **Còn mở** Theo dõi Rust Windows trên PR. TL gỡ quy tắc tạm B40 sau gộp.
- **Tiêu hao** 1 phiên, không có số đo hạn mức 5 giờ trước → sau hay đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không có. Không áp dụng MHT.
