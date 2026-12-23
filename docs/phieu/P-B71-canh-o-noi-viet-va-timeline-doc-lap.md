# P-B71 · Cảnh ở nơi đang viết và Timeline độc lập

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md) (bảng Timeline); Thư viện (nhóm Timeline)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): mỗi Truyện một Timeline.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B71`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 85–121 | 85–121 | 276 |
| 3 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 122–150 | 122–150 | 178 |
| 4 | `docs/thiet-ke/van-ban/T4-Quy-tac-cot-cong-cu.md` | 3 · Timeline dạng cột | 28–34 | 160 |
| 5 | `docs/thiet-ke/van-ban/A3-Form-thiet-ke-lai.md` | dòng 266–312 | 266–312 | 300 |

## Mục tiêu

Đang đọc lại Chương 12, tác giả bôi đoạn hai, chọn «Tạo cảnh từ vùng chọn…»: tên lấy sẵn từ chữ đầu, nơi gắn điền sẵn «Chương 12, đoạn 2». Cảnh mới hiện ở cột Timeline. Ở Thư viện › Timeline, tạo Timeline độc lập «Biên niên làng Bến Gió» không thuộc Truyện nào.

## Phạm vi sửa

`app/src/lib/features/scene-forms/` (mới), `app/tests/scene-forms.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` (mục 2 và mục 3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `scene-panel` (`tool`, `order` 30); `scene-from-text` (`page`); `timelines` (`library`). Thứ tự trên ray theo bảng `order` ở [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `scene_forms.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Thanh nổi** khi bôi chữ: «Tạo cảnh từ vùng chọn…». Các lệnh khác của thanh nổi để phiếu của chúng. Hủy thì giữ vùng chọn.
- **Cột Timeline** (`tool`): cảnh của Chương đang mở theo thứ tự đoạn, ‹ › sang Chương kề, thêm cảnh dự kiến, bấm cảnh thì tô đoạn, «Bỏ tô».
- **Thư viện › Timeline:** danh sách Timeline, cột ghi tên Truyện hoặc «Độc lập». Hộp «Timeline mới» có Phạm vi Thuộc Truyện hoặc Độc lập; chọn Độc lập thì ẩn ô Truyện. **Mỗi Truyện chỉ có một Timeline** (P-M20): Truyện đã có thì dòng của nó mờ trong ô Truyện, ghi «Đã có Timeline», kèm nút «Mở Timeline».
- Màn `scene-from-text` là vùng viết mẫu ghép thanh nổi với cột. Chưa hiện «Điền giờ…» và dấu Thiếu giờ (cần Lịch, đợt 4).
- **Tình huống** (`?state=`): `first` (chưa có Chương), `loading`, `read_only`, `off`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; thời gian thế giới.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu.
- [ ] Vùng chọn qua ba đoạn: nơi gắn ghi «đoạn 2–4», tô đủ ba đoạn.
- [ ] Hộp «Timeline mới»: chọn Truyện đã có Timeline không được, nút Mở Timeline tới đúng Timeline đó; Timeline độc lập tạo được nhiều.
- [ ] Vùng chọn trống hoặc chỉ có khoảng trắng: không có thanh nổi.
- [ ] Bản thảo độc lập: cột nêu lý do chưa có Timeline, không có nút chết.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: thanh nổi không che vùng chọn; cột đứng vừa ở 240 px; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Tab Timeline, Arc ([P-B70](P-B70-tab-timeline-va-cot-arc.md)); giờ của cảnh, đổi lịch của Truyện; neo cảnh vào Doc thật. Nối lệnh thật (P-B48, dự kiến).

## Bàn giao
