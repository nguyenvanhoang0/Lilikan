# P-B84 · Bộ công cụ của Truyện

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): thêm phạm vi Mặc định cho Truyện mới, sửa ca ở Mục tiêu theo `[kit_base]`.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B84`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 9–48 | 9–48 | 322 |
| 3 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | 7 · Bảng tương tác | 370–388 | 396 |
| 4 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | Tình huống chung | 294–324 | 449 |
| 5 | `docs/thiet-ke/van-ban/A10-Bo-cong-cu.md` | dòng 10–33 | 10–33 | 203 |
| 6 | `docs/thiet-ke/van-ban/A10-Bo-cong-cu.md` | 3 · Nguyên tắc | 40–51 | 456 |

## Mục tiêu

Tác giả mở Bộ công cụ của «Mùa gió chướng», chọn cách viết Kết hợp, tắt Wiki: xem trước nêu Quan hệ tắt theo và 24 hồ sơ vẫn giữ (số hồ sơ dựng trong `sample.ts`). Bấm Hủy. Sang phạm vi Quyển 2, nâng Timeline lên Nâng cao, áp: dòng đó ghi «Khác Truyện», có nút Theo Truyện.

## Phạm vi sửa

`app/src/lib/features/toolset/` (mới), `app/tests/toolset.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A22-Cong-cu-va-Cai-dat.dc.html` (mục 1 và mục 4) và `docs/thiet-ke/bang/A10-Bo-cong-cu.dc.html` (mục 1–3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `toolset` (`story`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `toolset.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Một danh sách** mười mô-đun: biểu tượng, tên, một dòng mô tả, nút đoạn Cơ bản, Nâng cao, công tắc. Phần nền luôn bật, không hiện.
- **Mọi thay đổi qua xem trước** bốn loại dòng Bật, Tắt, Đổi, Giữ; bật thiếu mô-đun gốc thì liệt kê mô-đun bật kèm. Áp xong có Hoàn tác một lượt.
- **Phạm vi:** Truyện hoặc một Quyển; mục đổi riêng ghi «Khác Truyện».
- **Phạm vi thứ ba, Mặc định cho Truyện mới** (`?scope=new-story`): cùng danh sách, mở từ Cài đặt › Soạn thảo. Đầu trang ghi «Chỉ áp cho Truyện tạo sau này»; không có dòng Giữ dữ liệu, vì chưa có Truyện.
- **Cách viết và gói** là hai lựa chọn đầu trang; gói chỉ thêm công cụ. Mục tác giả tự chỉnh có dấu chấm, giữ nguyên khi đổi cách viết.
- Quan hệ phụ thuộc lấy từ danh mục `danh_muc_ma.toml`, chép vào `sample.ts` kèm chú thích dòng nguồn; không đặt mã mới. `?focus=<mô-đun>` mở đúng dòng.
- Cấu hình đổi khi đang xem trước: dải báo và «Tải lại», nút Áp mờ (`?case=stale`).
- **Tình huống** (`?state=`): `read_only`, `locked`, `loading`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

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

- [ ] Ca ở Mục tiêu.
- [ ] Bật Quan hệ khi Wiki tắt: xem trước có hai dòng Bật.
- [ ] Đổi cách viết: mục tự chỉnh giữ nguyên, có nút Đặt lại riêng.
- [ ] Mặc định cho Truyện mới: đổi rồi áp, các Truyện mẫu đang có không đổi.
- [ ] Hoàn tác sau khi áp ba thay đổi: cả ba trở lại.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: trang rộng tối đa 1.000 px; mười mô-đun thấy đủ ở 1440 × 900 khi tinh chỉnh thu gọn; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Bộ của tôi; mức kiểm tra; gợi ý trong lúc viết. Nối lệnh thật (phiếu nối dây, dự kiến; hoàn tác một lượt đổi mức còn chờ chốt).

## Bàn giao
