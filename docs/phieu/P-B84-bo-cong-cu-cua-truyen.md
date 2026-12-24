# P-B84 · Bộ công cụ của Truyện

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** màn mẫu `#/p/toolset`; trang Truyện, trang Quyển nối ở phiếu nối dây
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): thêm phạm vi Mặc định cho Truyện mới, sửa ca ở Mục tiêu theo `[kit_base]`. Sửa 23/12 (TL) theo mô phỏng [#668](https://github.com/nguyenvanhoang0/Lilikan/pull/668), chủ dự án đồng ý 19:04: mỗi thay đổi xem trước và áp riêng theo A22, trạng thái đầu của bộ mẫu, quy tắc hàng mô-đun với tính năng, số hồ sơ theo danh sách Wiki. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: mục lục thêm bảng phụ thuộc.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #668 đã duyệt 23/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B84`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 9–48 | 9–48 | 322 |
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

`app/src/lib/features/toolset/` (mới), `app/tests/toolset.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A22-Cong-cu-va-Cai-dat.dc.html` (mục 1 và mục 4) và `docs/thiet-ke/bang/A10-Bo-cong-cu.dc.html` (mục 1–3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `toolset` (`story`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `toolset.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Một danh sách** mười mô-đun: biểu tượng, tên, một dòng mô tả, nút đoạn Cơ bản, Nâng cao, công tắc. Phần nền luôn bật, không hiện.
- **Hàng và tính năng:** hàng bật khi có ít nhất một tính năng của mô-đun bật; mức là Nâng cao khi có ít nhất một tính năng `adv` bật. Bật từ tắt thì bật mọi tính năng `basic`; lên Nâng cao bật mọi tính năng `adv`, về Cơ bản tắt chúng. Mô-đun không có tính năng `adv` (Mệnh đề, Hành trình viết) thì nút Nâng cao mờ, kèm chú giải.
- **Mọi thay đổi qua xem trước**, theo A22: mỗi lần bấm công tắc, nút mức, cách viết hay gói mở **ngay** một hộp xem trước cho đúng thay đổi đó, kể cả phần kéo theo; Áp thay đổi áp riêng lượt đó, Hủy hoặc Esc không đổi gì, focus về điều khiển. Không gom nhiều lần bấm. Bốn loại dòng Bật, Tắt, Đổi, Giữ; bật thiếu mô-đun gốc thì liệt kê mô-đun bật kèm. Áp xong có Hoàn tác trọn lượt đó.
- **Công tắc không tự đổi:** `Switch` lật `checked` ngay khi bấm. Dùng `bind:checked={() => giá trị đang áp, (v) => mở xem trước}` để Hủy thì công tắc đứng yên. `SegmentedControl` không có `disabled`: bọc `fieldset disabled`. Không sửa `ui/basic/`.
- **Số hồ sơ ở dòng Giữ** đếm từ `SAMPLE_WORKSPACE` theo đúng quy tắc của danh sách Wiki ([P-B65](P-B65-wiki-danh-sach-va-trang-ho-so.md)): hồ sơ đang dùng của Truyện và hồ sơ Dùng chung Truyện tham chiếu, bỏ hồ sơ đã gộp, nay là 5. Bản sao ghi 24, ghi Chỗ lệch.
- **Phạm vi:** Truyện hoặc một Quyển; mục đổi riêng ghi «Khác Truyện».
- **Phạm vi thứ ba, Mặc định cho Truyện mới** (`?scope=new-story`): cùng danh sách, mở từ Cài đặt › Soạn thảo (nút mở thuộc [P-B78](P-B78-cai-dat-soan-thao-va-mac-dinh-truyen-moi.md)). Đầu trang ghi «Chỉ áp cho Truyện tạo sau này»; không có dòng Giữ dữ liệu, vì chưa có Truyện.
- **Cách viết và gói** là hai lựa chọn đầu trang: cách viết là dropdown bốn mục của `[kit_base]`, gói là bộ chọn nhiều có ô lọc; gói chỉ thêm công cụ. Mục tác giả tự chỉnh có dấu chấm, giữ nguyên khi đổi cách viết.
- Quan hệ phụ thuộc lấy từ `[mo_dun_can]` của `danh_muc_ma.toml`, chép vào `sample.ts` kèm chú thích dòng nguồn; không đặt mã mới. `?focus=<mô-đun>` mở đúng dòng.
- Cấu hình đổi khi đang xem trước: dải báo và «Tải lại», nút Áp mờ (`?case=stale`).
- **Tình huống** (`?state=`): `read_only`, `locked`, `loading`. Hai tình huống đầu dùng câu của `ViewStateNotice` (câu riêng của bản sao ghi Chỗ lệch); `loading` dùng `LoadingState` với câu chung «Đang tải…». Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề (có `sang`, P-B90); chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu.
- [ ] Bật Quan hệ khi Wiki tắt: xem trước có hai dòng Bật.
- [ ] Đổi cách viết: mục tự chỉnh giữ nguyên, có nút Đặt lại riêng.
- [ ] Mặc định cho Truyện mới: đổi rồi áp, các Truyện mẫu đang có không đổi.
- [ ] Một thay đổi kéo theo ba: Quan hệ, Mệnh đề, Dữ kiện theo mốc đang bật mà tắt Wiki thì xem trước có bốn dòng Tắt; áp rồi Hoàn tác: cả bốn trở lại.
- [ ] Hủy xem trước: công tắc, nút mức và dropdown giữ giá trị đang áp.
- [ ] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: trang rộng tối đa 1.000 px (màn tự đặt trần, khung của vỏ rộng hơn); mười mô-đun thấy đủ ở 1440 × 900; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex ở ô lọc của bộ chọn gói không chọn gói, không đóng.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Tinh chỉnh từng tính năng trong một mô-đun («Tinh chỉnh…» chỉ cuộn tới danh sách); Bộ của tôi; mức kiểm tra; gợi ý trong lúc viết. Nối lệnh thật (phiếu nối dây, dự kiến; hoàn tác một lượt đổi mức còn chờ chốt).

## Bàn giao
