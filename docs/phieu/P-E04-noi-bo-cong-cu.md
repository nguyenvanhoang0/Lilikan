# P-E04 · Bộ công cụ chạy thật: bật tắt Wiki, Timeline và các mô-đun khác

- **Tạo lúc** 2026-12-25 10:39 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện; mọi màn có mô-đun bật tắt được.
- **Bản sửa của** Không có. Phiếu nối của [P-B84](P-B84-bo-cong-cu-cua-truyen.md). Mô phỏng #830 thấy app không có chỗ nào bật mô-đun. Chủ dự án đồng ý 25/12 10:18.

- **Làn** B · **Bước** Đợt 3 (bước 4) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C25](P-C25-doi-cong-cu-xem-truoc-hoan-tac.md) ([P-B84](P-B84-bo-cong-cu-cua-truyen.md) đã gộp #822); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E04`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/toolset/ToolsetPage.svelte` | dòng 38–190 | 38–190 | 621 |
| 2 | `app/src/lib/features/toolset/ToolsetSample.svelte` | dòng 1–89 | 1–89 | 309 |
| 3 | `app/src/lib/features/toolset/toolset.ts` | dòng 1–85 | 1–85 | 388 |
| 4 | `app/src/lib/features/toolset/preview.ts` | dòng 1–110 | 1–110 | 441 |
| 5 | `app/src/lib/features/toolset/labels.ts` | dòng 1–156 | 1–156 | 530 |
| 6 | `app/src/lib/features/toolset/sample.ts` | dòng 1–85 | 1–85 | 399 |
| 7 | `app/src/lib/shell/registry.ts` | dòng 1–50 | 1–50 | 236 |
| 8 | `src-tauri/src/configuration.rs` | dòng 20–75 | 20–75 | 148 |
| 9 | `docs/phieu/P-B84-bo-cong-cu-cua-truyen.md` | dòng 94–133 | 94–133 | 658 |


TL tính lại Mục lục khi P-C25 gộp.

## Mục tiêu

Trong app thật, ở trang «Mùa gió chướng», tác giả bấm «Bộ công cụ»: thấy cách viết Kết hợp và bốn công cụ đang bật. Bấm bật Mệnh đề, xem trước, Áp: công cụ bật, thông báo có Hoàn tác. Đổi sang Lập kế hoạch thì Lịch hư cấu bật thêm. Mở lại app mọi thứ còn nguyên.

## Phạm vi sửa

`app/src/lib/features/toolset/` (`register.ts` mới, thành phần nối, `ToolsetPage.svelte`, `toolset.ts`, `preview.ts`, bộ thử Node), `app/src/lib/features/library/StoryPage.svelte` (một nút, địa chỉ qua prop), `app/src/app/App.svelte`, `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `src-tauri/src/configuration.rs`, `main.rs` và bộ thử adapter; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: **chỉ** thêm dòng `cfg_tools_change` (phiếu cho phép).

[P-E02](P-E02-tao-quyen-va-doi-chuong-that.md) cũng sửa `StoryPage.svelte`, `App.svelte`; PR gộp sau lấy `main`.

## Hợp đồng

- **Hai lệnh:** `cfg_scope_get` (đã có trong danh mục, chưa đăng ký) và `cfg_tools_change` (mới, loại `mutation`, bước 2, mô tả «Xem trước, áp hoặc hoàn tác một thay đổi công cụ ở Truyện, Quyển hay mặc định cho Truyện mới (dùng: E04, TL 25/12)») gọi `change_tools`. Đích mặc định cho Truyện mới gửi không kèm ID.
- **Mọi kết quả lấy từ lõi.** Bỏ phép tính trạng thái ở `toolset.ts`; `preview.ts` chỉ dựng dòng chữ từ `before`, `after`, `volumes`. Hai ca Quyển ở quyết định TL của P-B84 theo lõi, đổi ca thử tương ứng.
- **Mở màn:** nút «Bộ công cụ» ở đầu trang Truyện, mở `#/p/toolset?story=<ID>`. Phạm vi là Truyện này, từng Quyển, và «Mặc định cho Truyện mới» (chưa có nhóm Soạn thảo trong Cài đặt thật nên đặt tạm ở đây, ghi Chỗ lệch).
- **Danh mục mô-đun, cách viết, gói** lấy từ bản sinh tự `danh_muc_ma.toml`: `tools/gen_ts.py` thêm phần đó vào `codes.ts` (phiếu cho phép), thay bảng chép tay ở `sample.ts`. Tên cho tác giả qua `t()`.
- **Truyện chưa áp bộ nào:** ô cách viết ghi «Theo mặc định lúc tạo Truyện»; chọn một cách viết thì áp từ đó.
- **Dòng «Giữ»:** khi tắt Wiki, không nêu số hồ sơ, chỉ nói dữ liệu được giữ; không gọi thêm lệnh để đếm.
- **Áp** gửi `stamp` của bản xem trước; `conflict.stale` thì hiện dải «Tải lại» như `?case=stale`. Hết hạn chờ thì gửi lại cùng `op_id`. **Hoàn tác** gọi lõi; `conflict.state` thì báo «Công cụ đã đổi tiếp, không hoàn tác được».
- **Sau khi áp,** màn đang mở và các màn khác đọc lại khi được mở; không cần tải lại app.
- **Kho chỉ đọc:** xem được, mọi nút ghi mờ.
- **Bản mẫu** còn xem được ở `#/p/toolset-sample` với các tình huống của P-B84; ca của P-B84 đổi đường dẫn.

## Miền hỗ trợ

- Trong miền: Truyện 100 Quyển; cửa sổ từ 840 px; Telex, VNI; MHT-05, MHT-06.
- Ngoài miền: bật từng tính năng lẻ; mức kiểm tra; Bộ của tôi; lời nhắc ở các màn khi mô-đun đang tắt.

## Tiến độ

- [ ] Hai lệnh và bộ thử adapter
- [ ] Ca đỏ của giao diện trên cầu mẫu
- [ ] Nối màn, nút ở trang Truyện
- [ ] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu, kiểm thân yêu cầu gửi đi; tải lại trang giữa các bước.
- [ ] Tắt Wiki: xem trước nêu Quan hệ tắt theo; Hủy thì công tắc đứng yên, không có lượt ghi.
- [ ] Đổi ở Quyển, «Theo Truyện»; đổi mặc định cho Truyện mới rồi tạo Truyện: Truyện mới theo, Truyện cũ không.
- [ ] Cấu hình đổi ở nơi khác khi hộp đang mở; hết hạn chờ rồi gửi lại; hoàn tác khi đã đổi tiếp.
- [ ] Bản sinh của danh mục khớp `danh_muc_ma.toml` (cổng sinh mã của CI).
- [ ] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** bật, tắt và hoàn tác Timeline trên Windows.

## Không làm

Nhóm Soạn thảo ở Cài đặt; danh mục đủ chức năng (F9).

## Bàn giao
