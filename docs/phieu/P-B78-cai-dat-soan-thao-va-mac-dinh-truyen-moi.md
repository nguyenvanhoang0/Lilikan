# P-B78 · Cài đặt soạn thảo và mặc định cho Truyện mới

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Cài đặt, trang Truyện
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): khối Bộ công cụ mặc định giao P-B84.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B78`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 96–131 | 96–131 | 196 |
| 3 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 195–204 | 195–204 | 33 |
| 4 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 236–279 | 236–279 | 319 |
| 5 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | Tình huống chung | 294–324 | 449 |
| 6 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | 5 · Nguyên tắc | 325–334 | 206 |

## Mục tiêu

Trong Cài đặt › Soạn thảo, tác giả thêm thẻ «Bến sông» vào bộ của Thư viện: báo đã có, bốn lựa chọn Gộp, Đổi tên, Giữ cả hai, Hủy. Đổi tên «Nhân vật phụ» thì thấy trước hai Truyện tham chiếu bị ảnh hưởng. Ở Cài đặt của Truyện, áp bộ của Thư viện bằng Tham chiếu rồi chuyển thành bản riêng để sửa.

## Phạm vi sửa

`app/src/lib/features/settings-writing/` (mới), `app/tests/settings-writing.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A22-Cong-cu-va-Cai-dat.dc.html` (mục 2, nhóm Soạn thảo, và mục 3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `settings-writing` (`settings`); `story-settings` (`story`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `settings_writing.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Nhóm Soạn thảo** ba khối: Quy ước biên tập (công tắc Tô vai trò, nút mở bộ định dạng gọi hàm truyền vào), Chữ (phông, cỡ), Mặc định cho Truyện mới.
- Phông, cỡ và Tô vai trò **chưa có khóa thiết lập** trong `danh_muc_ma.toml`: chỉ giữ trong bộ nhớ, không tự đặt khóa.
- Trong khối Mặc định cho Truyện mới, phần Bộ công cụ chỉ là nút «Mở danh sách công cụ…» gọi hàm truyền vào; màn ở [P-B84](P-B84-bo-cong-cu-cua-truyen.md).
- **Bộ danh sách của Thư viện:** Thẻ Wiki, Nhãn loại, Loại cảnh; tìm, thêm, «Đổi tên hoặc màu…». Đổi mục đang dùng thì qua bước xem trước rồi «Áp thay đổi», có Hoàn tác.
- **Trùng tên** (A1.2 #103): so sau khi bỏ dấu và chữ thường, không tự gộp. Gộp giữ mục cũ; Giữ cả hai thêm «(2)»; Hủy bỏ mục mới.
- **Cài đặt của Truyện:** mỗi bộ ghi «Bản riêng» hoặc «Tham chiếu Thư viện». Tham chiếu chỉ đọc, có «Chuyển thành bản riêng…»; Chép thì sửa tại Truyện.
- Mặc định chỉ áp cho Truyện tạo sau này, câu này hiện ngay ở đầu khối.
- **Tình huống** (`?state=`): `first` (danh sách trống), `read_only`, `locked`, `many` (200 thẻ), `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu, đủ bốn lựa chọn khi trùng tên.
- [ ] «ben song» trùng với «Bến sông»; «Bến sông 2» không trùng.
- [ ] Sửa bộ ở Thư viện: Truyện Tham chiếu đổi theo, Truyện Bản riêng giữ nguyên.
- [ ] Áp bộ rồi Hoàn tác: nhãn nguồn và danh sách về như cũ.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: 200 thẻ cuộn trong khối, đầu khối và ô tìm đứng yên; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Bộ định dạng vai trò (A14, còn chờ chốt mô hình); màn Bộ công cụ mặc định (P-B84); nhãn Chương. Nối lệnh thật (phiếu nối dây, dự kiến; lệnh mặc định phạm vi Thư viện còn chờ chốt).

## Bàn giao
