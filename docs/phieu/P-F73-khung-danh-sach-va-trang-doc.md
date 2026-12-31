# P-F73 · Khung «danh sách và trang đọc» dùng chung; danh sách Timeline là nơi dùng đầu tiên

- **Tạo lúc** 2026-12-30 21:25 (UTC+07:00)
- **Ảnh hưởng đến** Lưu trữ, Tiến độ, Cần xử lý, Thuật ngữ, trang Truyện và trang Quyển.
- **Bản sửa của** Không có. Chủ dự án chốt 30/12 21:05 viết phiếu này; hình chốt ở A1.2 #121. Mã nay chưa có phần chung nào, mỗi màn một kiểu dòng. TL sửa 30/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2130.md). TL chốt 30/12 theo mô phỏng vòng 2 [#1520](https://github.com/nguyenvanhoang0/Lilikan/pull/1520).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1520 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-F57](P-F57-ghi-lan-dang-dung-ban.md), [P-F65](P-F65-trang-luu-tru-xem-duoc-chu.md), [P-F67](P-F67-can-xu-ly-mo-dung-cho.md), [P-F76](P-F76-thuat-ngu-danh-sach-va-trang-doc.md)

## Mục lục đọc

**9 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F73`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/P-danh-sach-moi.md` | dòng 1–51 | 1–51 | 894 |
| 2 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 135–135 | 135–135 | 89 |
| 3 | `docs/thiet-ke/bang/P-danh-sach-moi.dc.html` | dòng 494–556 | 494–556 | 183 |
| 4 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 117–135 | 117–135 | 90 |
| 5 | `app/src/lib/ui/basic/SelectableList.svelte` | dòng 1–130 | 1–130 | 368 |
| 6 | `app/src/lib/features/scene-forms/TimelineList.svelte` | dòng 1–150 | 1–150 | 470 |
| 7 | `app/src/lib/features/scene-forms/Timelines.svelte` | dòng 1–83 | 1–83 | 291 |
| 8 | `app/src/lib/ui/basic/roving.ts` | dòng 1–21 | 1–21 | 140 |
| 9 | `app/tests/live-timelines.spec.js` | dòng 120–207 | 120–207 | 351 |

## Mục tiêu

Thư viện › Timeline: bên trái là cột hẹp ghi tên từng Timeline theo hai nhóm «Thuộc Truyện», «Độc lập»; bấm «Mùa gió chướng» thì bên phải hiện ngay vài cảnh cuối; bấm đúp hoặc Enter mới mở. Các màn khác chỉ việc đưa dữ liệu vào khung này, không tự vẽ danh sách nữa.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím | như Mục tiêu |
| 2 | ↑ ↓, Home, End; giữ ↓ qua 50 mục | mục chọn đổi ngay; trang đọc chỉ đổi khi dừng, không nháy, kết quả về trễ của mục cũ bị bỏ |
| 3 | Enter, bấm đúp | làm việc chính của mục (nơi dùng cho); mục không có việc chính thì không làm gì |
| 4 | Gập, mở một nhóm bằng chuột, bằng ← → | nhớ trong phiên theo từng màn; mục đang chọn nằm trong nhóm vừa gập thì focus lên đầu nhóm |
| 5 | Vùng khung hẹp dưới 860 px | chỉ còn danh sách; bấm mục thì trang đọc thay chỗ, có nút «Danh sách» và Esc để về đúng mục, đúng chỗ cuộn |
| 6 | 3.000 mục | mở dưới 200 ms trên Linux, cuộn liền, Ctrl+End tới đúng mục cuối; trình đọc màn hình đọc đúng «mục 5 trên 3.000» |
| 7 | Tìm trong danh sách; tìm không ra; bỏ tìm | lọc theo hàm nơi dùng cho; nhóm rỗng thì ẩn; câu riêng và «Xóa tìm»; bỏ tìm thì mục đang chọn còn chọn |
| 8 | Đang đọc, lỗi, trống; lỗi **riêng** ở trang đọc | mỗi nửa một trạng thái; lỗi ở trang đọc không làm mất danh sách, có «Thử lại» tại chỗ |
| 9 | Mục đang chọn biến mất (bị cất, xong việc) | chọn mục kế, hết phía sau thì mục trước; focus không rơi về `body` |
| 10 | Mở mục rồi quay lại | đúng mục, đúng chỗ cuộn, đúng chữ đang tìm |
| 11 | Timeline: thêm mới, Timeline trống, Timeline tắt, kho chỉ đọc | như màn hiện nay; Timeline trống có câu của A25 và nút «Mở Timeline» |

## Phạm vi sửa

`app/src/lib/ui/list-reader/` (mới) và một mục ở danh mục thành phần; `app/src/lib/features/scene-forms/` (`TimelineList`, `Timelines`, `TimelinesSample`, `vi.json`); `app/src/lib/i18n/vi.json`; `app/tests/` (một tệp mới cho khung; ca danh sách Timeline sẵn có đổi theo hình mới); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust, không lệnh mới.

## Hợp đồng

- Khung không biết gì về Timeline hay Truyện: nhận nhóm, mục, cách vẽ một dòng, cách vẽ trang đọc, việc chính, hàm lọc. Nút và ⋯ chỉ ở trang đọc; dòng chỉ có số, tên, một dữ kiện và chấm.
- Cột trái rộng 380–520 px. Ngưỡng 860 px đo theo **vùng khung**, không theo cửa sổ.
- Dùng lại `nextIndex` của `roving.ts` và cách chọn một điểm dừng Tab của `SelectableList`, nhưng **không sửa** `SelectableList`: nó mở ngay khi bấm một lần, không có nhóm, vẽ hết mọi dòng, và các hộp khác đang dùng.
- **Trình đọc màn hình:** danh sách là `role="listbox"`, mỗi nhóm `role="group"` có tên; đầu nhóm là nút riêng có `aria-expanded`, đứng ngoài các `option`. `aria-posinset`, `aria-setsize` tính trên **mọi mục đang hiện**, để ra «mục 5 trên 3.000».
- Trang đọc đổi sau 150 ms đứng yên (hằng trong khung, không vào tệp tham số). Chiều cao dòng do nơi dùng truyền, cố định trong một danh sách. Nhóm gập, mục chọn, chỗ cuộn, chữ tìm nhớ trong bộ nhớ theo mã màn.
- Nhóm «Thuộc Truyện» đứng trước «Độc lập». Ba ca ở `live-timelines.spec.js` trái với hình mới (bấm một lần là mở; đủ 1.000 phần tử; Độc lập đứng trước): đổi kỳ vọng, kể ở Bàn giao.
- Có chỗ cho ô tìm, «Nhóm theo», nút thêm ở đầu cột trái; nơi dùng không cần thì bỏ trống.
- **Trang đọc của Timeline:** tên, chủ, số cảnh, nút «Mở Timeline». Timeline của Truyện hiện ba cảnh **cuối theo thứ tự kể**, đọc bằng `tl_view_get`; không hiện giờ, vì lệnh đó không trả giờ. Timeline độc lập chỉ có số mục: chưa có lệnh liệt kê, không thêm lệnh ở đây. Lệnh sẵn có không trả đủ thì chỉ hiện số cảnh, ghi Bàn giao.
- Chọn nhiều bằng Ctrl, Shift: chừa đường để thêm sau (kiểu dữ liệu của mục chọn là danh sách); [P-E91](P-E91-sap-lai-trang-quyen.md) Phần 3 làm, [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md) dùng lại.
- [P-F14](P-F14-cot-cong-cu-va-cot-timeline.md) (#1425) đang sửa `scene-forms/`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 900, 1.100, 1.440 và 1.920 px; sáu chủ đề; chuột, bàn phím, trình đọc màn hình.
- **Ngoài miền:** Kệ Truyện, Wiki, Kho ảnh (giữ kiểu lưới, trang); kéo thả để xếp ([P-E82](P-E82-sap-lai-trang-truyen.md), [P-E91](P-E91-sap-lai-trang-quyen.md)).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Khung và mục ở danh mục thành phần
- [x] Danh sách Timeline
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 2, 5, 6, 9 có ca riêng cho khung trên dữ liệu mẫu.
- [x] Danh sách Timeline cũ không còn đoạn CSS dòng riêng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1534 đã duyệt Đạt.
- [ ] **Người kiểm:** xem trên Windows ở 125 %.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi hình của màn khác.

## Bàn giao

- **Đã đọc:** 9/9. Đọc thêm: `lenh_nen_v0.toml` dòng `tl_view_get`, `tl_narrative_list` (nguồn cảnh cuối); A25 §3 bản HTML (cây khối cột trái).
- **Đã xong:** khung `ui/list-reader/` có mục ở danh mục thành phần; danh sách Timeline dùng khung, bỏ CSS dòng riêng. Đủ 11 dòng Bảng ca.
- **Dùng khung:** nơi dùng đưa `view` (mã màn, ghép kho nếu cần), `groups`, `row`, `rowHeight`, `load`, `reader`, `onprimary`, `filter`. `load` trả dữ liệu cho trang đọc; khung tự bỏ kết quả trễ, báo lỗi, thử lại. Chiều cao đổi bằng `--list-reader-height`.
- **Ca đổi kỳ vọng** ở `live-timelines.spec.js`: bấm một lần là xem, bấm đúp mới mở; đủ 1.000 đọc ở `aria-setsize`; Thuộc Truyện đứng trước. Ở `scene-forms.spec.js` bỏ ca viên nhãn chủ vì hình mới không còn viên đó.
- **Kiểm:** Playwright 13 tệp liên quan (292 ca), `node --test` 631 ca, `check`, `lint`, `format:check`, các bộ kiểm Python đạt. `cargo test`: 3 ca `p_c13_…read_only…`, `…denies_effective_index_write…` đỏ khi chạy bằng root (root bỏ qua quyền chỉ đọc), chạy bằng người dùng thường thì xanh; PR không sửa Rust. Cả bộ Playwright để CI chạy. Từng hành vi của ca 2, 5, 6, 9, 10 đã thử bỏ đi, ca tương ứng đỏ.
- **Chỗ lệch bản sao** (A25, P-danh-sach-moi): nhãn «Cảnh cuối theo thứ tự kể» thay «Cảnh gần nhất», số cảnh hoặc «Dự kiến» thay giờ, vì không có giờ; tên dài cắt một dòng vì dòng cao cố định; vùng hẹp Enter mở mục theo ca 3, Space xem mục, còn bản sao cho Enter xem mục; khung cao theo cửa sổ, trong Thư viện nằm dưới Kệ Truyện nên trang vẫn cuộn.
- **Ngoài danh sách tệp:** `scenes.ts`, `sample.ts` bỏ trường `fresh` của Timeline không còn ai đọc; `last-scenes.ts` mới.
- **Còn mở:** ô Người kiểm; phần hình ở [nợ hình](../phat-trien/no-hinh/P-F73.md).
- **Tiêu hao:** 1 phiên; không đọc được % hạn mức.

**Quyết định TL 30/12 (#1534), đã làm:** Timeline của Truyện đọc `tl_narrative_list`, ba cảnh cuối đã có bản văn, chưa có thì cảnh dự kiến; Timeline độc lập đọc `tl_view_get`, ba mục cuối, nhãn «Sự kiện cuối». Có ca «40 cảnh đã viết, 2 cảnh dự kiến».

**Câu hỏi cho TL:** không có.

**Đóng phiếu (TL, 30/12):** PR #1534 đã gộp vào `main` qua PR ghép #1589. Mục Nên sửa (mục biến mất lúc màn đang đóng) sang P-F67 hàng 17.
