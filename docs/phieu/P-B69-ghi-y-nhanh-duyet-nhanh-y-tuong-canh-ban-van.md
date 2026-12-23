# P-B69 · Ghi ý nhanh, Duyệt nhanh và Ý tưởng cạnh bản văn

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md) (bảng Ý tưởng)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): phạm vi của lượt duyệt và lượt dở.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B69`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 82–93 | 82–93 | 58 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 157–187 | 157–187 | 171 |
| 4 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 287–287 | 287–287 | 68 |
| 5 | `docs/thiet-ke/van-ban/A3-Form-thiet-ke-lai.md` | dòng 197–220 | 197–220 | 141 |
| 6 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | 7 · Bảng tương tác | 440–455 | 293 |

## Mục tiêu

Đang viết giữa câu, tác giả nhấn Ctrl+Shift+I, gõ «Đèn tắt đúng lúc triều lên», Enter: ô đóng, con trỏ về đúng chỗ, số Ý tưởng tăng một. Tối đến mở Duyệt nhanh, đi qua 12 ý bằng G, S, →, A, lỡ tay thì Ctrl+Z.

## Phạm vi sửa

`app/src/lib/features/idea-capture/` (mới), `app/tests/idea-capture.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html` (mục 1 (Duyệt nhanh) và mục 2). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `idea-triage` (`page`); `idea-panel` (`tool`, `order` 50); `idea-quick` (`page`). Thứ tự trên ray theo bảng `order` ở [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `idea_capture.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Ghi ý nhanh:** ô một dòng neo ở con trỏ, đổi phía khi sát mép, không che dòng đang gõ. Enter lưu, Esc bỏ; ô trống thì báo «Nhập ít nhất một chữ.» tại ô. Màn `idea-quick` là vùng viết mẫu để thử ô này.
- **Duyệt nhanh:** một thẻ mỗi lần; G Giữ, S Để sau, → Bỏ qua, A Lưu trữ, Ctrl+Z hoàn tác từng bước. **Một lượt gồm một phạm vi và một vòng đời** (như lõi P-M26), dùng danh sách chốt lúc bắt đầu. Đang lọc «Tất cả» hay theo Nơi dùng thì hỏi chọn phạm vi trước khi mở. Có lượt dở thì hỏi «Tiếp tục» hoặc «Bắt đầu lại». Hoàn tác một ý đã đổi ở nơi khác thì bị từ chối: nêu lý do tại thẻ, giữ nguyên ý. «Dừng và lưu vị trí» trả về nơi mở.
- Ý ghi nhanh thuộc phạm vi Truyện đang mở; ở bản thảo độc lập thì thuộc Thư viện.
- **Bảng Ý tưởng** (`tool`): lọc «Gắn với bản thảo này» hoặc «Trong Truyện này», ghi nhanh ở đầu bảng, gắn ý vào Chương, «Mở trong Thư viện» gọi hàm truyền vào.
- Phím G, S, A, → chỉ nhận khi focus ở thẻ, không nhận khi đang gõ ở ô nào.
- **Tình huống** (`?state=`): `first`, `read_only`, `busy`, `off`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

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

- [ ] Ca ở Mục tiêu; sau khi lưu ý, gõ tiếp thì chữ vào đúng chỗ cũ.
- [ ] Ô ghi ý ở dòng cuối và ở mép phải màn hình: nằm trọn trong cửa sổ, không che dòng đang gõ.
- [ ] Đang ghép Telex «triều», Enter lần đầu chốt chữ, lần hai mới lưu.
- [ ] Duyệt 12 ý rồi Ctrl+Z ba lần: ba ý cuối về vòng đời cũ, thẻ quay lại đúng ý.
- [ ] Dừng ở ý 5, mở lại: Tiếp tục vào ý 5; Bắt đầu lại vào ý 1.
- [ ] Hoàn tác bị từ chối: câu lý do hiện, ý không đổi.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: ô ghi ý cách dòng đang gõ ít nhất 4 px; bảng đứng vừa ở cột 240 px; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Trang Ý tưởng đầy đủ ([P-B68](P-B68-trang-y-tuong.md)); đăng ký phím ở Soạn thảo thật. Nối lệnh thật (P-B46, dự kiến).

## Bàn giao
