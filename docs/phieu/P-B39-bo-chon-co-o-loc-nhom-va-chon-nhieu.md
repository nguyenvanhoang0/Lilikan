# P-B39 · Bộ chọn dropdown có ô lọc, nhóm và chọn nhiều

- **Tạo lúc** 2026-12-15 16:10 (UTC+07:00)
- **Ảnh hưởng đến** `app/src/lib/ui/overlay/` (thành phần mới cạnh `Dropdown`, quy tắc chọn mẫu ở `choice.ts`), `app/src/lib/ui/catalog/`, `app/tests/`, [P-B07](P-B07-lop-phu-va-bo-chon.md) (nguồn của `Dropdown`).
- **Bản sửa của** Mở rộng [P-B07](P-B07-lop-phu-va-bo-chon.md): `Dropdown` hiện chỉ chọn một, danh sách phẳng, ô lọc từ 8 lựa chọn. Canvas 15/12 (N12) đổi các nhóm chọn có «+ thêm» ở A8 và ô Chủ thể ở A0 sang dropdown có ô lọc luôn hiện, nhóm và chọn nhiều.

- **Làn** B · **Bước** Đợt 2 (2d) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** — (P-B07 đã gộp); **Mở khóa** phiếu màn Mệnh đề (A8), Soạn Wiki (A15), Wiki × Timeline (A0) khi viết

## Mục lục đọc

**6 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B39`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1321–1332 | 1321–1332 | 34 |
| 2 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1556–1556 | 1556–1556 | 94 |
| 3 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 2205–2213 | 2205–2213 | 275 |
| 4 | `docs/thiet-ke/van-ban/A12-Mau-bo-chon.md` | 3 · Chọn nhiều, bộ lọc | 36–64 | 295 |
| 5 | `docs/thiet-ke/van-ban/A12-Mau-bo-chon.md` | 4 · Quy tắc chung | 65–74 | 245 |
| 6 | `app/src/lib/ui/overlay/Dropdown.svelte` | toàn tệp | 1–358 | 960 |

Ngoài bảng: `app/src/lib/ui/overlay/choice.ts`, `keyboard.ts`, `Floating.svelte` (đọc chữ ký, không đọc cả tệp); `docs/thiet-ke/bang/A0-Trang-tong.dc.html` dòng 1310–1320 (ô Chủ thể ở Wiki × Timeline dùng cùng mẫu); `app/src/lib/text/fold-vi.ts` (bỏ dấu, bo_dau.py v1).

## Mục tiêu

Có một thành phần bộ chọn dạng dropdown: nút kích hoạt, menu có ô lọc luôn hiện, các nhóm có tiêu đề và số lượng, hàng có chấm màu, tên, dòng phụ, số đếm, chọn một hoặc chọn nhiều, chân menu «Đã chọn n» và «Bỏ chọn». Dựng ở lớp phủ, chưa gắn vào màn nào. Kiểm bằng ca Playwright trên trang catalog và bảng Nghiệm thu.

## Việc cần làm

1. **Thành phần mới** `Picker` cạnh `Dropdown` (`app/src/lib/ui/overlay/`). Đầu vào: nhãn đã qua `t()`, danh sách nhóm `{ title, options }`, mỗi lựa chọn có `value`, `label`, tùy chọn `description` (dòng phụ), `count` (số đếm bên phải, chữ đã định dạng), `swatch` (tên token màu, không mã màu cứng); `multiple`; giá trị `$bindable` (một chuỗi hoặc mảng chuỗi); `onchange`; `disabled`; đơn vị gọi tên cho chữ nút («người», «hồ sơ»…).
2. **Nút kích hoạt** mẫu «Nhãn: giá trị ▾» của `Dropdown`: chưa chọn → «Chọn <đơn vị>…» (chọn một) hoặc «Chưa chọn <đơn vị>» (chọn nhiều); một hoặc hai mục → tên nối bằng «, »; ba mục trở lên → hai tên đầu và « + n». `aria-haspopup="listbox"`, `aria-expanded`; rộng tối đa 320 px, cắt giữa chữ dài.
3. **Menu** (rộng 340 px, cao tối đa 380 px, cuộn): ô lọc `type="search"` ở đầu, luôn hiện (không phải ngưỡng 8 như `Dropdown`), chữ gợi ý «Gõ tên để lọc», lọc không phân biệt hoa thường và dấu qua `foldVi`. Mỗi nhóm một tiêu đề «Tên · n» (n là số mục còn sau lọc), nhóm không còn mục thì ẩn. Trong nhóm xếp theo số đếm giảm dần rồi theo tên (so sánh tiếng Việt). Hàng cao tối thiểu 36 px: dấu chọn, chấm màu (nếu có), tên đậm kèm dòng phụ, số đếm bên phải. Không có mục khớp: «Không có tên nào khớp “<chữ gõ>”.».
4. **Chọn một:** dấu chọn là nút radio tự vẽ (không `input` radio gốc); bấm một hàng thì chọn và đóng. **Chọn nhiều:** dấu chọn là ô tick có ✓; bấm không đóng menu; chân menu «Đã chọn n» (hoặc «Chưa chọn») và nút «Bỏ chọn».
5. **Bàn phím và hỗ trợ đọc màn hình.** Mở thì tiêu điểm vào ô lọc; ↓ xuống hàng đầu, ↑ ↓ đi qua mọi nhóm, Home, End, Enter hoặc Space chọn, Esc đóng và trả tiêu điểm về nút mà không đổi giá trị. Mỗi nhóm là `role="listbox"` có `aria-label` là tên nhóm, `aria-multiselectable` theo chế độ, hàng là `role="option"` có `aria-selected`. Đang gõ tiếng Việt có dấu (IME) thì Enter không chọn hàng.
6. **Quy tắc chọn mẫu** ở `choice.ts`: nhóm chọn một phẳng từ 4 lựa chọn vẫn dùng `Dropdown`; chọn nhiều hoặc có nhóm dùng `Picker`. Thêm hàm kiểm quy tắc cạnh `usesDropdown`, không đổi hai ngưỡng đã có.
7. **Catalog.** Mỗi biến thể một mục: chọn một có nhóm, chọn nhiều, rỗng sau lọc, 40 mục cuộn; kiểm ở năm chủ đề.

Ví dụ: «Gắn với» có hai nhóm «Nhân vật · 3» và «Địa điểm · 2», đang chọn Ông Sáu và Bến Gò → nút ghi «Ông Sáu, Bến Gò»; gõ `son` lọc ra «Sơn» ở nhóm Nhân vật, nhóm Địa điểm biến mất; chân menu «Đã chọn 2» và «Bỏ chọn».

## Phạm vi sửa

`app/src/lib/ui/overlay/` (`Picker.svelte` mới, `choice.ts`), `app/src/lib/ui/catalog/`, `app/src/lib/i18n/vi.json` (chữ nút và chân menu), `app/tests/`. Không chạm `src-tauri/`, `crates/`, `docs/phat-trien/`; không sửa hành vi `Dropdown` đang dùng.

## Hợp đồng

Không đổi lệnh, mã lỗi, kiểu hay schema.

## Dữ liệu

Không migration, không bảng mới. Danh sách và số đếm do nơi dùng đưa vào.

## Miền hỗ trợ

- Trong miền: từ 0 đến vài trăm lựa chọn; một đến vài nhóm; tên tiếng Việt có dấu và dài; lọc không dấu theo `bo_dau.py` v1; chọn một và chọn nhiều.
- **Ngoài miền:** danh sách hàng nghìn mục (không ảo hóa); kéo thả sắp xếp; chọn theo khoảng bằng Shift; thêm mục mới ngay trong menu; ba ngôn ngữ giao diện khác tiếng Việt.

## Tiến độ

- [x] `Picker`: nút, menu, nhóm, lọc, xếp thứ tự
- [x] Chọn một và chọn nhiều, chân menu, bàn phím, ARIA
- [x] Quy tắc chọn mẫu, catalog, ca Playwright, Bàn giao

## Nghiệm thu

- [x] Ca: chữ nút theo số mục chọn (0, 1, 2, 3, 5) cho cả chọn một và chọn nhiều. (Chọn một đi qua 0–1 mục, chọn nhiều đi qua cả năm mốc.)
- [x] Ca: lọc `chuong` khớp `Chương`, `d` khớp `Đoạn`; tiêu đề nhóm đổi theo số mục còn lại; nhóm rỗng ẩn; không khớp thì hiện câu «Không có tên nào khớp».
- [x] Ca: thứ tự trong nhóm là số đếm giảm dần rồi tên tiếng Việt (mục có «Đ» và «Â» đúng chỗ).
- [x] Ca: chọn một bấm là đóng; chọn nhiều giữ mở, «Đã chọn n» và «Bỏ chọn» đúng, «Bỏ chọn» đưa về mảng rỗng.
- [x] Ca: bàn phím (ô lọc → ↓ → ↑ ↓ qua nhóm, Home, End, Enter, Space, Esc trả tiêu điểm) và gõ IME không chọn nhầm.
- [ ] Ca: vai trò ARIA đúng (listbox theo nhóm, `aria-multiselectable`, `aria-selected`); hàng cao ≥ 36 px; năm chủ đề đọc được. (Đã kiểm ARIA, chiều cao và ba chủ đề hiện có. Chờ token của `nga`, `dong_co`.)
- [ ] **Người kiểm:** chủ dự án xem catalog trên Windows (hình theo bản sao A8); phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md). (chờ người kiểm)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Gắn vào màn (A8 Gắn với, Người nói, Người nhận; A0 Wiki × Timeline › Chủ thể; A15), hàng chip nhanh «+ n khác» của A8 (thuộc phiếu màn); thay `Dropdown` hiện có; nguồn dữ liệu và đếm; đổi hợp đồng.

## Bàn giao

- Đã đọc: 12/12 mục bước + 6/6 mục phiếu + 1/1 mục TypeScript. Đọc thêm yêu cầu P-B39 (phạm vi và ca), CSS `.dd-*`/`.md-pkr` A8 và README thiết kế §15/12 (hình và phiên bản), `SO_HUU.toml`, `ui.theme` và `[tim]` (phạm vi, chủ đề, bỏ dấu), điểm nối Floating/bàn phím/catalog/token (tích hợp), `duyet-pr` §§1–7, khung Bàn giao, mẫu PR và bảng nợ hình (tự duyệt, bàn giao).
- Phiên bản canvas đã dựng theo: A8 N12, bản sao `1797323672-45cb`.
- Đã xong: `Picker` có lọc không dấu, nhóm và đếm, chọn một/nhiều, phím và ARIA. Catalog có bốn ví dụ. `Floating` định vị lại khi riêng Picker đổi chiều cao. Commit mã `e202dfb`. [Bảng khối, ảnh và ca đỏ](https://github.com/nguyenvanhoang0/Lilikan/pull/268#issuecomment-7738543009).
- Kiểm: Rust fmt/clippy/test, kiểm SQLite, hợp đồng, mọi `tools/check_*.py` và pnpm check/lint/format đạt. Playwright toàn bộ 232/232, lượt cuối Picker và lớp phủ 39/39, gồm ca ô tick bổ sung. Đo với ba chủ đề hiện có qua năm cấu hình, gồm hệ thống tối và tương phản cao.
- Còn mở: chủ dự án đối chiếu catalog trên Windows/WebView2, theo nợ hình #268. Hai chủ đề `nga`, `dong_co` chờ token.
- Tiêu hao: 1 phiên. Phiên này thiếu số đo % hạn mức 5 giờ và đỉnh ngữ cảnh.

### Chỗ lệch bản sao

Nhãn nằm trong nút theo phiếu. Lớp nổi xử lý bấm ngoài thay cho `.dd-bk`. Hàng chỉ có chấm khi được cấp token. Chữ dùng các cỡ token hiện hành và menu co theo cửa sổ. Ô hẹp cắt tên bằng dấu ba chấm như CSS bản sao.

**Câu hỏi cho chủ dự án:** Khi nào có token cho `nga` và `dong_co` để chạy nốt hai chủ đề? Nếu số đếm không mở đầu bằng một số nguyên, nơi dùng có cần cung cấp thêm trị số để xếp không? Hiện xếp theo số nguyên đầu chuỗi, giá trị thiếu tính là 0. Ca tóm tắt chọn một dùng 0–1 mục, còn 2/3/5 thuộc chọn nhiều.
