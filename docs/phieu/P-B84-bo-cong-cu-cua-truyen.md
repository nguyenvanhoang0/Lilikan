# P-B84 · Bộ công cụ của Truyện

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** màn mẫu `#/p/toolset`; trang Truyện, trang Quyển nối ở phiếu nối dây
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): thêm phạm vi Mặc định cho Truyện mới, sửa ca ở Mục tiêu theo `[kit_base]`. Sửa 23/12 (TL) theo mô phỏng [#668](https://github.com/nguyenvanhoang0/Lilikan/pull/668), chủ dự án đồng ý 19:04: mỗi thay đổi xem trước và áp riêng theo A22, trạng thái đầu của bộ mẫu, quy tắc hàng mô-đun với tính năng, số hồ sơ theo danh sách Wiki. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: mục lục thêm bảng phụ thuộc. Sửa 24/12 (TL) theo mô phỏng #758, chủ dự án đồng ý 24/12 22:13: nghĩa của «tự chỉnh» và thứ tự tính, «Cơ bản» của mô-đun chỉ có tính năng Nâng cao, xem trước khi không hàng nào đổi, Quyển đổi riêng.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #758 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 3.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B84`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 26–48 | 26–48 | 173 |
| 3 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | 7 · Bảng tương tác | 370–388 | 396 |
| 4 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | Tình huống chung | 294–324 | 449 |
| 5 | `docs/thiet-ke/van-ban/A10-Bo-cong-cu.md` | dòng 10–33 | 10–33 | 203 |
| 6 | `docs/thiet-ke/van-ban/A10-Bo-cong-cu.md` | 3 · Nguyên tắc | 40–51 | 456 |
| 7 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 79–114 | 79–114 | 592 |
| 8 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 214–240 | 214–240 | 448 |
| 9 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 389–400 | 389–400 | 229 |
| 10 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 24–30 | 24–30 | 24 |

## Mục tiêu

Tác giả mở Bộ công cụ của «Mùa gió chướng», đang ở cách viết Viết tự do, không gói, Quyển 2 theo Truyện. Chọn cách viết Kết hợp, xem trước, áp. Tắt Wiki: xem trước nêu Quan hệ tắt theo và 5 hồ sơ vẫn giữ. Bấm Hủy, công tắc Wiki vẫn bật. Sang phạm vi Quyển 2, nâng Timeline lên Nâng cao, áp: dòng đó ghi «Khác Truyện», có nút Theo Truyện.

## Phạm vi sửa

`app/src/lib/features/toolset/` (mới), `app/tests/toolset.spec.js` (mới), `docs/phat-trien/no-hinh/P-B84.md` (mới). Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A22-Cong-cu-va-Cai-dat.dc.html` (mục 1 và mục 4) và `docs/thiet-ke/bang/A10-Bo-cong-cu.dc.html` (mục 1–3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `toolset` (`story`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `toolset.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Một danh sách** mười mô-đun: biểu tượng, tên, một dòng mô tả, nút đoạn Cơ bản, Nâng cao, công tắc. Phần nền luôn bật, không hiện.
- **Hàng và tính năng:** hàng bật khi có ít nhất một tính năng của mô-đun bật; mức là Nâng cao khi có ít nhất một tính năng `adv` bật. Bật từ tắt thì bật mọi tính năng `basic`; lên Nâng cao bật mọi tính năng `adv`; về Cơ bản tắt mọi `adv`, và bật mọi `basic` nếu chưa có cái nào bật (gói Trinh thám chỉ bật `wiki.relx`, không có `wiki.rel`, nên thiếu vế này thì «Cơ bản» làm tắt Quan hệ). Mô-đun không có tính năng `adv` (Mệnh đề, Hành trình viết) thì nút Nâng cao mờ, kèm chú giải.
- **Mọi thay đổi qua xem trước**, theo A22: mỗi lần bấm công tắc, nút mức, cách viết hay gói mở **ngay** một hộp xem trước cho đúng thay đổi đó, kể cả phần kéo theo; Áp thay đổi áp riêng lượt đó, Hủy hoặc Esc không đổi gì, focus về điều khiển. Không gom nhiều lần bấm. Bốn loại dòng Bật, Tắt, Đổi, Giữ; bật thiếu mô-đun gốc thì liệt kê mô-đun bật kèm. Tính năng thêm trong hàng đang bật mà mức không đổi thì ghi dòng Đổi, nêu tên tính năng; không hàng nào đổi thì một câu «Không có công cụ nào đổi.», vẫn Áp được để ghi nhận gói. Tính năng của phần nền (`ed.multi`) bỏ qua. Áp xong có Hoàn tác trọn lượt đó.
- **Công tắc không tự đổi:** `Switch` lật `checked` ngay khi bấm. Dùng `bind:checked={() => giá trị đang áp, (v) => mở xem trước}` để Hủy thì công tắc đứng yên. `SegmentedControl` không có `disabled`: bọc `fieldset disabled`. Không sửa `ui/basic/`.
- **Số hồ sơ ở dòng Giữ** đếm từ `SAMPLE_WORKSPACE` theo đúng quy tắc của danh sách Wiki ([P-B65](P-B65-wiki-danh-sach-va-trang-ho-so.md)): hồ sơ đang dùng của Truyện và hồ sơ Dùng chung Truyện tham chiếu, bỏ hồ sơ đã gộp, nay là 5. Bản sao ghi 24, ghi Chỗ lệch.
- **Phạm vi:** Truyện hoặc một Quyển; mục đổi riêng ghi «Khác Truyện». Đổi ở Truyện giữ nguyên mục đổi riêng của Quyển; phụ thuộc kiểm trên kết quả của **từng** phạm vi, thiếu gốc thì tắt theo ở Quyển đó; xem trước ở Truyện có dòng Giữ «Quyển 2 vẫn dùng Timeline Nâng cao».
- **Phạm vi thứ ba, Mặc định cho Truyện mới** (`?scope=new-story`): cùng danh sách, mở từ Cài đặt › Soạn thảo (nút mở thuộc [P-B78](P-B78-cai-dat-soan-thao-va-mac-dinh-truyen-moi.md)). Đầu trang ghi «Chỉ áp cho Truyện tạo sau này»; không có dòng Giữ dữ liệu, vì chưa có Truyện.
- **Cách viết và gói** là hai lựa chọn đầu trang: cách viết là dropdown bốn mục của `[kit_base]`, gói là bộ chọn nhiều có ô lọc; gói chỉ thêm công cụ. Mục tác giả tự chỉnh có dấu chấm, giữ nguyên khi đổi cách viết. **Tự chỉnh** chỉ là mục tác giả bấm; mục bật hay tắt kéo theo thì không. Thứ tự tính: cách viết, rồi gói, rồi mục tự chỉnh, cuối cùng mô-đun nào thiếu gốc thì tắt; xem trước ghi «cần Wiki, bạn đã tắt». «Đặt lại» ở Wiki thì các mô-đun theo nó cũng về theo cách viết.
- Quan hệ phụ thuộc lấy từ `[mo_dun_can]` của `danh_muc_ma.toml`, chép vào `sample.ts` kèm chú thích dòng nguồn; không đặt mã mới. `?focus=<mô-đun>` mở đúng dòng.
- Cấu hình đổi khi đang xem trước: dải báo và «Tải lại», nút Áp mờ (`?case=stale`).
- **Tình huống** (`?state=`): `read_only`, `locked`, `loading`. Hai tình huống đầu dùng câu của `ViewStateNotice` (câu riêng của bản sao ghi Chỗ lệch); `loading` dùng `LoadingState` với câu chung «Đang tải…». Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề (có `sang`, P-B90); chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu.
- [x] Bật Quan hệ khi Wiki tắt: xem trước có hai dòng Bật.
- [x] Đổi cách viết: mục tự chỉnh giữ nguyên, có nút Đặt lại riêng.
- [x] Tự tắt Wiki rồi chọn Lập kế hoạch: Quan hệ, Dữ kiện theo mốc vẫn tắt, có lý do; Đặt lại Wiki thì cả ba bật.
- [x] Viết tự do, gói Trinh thám, đưa Quan hệ về Cơ bản: hàng vẫn bật, mức Cơ bản.
- [x] Thêm gói Truyện ngắn: câu «Không có công cụ nào đổi.», Áp được.
- [x] Quyển 2 bật riêng Quan hệ, tắt Wiki ở Truyện: Quan hệ ở Quyển 2 tắt theo, xem trước nêu dòng đó.
- [x] Bộ thử Node chạy mọi cách viết với không quá hai gói: không tổ hợp nào bật mô-đun mà thiếu gốc.
- [x] Mặc định cho Truyện mới: đổi rồi áp, các Truyện mẫu đang có không đổi.
- [x] Một thay đổi kéo theo ba: Quan hệ, Mệnh đề, Dữ kiện theo mốc đang bật (dựng bằng Viết tự do cộng gói Trinh thám) mà tắt Wiki thì xem trước có bốn dòng Tắt; áp rồi Hoàn tác: cả bốn trở lại.
- [x] Hủy xem trước: công tắc, nút mức và dropdown giữ giá trị đang áp.
- [x] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: trang rộng tối đa 1.000 px (màn tự đặt trần, khung của vỏ rộng hơn); mười mô-đun thấy đủ ở 1440 × 900; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex ở ô lọc của bộ chọn gói không chọn gói, không đóng.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #822, duyệt vòng 2 Đạt, CI xanh ở `7b60a9c`, gộp `c6ded9d` 25/12) (PR #822, duyệt vòng 2 Đạt, CI xanh ở `7b60a9c`, gộp `c6ded9d` 25/12)
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Tinh chỉnh từng tính năng trong một mô-đun («Tinh chỉnh…» chỉ cuộn tới danh sách); Bộ của tôi; mức kiểm tra; gợi ý trong lúc viết. Nối lệnh thật (phiếu nối dây, dự kiến; hoàn tác một lượt đổi mức còn chờ chốt).

## Bàn giao

- **Đã đọc** 10/10 và #758. Mở thêm các thành phần `ui/` đang dùng, để Hủy trả đúng giá trị và focus.
- **Đã xong:** `toolset.ts` (tính công cụ), `preview.ts` (dòng xem trước), `ToolsetPage`, `ToolRow`, `PreviewDialog` chỉ nhận props. Phiếu nối lệnh thay `ToolsetSample.svelte` và `sample.ts`.
- **Kiểm:** 17 ca Node (gồm 368 tổ hợp, và so bảng chép với `danh_muc_ma.toml`), 20 ca Playwright. Màn mới nên thay ca đỏ bằng 13 đột biến, ca tương ứng đều đỏ. Ảnh ở `app/screenshots/P-B84/`.
- **Vòng 1 (25/12):** Quyển tính từ kết quả của Truyện rồi mới xét mục đổi riêng, nên mô-đun gốc Truyện bật kéo theo vẫn còn khi Quyển tắt mục theo nó. Dòng Tắt của mô-đun chỉ bật kéo theo ghi «vì không còn công cụ nào cần». Năm chỗ lệch hình: thứ tự mô-đun, ô biểu tượng, nút về, câu ở Quyển, dải nhắc gắn cảnh đều sửa theo A22.
- **Cho phiếu nối lệnh:** đưa tên nơi đã mở vào `backTo`, và `fromScene` khi mở từ «Xem cách bật gắn cảnh…»; bản mẫu suy cả hai từ `?focus=m04_tl` và phạm vi. mục tự chỉnh giữ danh sách tính năng lúc bấm, không chỉ mức; `module_preferences` chỉ có mức, nên ghi cả `feature_overrides`.

**Đã chọn** (phiếu chưa nói)

- Bật mô-đun mà tác giả từng tắt mô-đun gốc của nó: bỏ dấu tắt đó, mô-đun gốc về theo bộ, không có thì Cơ bản.
- Ở phạm vi Quyển, cách viết và gói chỉ xem, vì Quyển chỉ giữ mục đổi riêng.
- Mục tự chỉnh thắng cả gói thêm sau.
- Mặc định cho Truyện mới bắt đầu bằng Kết hợp, theo A10.
- Truyện tắt Wiki, Quyển bật riêng Wiki: chỉ Wiki bật ở Quyển đó; Quan hệ vẫn tắt như Truyện cho tới khi Quyển bật.

**Chỗ lệch bản sao** (A22 mục 1 `1798042426-8033`, A10)

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Tên trang | «Công cụ và kiểm tra» | «Bộ công cụ» | Tên phiếu; mức kiểm tra không làm |
| Cách viết, gói | nút mở hộp, công tắc từng gói | hai ô chọn cạnh Phạm vi | Hợp đồng |
| «Tinh chỉnh…», «Xem tất cả chức năng» | có | không | Danh sách ở ngay dưới; F9 chưa có |
| Số hồ sơ Wiki | 24 | 5 | Hợp đồng, theo dữ liệu mẫu |
| Dòng Tắt, Bật | gộp một dòng | mỗi mô-đun một dòng | Nghiệm thu |
| Nâng cao của Mệnh đề, Hành trình viết | không có nút mức | nút mờ và «Chỉ có mức Cơ bản.» | Hợp đồng |
| Chữ «Bật», «Tắt» cạnh công tắc | có | không | `Switch` dùng chung |
| Hộp xem trước | 520 px, đường dẫn trên tiêu đề | 560 px, đường dẫn dưới tiêu đề | `Dialog` dùng chung |
| Kho chỉ đọc | câu riêng | câu của `ViewStateNotice` | Hợp đồng |

**Quyết định TL (chủ dự án đồng ý 25/12 08:47):** câu của người duyệt vòng 2, màn mẫu và lõi (P-C02) tính Quyển khác nhau ở hai ca. **Theo lõi**, không mở phiếu sửa lõi:

1. Truyện bật Quan hệ nên Wiki bật kéo theo; Quyển tắt Quan hệ thì Wiki ở Quyển cũng **tắt**.
2. Truyện bật Quan hệ rồi tắt Wiki; Quyển bật Wiki thì Quan hệ ở Quyển **bật**, mức Cơ bản.

Phiếu nối lệnh lấy kết quả từ lõi, bỏ phép tính trong `toolset.ts` và đổi các ca thử theo hai ca trên. Dòng «Truyện tắt Wiki, Quyển bật riêng Wiki» ở «Đã chọn» và phần tương ứng ở Vòng 1 hết hiệu lực. Màn mẫu giữ nguyên tới lúc đó.

- **Bước kế:** duyệt vòng 2; Người kiểm xem hình trên Windows.
- **Tiêu hao:** 2 phiên; không đọc được % hạn mức.
