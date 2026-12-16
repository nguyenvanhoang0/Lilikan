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
2. **Nút kích hoạt** mẫu «Nhãn: giá trị ▾» của `Dropdown`: chưa chọn → «Chọn <đơn vị>…» (chọn một) hoặc «Chưa chọn <đơn vị>» (chọn nhiều); một hoặc hai mục → tên nối bằng «, »; ba mục trở lên → hai tên đầu và « + n». `aria-haspopup="dialog"` (menu là `role="dialog"` chứa ô lọc và các nhóm; quyết định TL 16/12), `aria-expanded`; rộng tối đa 320 px, cắt giữa chữ dài.
3. **Menu** (rộng 340 px, cao tối đa 380 px, cuộn): ô lọc `type="search"` ở đầu, luôn hiện (không phải ngưỡng 8 như `Dropdown`), chữ gợi ý «Gõ tên để lọc», lọc không phân biệt hoa thường và dấu qua `foldVi`. Mỗi nhóm một tiêu đề «Tên · n» (n là số mục còn sau lọc), nhóm không còn mục thì ẩn. Trong nhóm xếp theo số đếm giảm dần rồi theo tên (so sánh tiếng Việt). Hàng cao tối thiểu 36 px: dấu chọn, chấm màu (nếu có), tên đậm kèm dòng phụ, số đếm bên phải. Không có mục khớp: «Không có tên nào khớp “<chữ gõ>”.».
4. **Chọn một:** dấu chọn là nút radio tự vẽ (không `input` radio gốc); bấm một hàng thì chọn và đóng. **Chọn nhiều:** dấu chọn là ô tick có ✓; bấm không đóng menu; chân menu «Đã chọn n» (hoặc «Chưa chọn») và nút «Bỏ chọn».
5. **Bàn phím và hỗ trợ đọc màn hình.** Mở thì tiêu điểm vào ô lọc; ↓ xuống hàng đầu, ↑ ↓ đi qua mọi nhóm, Home, End, Enter hoặc Space chọn, Esc đóng và trả tiêu điểm về nút mà không đổi giá trị. Menu là `role="dialog"` có tên truy cập; mỗi nhóm trong đó là `role="listbox"` có `aria-label` là tên nhóm, `aria-multiselectable` theo chế độ, hàng là `role="option"` có `aria-selected`. Đang gõ tiếng Việt có dấu (IME) thì Enter không chọn hàng.
6. **Quy tắc chọn mẫu** ở `choice.ts`: nhóm chọn một phẳng từ 4 lựa chọn vẫn dùng `Dropdown`; có nhóm thì dùng `Picker` với mọi số mục; chọn nhiều không nhóm: tới 8 mục vẫn là chip lọc có số đếm hoặc hộp kiểm theo A12 §3 F1, F2 (bộ lọc «vài nhóm», A12 ghi «Tránh khi trên 8 mục»), từ 9 mục dùng `Picker`. Thêm hàm kiểm quy tắc cạnh `usesDropdown` (nhận số mục, `multiple`, `grouped`), không đổi hai ngưỡng đã có. Quyết định TL 16/12.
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
- [ ] Ca: vai trò ARIA đúng (nút `aria-haspopup="dialog"`, menu `dialog`, listbox theo nhóm, `aria-multiselectable`, `aria-selected`); hàng cao ≥ 36 px; năm chủ đề đọc được. (Đã kiểm chiều cao và ba chủ đề. Còn đổi `aria-haspopup`, và thêm `nga`, `dong_co` vào ca năm chủ đề: token đã vào `main` ở P-B38, `f96e520`.)
- [ ] **Người kiểm:** chủ dự án xem catalog trên Windows (hình theo bản sao A8); phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md). (chờ người kiểm)
  - Chuyển sang nợ hình (quyết định 16/12 của chủ dự án, [phien-code.md](../quy-trinh/phien-code.md) §1); không chặn `xong`.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Gắn vào màn (A8 Gắn với, Người nói, Người nhận; A0 Wiki × Timeline › Chủ thể; A15), hàng chip nhanh «+ n khác» của A8 (thuộc phiếu màn); thay `Dropdown` hiện có; nguồn dữ liệu và đếm; đổi hợp đồng.

## Bàn giao

- Đã đọc: 6/6 mục bước + 6/6 mục phiếu. Đọc thêm Việc cần làm, Nghiệm thu, Bàn giao, phần xử lý tiêu điểm của Picker và các ca Playwright liên quan để tái hiện B39-1 và đối chiếu chỉ tiêu đo.
- Phiên bản canvas đã dựng theo: A8 N12, bản sao `1797323672-45cb`.
- Đã xong: `Picker` lọc, chia nhóm, chọn một/nhiều và có bốn ví dụ catalog. Menu đóng khi tiêu điểm rời cả nút mở lẫn nội dung, giữ lựa chọn và tiêu điểm đích. Đã đo đệm 6 px và khe giữa hàng 1 px. Commit `69159b1`. [Bảng khối và ảnh](https://github.com/nguyenvanhoang0/Lilikan/pull/268#issuecomment-7738543009).
- Kiểm: `pnpm exec playwright test tests/picker.spec.js --grep 'dismisses the picker when Shift|keeps focus moves|340 px menu' --reporter=line` đỏ 1, xanh 2 trước sửa. B39-1 giữ `aria-expanded=true` sau hai lần Shift+Tab và Esc. Sau sửa, B39-1 và các ca kề đều đạt. Playwright toàn bộ 237/237. Rust fmt/clippy/test, SQLite, hợp đồng, mọi `tools/check_*.py` và pnpm check/lint/format đạt.
- Còn mở: đối chiếu catalog trên Windows/WebView2 ở nợ hình #268. Token `nga`, `dong_co` đã có từ P-B38 (`f96e520`): PR kế tiếp thêm hai chủ đề này vào `appearances` ở `picker.spec.js`, cùng hai việc ở Quyết định TL.
- Tiêu hao: 2 phiên. Phiên này thiếu số đo % hạn mức 5 giờ và đỉnh ngữ cảnh.

### Chỗ lệch bản sao

Nhãn nằm trong nút theo phiếu. Lớp nổi xử lý bấm ngoài thay cho `.dd-bk`. Hàng chỉ có chấm khi được cấp token. Chữ dùng cỡ token hiện hành và menu co theo cửa sổ hẹp.

**Quyết định TL 16/12:**
- Chốt `aria-haspopup="dialog"` (nút đang ghi `listbox`). Người làm đổi dòng này và ca ARIA ở PR kế tiếp của P-B39.
- `usesPicker` nhận thêm số mục: chọn nhiều không nhóm tới 8 mục dùng chip hoặc hộp kiểm (A12 §3), có nhóm hoặc từ 9 mục dùng Picker. Sửa ca ở `picker.spec.js` và chỗ gọi ở catalog.

**Câu hỏi cho chủ dự án** (câu về `aria-haspopup` và token `nga`, `dong_co` đã trả lời ở trên): Nếu số đếm không bắt đầu bằng số nguyên, nơi dùng có cần cấp trị số riêng? Hiện lấy số nguyên đầu chuỗi để xếp, giá trị thiếu tính là 0.
