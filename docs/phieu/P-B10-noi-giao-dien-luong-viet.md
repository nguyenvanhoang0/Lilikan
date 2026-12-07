# P-B10 · Nối giao diện luồng viết: Thư viện → viết → lưu → đóng → Viết tiếp

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B05](P-B05-dau-luong-viet.md), [P-A13](P-A13-chuong-tra-doc-id.md), [P-C09](P-C09-sinh-tham-so-ts.md) · **Mở khóa** —

## Mục tiêu

Tác giả dùng được luồng viết thật trên app: từ Thư viện tạo Truyện, Chương, gõ, tự lưu, đóng app, mở lại vào đúng chỗ. Phiếu nhận phần giao diện tách từ P-B05 ngày 07/12 ([Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 6), dùng adapter Tauri và vòng tự lưu của P-B05.

## Đọc

- P-B05 mục Bàn giao (B05-R1 đến R4) và [Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 6
- [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §4 dòng bước 4
- [05](../hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md) §2.2 dòng SD-02, §2.5 dòng HP-01; [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.5 hai dòng tương ứng
- [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) "Mở tài liệu và Viết tiếp"
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2

## Phạm vi sửa

`app/src/app/` (tuyến Studio, chọn adapter thật), `app/src/lib/features/library/`, `app/src/lib/workspace/`, `app/src/lib/bridge/`, `app/tests/`

## Hợp đồng

Dùng lệnh đã có; không thêm lệnh. Trang Thư viện gõ kiểu theo giao diện đọc hẹp ở `features/library`, không bịa trường thiếu (B05-Q6). `workspace_key` của Viết tiếp là nhãn cửa sổ, v0 là `main` (B05-Q7).

## Dữ liệu

Không ghi bảng trực tiếp; mọi ghi đi qua lệnh lõi.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; cửa sổ từ 760 px.
- Ngoài miền: như P-B05.

## Tiến độ

- [x] B05-R1: adapter Thư viện thật trong Tauri (`isTauri()`), mẫu trên trình duyệt; nút Truyện mới, Chương mới; mở Chương cũ qua `doc_id` (P-A13)
- [x] B05-R2: Studio mở Doc bằng `DocEditor`, nối `Autosave`; chốt `session_end` khi đổi đích, rời trang, `onCloseRequested`; ghi `ed_resume_set` cho Doc và Space (`{paragraph_id, offset}` UTF-16)
- [x] B05-R3: khởi động gọi `vault_open` rồi `ed_resume_get(space)`; có điểm thì vào Studio, không thì vào Thư viện
- [x] B05-R4: báo `first_window`, `library_ready`, `resume_editable` và mẫu SD-02 qua `cfg_diag_mark`
- [x] Nhịp lưu đọc từ tham số sinh (P-C09), bỏ hằng tạm
- [ ] ~~Nối bộ ghi phiên~~ → chuyển [P-B12](P-B12-noi-bo-ghi-phien-va-trang-thai-khung.md) (07/12, B10-Q1). Mô tả cũ: (nhật ký, 17 §6.6, Bàn giao P-C03): tín hiệu gõ và đổi Doc; cờ ghi là giá trị hiệu lực theo từng đích do N6 trả; vòng đời theo mở, đóng kho; ca tắt M8 vẫn ghi (chuyển từ Miền hỗ trợ P-B05, duyệt #69 vòng 1)
- [ ] ~~Lưu trạng thái khung~~ → chuyển P-B12 (07/12, B10-Q2). Mô tả cũ: `local_panes` theo Bàn giao P-A09 và quyết định A09-Q2, giữ đường dự phòng Viết tiếp (duyệt #69 vòng 1)

## Nghiệm thu

- [x] Bộ thử Playwright với adapter mẫu: tạo Truyện, Chương, gõ, chờ nhịp lưu, tải lại trang, vào đúng Doc và vị trí
- [ ] **Người kiểm:** trên Windows tạo Truyện, Chương, gõ, đóng app, mở lại vào đúng chỗ (chờ người kiểm)
- [ ] **Người kiểm:** tắt tiến trình bằng Task Manager giữa lúc gõ, mở lại chỉ mất phần chưa qua nhịp lưu (chờ người kiểm)
- [ ] SD-02, HP-01 có dòng đúng trong `diagnostics.sqlite3` sau một vòng mở, viết, đóng, mở lại
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Bất biến kết phiên (07/12, sau duyệt vòng 1 #81)

Theo 17 §5.2, khối "Bất biến kết phiên". Bảng ca bắt buộc: {đổi Chương, rời trang, đóng cửa sổ} × {lưu thành công, lỗi có thể thử, IPC chậm} × {gõ trong lúc chốt}, cùng các ca C3–C5, C7 của duyệt vòng 1.

## Không làm

Không sao lưu, tìm kiếm, màn Lịch sử phiên bản.

## Bàn giao

- Commit: `d900906` nhận phiếu; `71e6938` Thư viện đọc qua giao diện hẹp, bộ lệnh thật và mẫu, nút Truyện mới, Chương mới; `61b5f22` Studio, tự lưu, `session_end`, Viết tiếp lúc khởi động, mốc HP-01 và SD-02.
- Phiếu cần có trước: P-B05 (#69), P-A13 (#74), P-C09 (#73) đã gộp vào `main`; bảng phiếu chưa đổi `xong` vì PR #79 còn mở.
- Đã xong:
  - **B05-R1.** `bridge/commands.ts` gom 11 lệnh đã có ở adapter thành `WritingCommands`. `main.ts` chọn lõi thật khi `isTauri()`, bộ lệnh mẫu `bridge/sample-commands.ts` trên trình duyệt (dữ liệu khởi đầu từ bộ mẫu P-D01, giữ trong `sessionStorage`, gửi lại cùng `op_id` trả kết quả cũ). Thư viện gõ kiểu theo `features/library/library-adapter.ts` (B05-Q6), dựng từ cùng bộ lệnh nên thật và mẫu cùng kiểu. Nút Truyện mới (Kệ), Chương mới (trang Truyện); Chương có `doc_id` mở vào Studio. Lượt tạo lỗi giữ `op_id` để lần bấm sau gửi lại (MHT-06).
  - **B05-R2.** Tuyến `#/studio/<context_id>/<doc_id>`, `StudioPage.svelte` mở Doc bằng `ed_doc_open` (khung chính, `workspace_key = main`), dựng `DocEditor`, đặt lại con trỏ, nối `Autosave` qua `workspace/writing-session.ts`. Sau mỗi lần lưu bền và khi khép phiên, ghi `ed_resume_set` cho Doc và cho không gian với `{paragraph_id, offset}` UTF-16 (`workspace/caret.ts`). `session_end` chốt khi đổi đích (tuyến đổi), rời trang (`pagehide`) và `onCloseRequested` (Tauri chờ chốt xong rồi mới hủy cửa sổ).
  - **B05-R3.** Khởi động gọi `vault_open` (`vault_folder: null`), Hủy hộp chọn hiện màn Chưa mở kho có nút Mở kho (Hợp đồng §2), lỗi hiện `ErrorState` và giữ `op_id` khi thử lại. Rồi `ed_resume_get(space)`: có điểm thì vào Studio đúng Doc và vị trí, không thì vào Thư viện. Địa chỉ đã chỉ trang (tải lại một tuyến) giữ trang đó.
  - **B05-R4.** `workspace/diagnostics.ts` gửi `first_window` (dựng vỏ), `library_ready` (Kệ dựng xong lần đầu), `resume_editable` (Doc của lượt Viết tiếp tự động sửa được), mỗi mốc một lần mỗi tiến trình. Mẫu SD-02 ghép trong bộ nhớ, gửi một lần ở hành động có ích đầu (lần sửa đầu) hoặc khi rời Doc.
  - **Nhịp lưu.** `autosave.ts` đã đọc `PARAMS.luu` từ P-B05 vòng 3; không còn hằng tạm, phiếu này không đổi tệp đó.
  - Bộ thử: `tests/writing-flow.spec.js` (B10-1 tạo, gõ, chờ nhịp lưu, tải lại và mở lại vào đúng Doc, vị trí, kèm ba mốc HP-01 và mẫu SD-02; B10-2 rời Studio trước nhịp lưu vẫn lưu; B10-3 không có điểm thì vào Thư viện, báo `missing_context`). `src/lib/workspace/writing-session.test.js` (4 ca Node). B03-2 và B03-3 sửa theo Kệ hẹp: không còn Bản thảo độc lập, bìa ảnh, số chữ trên thẻ Kệ; số chữ kiểm ở trang Truyện.
- Chưa làm, chờ quyết định (B10-Q1, B10-Q2): nối bộ ghi phiên và lưu `local_panes`. Hai ô Tiến độ để trống.
- Nghiệm thu `diagnostics.sqlite3`: chưa kiểm được trên máy thật, vì container không chạy cửa sổ Tauri. Trên bộ lệnh mẫu, B10-1 kiểm đủ ba mốc và mẫu SD-02. Đề nghị kiểm cùng hai ca Người kiểm. Ô để trống.
- Kiểm đã chạy (cục bộ, Linux):
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: lõi 312 ca, adapter 22 ca, danh mục lỗi 1 ca (không đổi mã Rust).
  - `kiem_tra.py` đạt 1869/0, `kiem_hop_dong.py` đạt 211/0, `check_boundaries.py` đạt 158/0, `check_generated_ts.py` đạt, `test_generated_ts.py` đạt.
  - `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `pnpm run build`, `node --test` (24 ca), Playwright cả bộ 114 ca (chạy bằng Chromium cài sẵn của máy) và `git diff --check` đều đạt. Bộ B10 chạy lặp 3 lần đều xanh.
- CI đạt 5/5 trên Linux và Windows tại `580dbe9`: [run 47804643011](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47804643011).
- Ngoài phạm vi sửa: `app/src/lib/i18n/vi.json` (khóa chữ mới `library.*`, `shell.startup.*`, `studio.*`, bỏ `library.shelf.drafts*` không còn dùng; quy ước bắt chữ giao diện qua `t()`), `app/screenshots/P-B10/` (ảnh đính PR).
- Phiếu kế: [P-B11](P-B11-phuc-hoi-tao-kho.md); phiếu tách cho bộ ghi phiên và `local_panes` nếu chủ dự án đồng ý B10-Q1, B10-Q2.
- Hạn mức đã dùng: chưa có số đo.

### Câu hỏi cho chủ dự án

- **B10-Q1 · Bộ ghi phiên.** Bộ ghi ở lõi Rust; adapter chưa gọi nó và không có lệnh IPC nào nhận tín hiệu gõ, đổi Doc. Cờ ghi hiệu lực theo đích cần `cfg_scope_get`, mà adapter chưa có. Nối được thì phải sửa `src-tauri/` (gọi bộ ghi trong `ed_doc_save`, `ed_doc_open`, mở và đóng kho) hoặc thêm lệnh: một cái ngoài phạm vi, một cái phiếu cấm. Chưa làm. Đề nghị tách phiếu cho adapter, hoặc cho phép P-B10 sửa `src-tauri/`.
- **B10-Q2 · `local_panes`.** N3 chỉ đọc bảng này (Doc dự phòng của Viết tiếp, A09-Q2); chưa có ca dùng ghi, không có lệnh. Cần ca dùng N3 (làn A) cùng lệnh, hoặc cho `ed_doc_open` ở khung chính ghi kèm như `local_doc_opens`. Chưa làm.
- **B10-Q3 · Kệ hẹp.** `lib_shelf_list` chỉ trả Truyện, không có Bản thảo độc lập, ảnh bìa, số chữ. Theo B05-Q6, Kệ bỏ ba phần đó; trang Truyện dùng bìa mặc định vì chưa giải được `cover_asset_id` thành ảnh. Muốn hiện lại cần lệnh hoặc trường mới.
- **B10-Q4 · `pane_id`.** Khung chính dùng `main`, như bộ thử adapter P-B05. Tên này chưa có trong danh mục.
- **B10-Q5 · Ngôn ngữ Doc.** `EdDocOpenRes` không trả `language_tag`; Studio tạm dùng ngôn ngữ giao diện (`<html lang>`).
- **B10-Q6 · Đóng khi chưa lưu được.** Lượt `session_end` lỗi (lỗi không gửi lại được, hoặc hết `gui_lai_toi_da`) thì cửa sổ vẫn đóng và phần chưa lưu mất. Chọn cách hẹp: không giữ cửa sổ, để tác giả luôn thoát được. Có cần chặn đóng và hỏi lại không?
- **B10-Q7 · Phân loại SD-02.** Ánh xạ đang dùng: điểm có `reason` → `fallback_doc`; không có điểm → `missing_context` (mỗi lần khởi động); `ed_resume_get` hay `ed_doc_open` lỗi → `open_failed`; không có `caret` → `right_doc_no_anchor`, hoặc `right_doc_default_position` khi lõi đã dò lại; đặt đúng → `right_doc_right_position`; `offset` bị kẹp → `right_doc_wrong_position`; mất đoạn → `right_doc_default_position`. Chỉ đo lượt tự động lúc khởi động; nút Trở lại vùng viết còn tắt nên chưa có lượt `manual`.
- **B10-Q8 · Cỡ trang mặc định.** Kệ cần cỡ trang để tính số trang, nên adapter luôn gửi `limit`, mặc định 24 theo `lib.page_size` của `danh_muc_ma.toml` (hằng có chú thích dẫn nguồn). Đề nghị `tools/gen_ts.py` sinh giá trị mặc định của thiết lập.
- **B10-Q9 · Tên mới rỗng.** Lõi tạo Truyện, Chương với tên rỗng; giao diện hiện "Truyện chưa đặt tên", "Chương chưa đặt tên". Đổi tên cần `lib_story_update` và lệnh đổi tên Chương, adapter chưa có.
