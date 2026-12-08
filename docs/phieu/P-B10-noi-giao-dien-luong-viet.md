# P-B10 · Nối giao diện luồng viết: Thư viện → viết → lưu → đóng → Viết tiếp

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** xong · **Nhận** claude (nguyenvanhoang0)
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
- [x] **Người kiểm:** trên Windows tạo Truyện, Chương, gõ, đóng app, mở lại vào đúng chỗ (đạt 08/12)
- [x] **Người kiểm:** tắt tiến trình bằng Task Manager giữa lúc gõ, mở lại chỉ mất phần chưa qua nhịp lưu (đạt 08/12)
- [x] SD-02, HP-01 có dòng đúng trong `diagnostics.sqlite3` sau một vòng mở, viết, đóng, mở lại (đạt 08/12)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Bất biến kết phiên (07/12, sau duyệt vòng 1 #81)

Theo 17 §5.2, khối "Bất biến kết phiên". Bảng ca bắt buộc: {đổi Chương, rời trang, đóng cửa sổ} × {lưu thành công, lỗi có thể thử, IPC chậm} × {gõ trong lúc chốt}, cùng các ca C3–C5, C7 của duyệt vòng 1.

## Không làm

Không sao lưu, tìm kiếm, màn Lịch sử phiên bản.

## Bàn giao

- Commit: `d900906` nhận phiếu; `71e6938` Thư viện đọc qua giao diện hẹp, bộ lệnh thật và mẫu, nút Truyện mới, Chương mới; `61b5f22` Studio, tự lưu, `session_end`, Viết tiếp lúc khởi động, mốc HP-01 và SD-02 (các mã này là mã trước khi rebase lên `main` sau #82). Sửa sau duyệt vòng 1: cổng kết phiên (`903937a` trước rebase vòng 2, nay `8b5b1b5`). Sửa sau duyệt vòng 2: `44ecb97` (nay `57b5ddf`). Sửa sau duyệt vòng 3: `658b173`. Xem các mục "Sửa sau duyệt".
- Phiếu cần có trước: P-B05 (#69), P-A13 (#74), P-C09 (#73) đã gộp vào `main`; bảng phiếu chưa đổi `xong` vì PR #79 còn mở.
- Đã xong:
  - **B05-R1.** `bridge/commands.ts` gom 11 lệnh đã có ở adapter thành `WritingCommands`. `main.ts` chọn lõi thật khi `isTauri()`, bộ lệnh mẫu `bridge/sample-commands.ts` trên trình duyệt (dữ liệu khởi đầu từ bộ mẫu P-D01, giữ trong `sessionStorage`, gửi lại cùng `op_id` trả kết quả cũ). Thư viện gõ kiểu theo `features/library/library-adapter.ts` (B05-Q6), dựng từ cùng bộ lệnh nên thật và mẫu cùng kiểu. Nút Truyện mới (Kệ), Chương mới (trang Truyện); Chương có `doc_id` mở vào Studio. Lượt tạo lỗi giữ `op_id` để lần bấm sau gửi lại (MHT-06).
  - **B05-R2.** Tuyến `#/studio/<context_id>/<doc_id>`, `StudioPage.svelte` mở Doc bằng `ed_doc_open` (khung chính, `workspace_key = main`), dựng `DocEditor`, đặt lại con trỏ, nối `Autosave` qua `workspace/writing-session.ts`. Điểm Viết tiếp `{paragraph_id, offset}` UTF-16 (`workspace/caret.ts`) ghi theo bất biến kết phiên (mục dưới). Đổi Chương, rời Studio và `onCloseRequested` đi qua một cổng kết phiên; tải lại trang (`pagehide`) không chờ được nên chỉ gửi lượt chốt.
  - **B05-R3.** Khởi động gọi `vault_open` (`vault_folder: null`), Hủy hộp chọn hiện màn Chưa mở kho có nút Mở kho (Hợp đồng §2), lỗi hiện `ErrorState` và giữ `op_id` khi thử lại. Rồi `ed_resume_get(space)`: có điểm thì vào Studio đúng Doc và vị trí; đọc được mà `point = null` thì vào Thư viện; đọc lỗi (mọi mã) thì hiện lỗi kèm nút Đọc lại. Địa chỉ đã chỉ trang (tải lại một tuyến) giữ trang đó.
  - **B05-R4.** `workspace/diagnostics.ts` gửi `first_window` (dựng vỏ), `library_ready` (Kệ dựng xong lần đầu), `resume_editable` (Doc của lượt Viết tiếp tự động sửa được), mỗi mốc một lần mỗi tiến trình. Mẫu SD-02 ghép trong bộ nhớ, gửi một lần ở hành động có ích đầu (lần sửa đầu), khi rời Doc, hoặc trên đường đóng cửa sổ trước khi hủy cửa sổ (`first_useful_ms = null`).
  - **Nhịp lưu.** `autosave.ts` đã đọc `PARAMS.luu` từ P-B05 vòng 3; không còn hằng tạm, phiếu này không đổi tệp đó.
  - Bộ thử: `tests/writing-flow.spec.js` (B10-1 tạo, gõ, chờ nhịp lưu, tải lại và mở lại vào đúng Doc, vị trí, kèm ba mốc HP-01 và mẫu SD-02; B10-2 rời Studio trước nhịp lưu vẫn lưu; B10-3 không có điểm thì vào Thư viện, báo `missing_context`). `src/lib/workspace/writing-session.test.js` (ca Node). Ca của bất biến kết phiên: mục dưới. B03-2 và B03-3 sửa theo Kệ hẹp: không còn Bản thảo độc lập, bìa ảnh, số chữ trên thẻ Kệ; số chữ kiểm ở trang Truyện.
- Chuyển sang [P-B12](P-B12-noi-bo-ghi-phien-va-trang-thai-khung.md) (quyết định 07/12, B10-Q1, B10-Q2): nối bộ ghi phiên và lưu `local_panes`. Giới hạn còn lại ở P-B10: cờ dự phòng của SD-02 vẫn là `reason !== null`, nên Doc lấy từ khung chính (lõi trả `reason: null`) chưa được tính là `fallback_doc`.
- Nghiệm thu `diagnostics.sqlite3` (gồm ca C7: đóng ngay sau Viết tiếp): chưa kiểm được dòng trong tệp qua luồng giao diện, vì container không chạy cửa sổ Tauri. Đường đóng có ca Node (mẫu SD-02 gửi xong với `first_useful_ms = null` trước khi cho hủy cửa sổ); trên bộ lệnh mẫu, B10-1 kiểm đủ ba mốc và mẫu SD-02. Đề nghị kiểm cùng hai ca Người kiểm. Ô để trống.
- Kiểm đã chạy (cục bộ, Linux):
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: lõi 312 ca, adapter 26 ca, danh mục lỗi 1 ca (không đổi mã Rust).
  - `kiem_tra.py` đạt 1869/0, `kiem_hop_dong.py` đạt 211/0, `check_boundaries.py` đạt 158/0, `check_generated_ts.py` đạt, `test_generated_ts.py` đạt.
  - `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `pnpm run build`, `node --test` (37 ca), Playwright cả bộ 121 ca (chạy bằng Chromium cài sẵn của máy) và `git diff --check` đều đạt (vòng 4, sau rebase lên `main` có #84).
- CI vòng 1 đạt 5/5 tại `580dbe9` (mã trước rebase): [run 47804643011](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47804643011). CI vòng 2 đạt 5/5 trên Linux và Windows tại `397780f` (mã trước rebase): [run 47815065335](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47815065335). CI vòng 3 đạt 5/5 trên Linux và Windows tại `0e07ae5`: [run 47824021051](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47824021051). CI vòng 4 đạt 5/5 trên Linux và Windows tại `12b0f02`: [run 47832545790](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47832545790).
- Ngoài phạm vi sửa: `app/src/lib/i18n/vi.json` (khóa chữ mới `library.*`, `shell.startup.*`, `studio.*` gồm `studio.close.*` của hộp xác nhận đóng, bỏ `library.shelf.drafts*` không còn dùng; quy ước bắt chữ giao diện qua `t()`), `app/screenshots/P-B10/` (ảnh đính PR; vòng 2 bỏ ảnh trùng `viet-tiep-khi-mo-lai.png`, đổi tên sang tiếng Anh theo quy-ước §1).
- Phiếu kế: [P-B11](P-B11-phuc-hoi-tao-kho.md), [P-B12](P-B12-noi-bo-ghi-phien-va-trang-thai-khung.md).
- Hạn mức đã dùng: chưa có số đo.

### Sửa sau duyệt vòng 1 (07/12)

Theo quyết định của chủ dự án trên PR #81 và 17 §5.2 "Bất biến kết phiên" (#82). Rebase lên `main` có #82; xung đột ở Tiến độ giữ câu chữ của `main`.

- **Bất biến** (mỗi bất biến có bộ thử riêng; `workspace/writing-session.ts`):
  1. Một cổng kết phiên cho đổi Chương, rời Studio và đóng cửa sổ: khóa vùng viết, lấy vị trí, chốt `session_end` và chờ; chỉ khi thành công App mới đổi tuyến (Doc mới mới mở) hoặc cửa sổ mới bị hủy (C2, C8).
  2. Lưu lỗi, kể cả `retry = true`: hủy việc rời Doc (App trả lại địa chỉ cũ), mở lại vùng viết, giữ chữ, hiện lỗi theo `loi.toml`. Đóng cửa sổ bị hủy vì lưu lỗi thì lần đóng kế, nếu phần đang sửa vẫn chưa lưu được, hiện hộp xác nhận (Dialog P-B07) "Tiếp tục viết" / "Đóng và bỏ phần chưa lưu" (C1).
  3. Vị trí của điểm lấy cùng lúc với bản nội dung của từng yêu cầu lưu (lượt gửi lại giữ vị trí của lượt đầu), không lấy lúc lưu xong (C4).
  4. Điểm cấp Doc ghi khi kết phiên; điểm cấp không gian chỉ khi phiên có ít nhất một lần lưu bền. Sau mỗi lần tự lưu bền vẫn ghi cả hai, để tiến trình bị ngắt giữa phiên vẫn còn điểm đúng (C3).
  5. Lượt ghi điểm chưa có kết quả (quá hạn `cho_ket_qua_toi_da`, lỗi IPC, lỗi có thể thử) gửi lại cùng `op_id`, tối đa `gui_lai_toi_da`; hết lượt hoặc lỗi khác thì bỏ, không chặn đóng. Đóng cửa sổ chốt mẫu SD-02 đang chờ trước khi hủy cửa sổ. Khởi động đọc điểm lỗi thì hiện lỗi kèm Thử lại; chỉ `point = null` mới về Thư viện (C5, C7).
- **Bảng ca.** Ba đường cùng đi qua `WritingSession.end()`; đổi Chương và rời Studio là cùng một đường đổi tuyến của App.

  | Ca | Bộ thử |
  | --- | --- |
  | Lưu thành công, khóa trước khi gửi, không mở lại | Node "end locks the editor…"; B10-1, B10-2 |
  | IPC chậm + gõ trong lúc chốt (đổi Chương, rời Studio) | B10-4; Node "end waits for a slow save…" |
  | Lỗi có thể thử (rời Studio) | B10-5; Node "a retryable save error cancels the end…" |
  | Đóng cửa sổ: lỗi có thể thử, lần đóng kế hỏi bỏ | Node "closing after a failed save…" |
  | Đóng cửa sổ: thành công, IPC chậm, gõ trong lúc chốt | cùng cổng `end()` với các ca trên; `requestWindowClose` chỉ thêm bước SD-02 |
  | C3 | B10-6; Node "a session without a durable edit…" |
  | C4 | B10-7; Node "the resume caret is the one taken…" |
  | C5 (ghi, đọc) | B10-9, B10-8; Node "a retryable resume write…", "a failed startup read…" |
  | C7 | Node "closing sends the pending SD-02 sample…"; dòng trong `diagnostics.sqlite3`: chưa kiểm được (xem trên) |

- **Đỏ trước khi sửa** (mã `f8f6145` cùng bộ thử mới): `npx playwright test tests/writing-flow.spec.js` → 6 hỏng (B10-4 vẫn sang Thư viện khi lưu chưa xong; B10-5 không hiện lỗi; B10-6 mở B; B10-7 `paragraph_id` không có trong revision; B10-8 không hiện lỗi; B10-9 `op_id` khác), 3 đạt. `node --test src/lib/workspace/writing-session.test.js` → 9 hỏng, 2 đạt. Sau khi sửa: 9/9 và 11/11.
- **Bộ thử Playwright với lỗi và IPC chậm.** `bridge/sample-commands.ts` có móc chỉ chạy ở dev (`globalThis.lilikanSample`): giữ một lệnh cho tới khi bộ thử thả, hoặc trả lỗi `loi.toml` trước khi lệnh chạy, và ghi thứ tự lệnh. Bản phát hành không có nhánh này. Bộ lệnh mẫu không mô phỏng quyền sửa nên ca `conflict.edit_rights` của C2 chỉ được chứng minh qua thứ tự: `ed_doc_open(B)` chỉ được gọi sau khi lượt lưu A có kết quả.
- **C6 không sửa:** theo MHT-06 đã làm rõ ở #82 (chỉ gửi lại `op_id` trong cùng một lần chạy ứng dụng), là ngoài miền.
- **Chính sách điểm khi lỗi:** như bất biến 5. `scroll_ratio` luôn `null`: P-B10 chỉ khôi phục neo con trỏ UTF-16, chưa khôi phục vị trí cuộn.
- **Nên sửa** của vòng 1 để cho phiếu dọn TL theo quyết định của chủ dự án, trừ ảnh trùng và tên ảnh đã sửa ở vòng này.

### Sửa sau duyệt vòng 2 (07/12)

Rebase lên `main` có #79, #80 và #83; xung đột chỉ ở dòng trạng thái phiếu, giữ câu chữ của `main` và áp lại trạng thái của P-B10. Căn cứ là 17 §5.2 sau #83 (bất biến 5 làm rõ, thêm bất biến 6) và MHT-06 sau #83.

- **Bất biến thêm và làm rõ**, mỗi bất biến có bộ thử riêng:
  - 6a. Điểm chỉ ghi từ kết quả thành công mà `Autosave` đã chấp nhận (`onSaved` nay báo kèm yêu cầu), với neo chụp lúc gửi lần đầu của yêu cầu đó. Phản hồi trùng cùng `op_id` về muộn không ghi gì (R2-01). Ca Node "a late duplicate success…".
  - 6b. Điểm cấp không gian chỉ ghi khi revision thật sự đổi; lưu trả lại `expected_rev` không phải lần sửa bền (R2-02). Ca Node "a save that keeps the revision…".
  - 5a. Mẫu SD-02 đã gửi mà chưa có phản hồi vẫn tính là đang chờ; đường đóng chờ phản hồi đó. Các yêu cầu đóng chồng nhau nhận cùng một Promise (R2-03). Ca Node "closing waits for an SD-02 sample already sent…".
  - 5b. Khởi động đọc điểm lỗi với mọi mã, kể cả `internal.bug` có `retry = false`, hiện lỗi kèm nút Đọc lại. Đọc lại không dùng cờ `retry` vì đọc không phải mutation (R2-04). Playwright B10-8 dùng lỗi `internal.bug`.
- **Đỏ trước khi sửa** (`43229c8`, cùng bộ thử mới):
  - `node --test src/lib/workspace/writing-session.test.js` cho 3 ca hỏng:
    - R2-01: có thêm điểm `(rA, 3)` sau `(rB, 6)`.
    - R2-02: có thêm `point:space`.
    - R2-03: hai yêu cầu đóng nhận hai Promise khác nhau.
  - `npx playwright test tests/writing-flow.spec.js -g B10-8` hỏng vì không có nút Đọc lại.
  - Sau khi sửa: Node 35/35, Playwright 120/120.
- **R2-05 không sửa:** ngoài miền theo MHT-06 sửa ở #83. Chỉ gửi lại trong vòng đời của trang giao diện; tải lại WebView là ngoài miền.
- **Nên sửa, đường sự kiện đóng:** thêm ca Node qua bridge Tauri mô phỏng (`__TAURI_INTERNALS__`), dùng `onWindowCloseRequested(requestWindowClose)` thật. Ca kiểm:
  - Lưu lỗi: không có `plugin:window|destroy`, vùng viết mở lại.
  - Lần đóng kế: hỏi xác nhận, không lưu lại.
  - IPC chậm: vùng viết khóa, `destroy` chỉ sau khi lượt chốt có kết quả.

  Ca này xanh ngay trên mã vòng 2, vì đây là phủ thêm ca chứ không phải lỗi. Dòng SQLite trên máy thật vẫn chờ kiểm như đã ghi.

### Sửa sau duyệt vòng 3 (07/12)

Rebase lên `main` có #84 (không xung đột). Căn cứ: 17 §5.2 bất biến 7 do chủ dự án thêm ở #84 sau mục "Dừng vá" của vòng 3. Theo hướng đó, tôi viết lại phần điều phối theo trạng thái cấp cửa sổ, không vá riêng R3-01.

- **Bất biến 7, trạng thái đang đóng ở cấp cửa sổ** (`workspace/writing-session.ts`: `isWindowClosing`, `cancelWindowClose`):
  - Từ yêu cầu đóng tới khi cửa sổ bị hủy hoặc thao tác đóng bị hủy:
    - Cổng đổi tuyến từ chối, và App trả lại địa chỉ cũ cho mọi tuyến.
    - Studio không mở phiên viết mới.
    - Vùng viết khóa, kể cả lúc chờ mẫu SD-02 và lúc hiện hộp xác nhận bỏ phần chưa lưu.
  - Chỉ mở lại khi thao tác đóng bị hủy:
    - lưu lỗi (bất biến 2), hoặc
    - tác giả chọn Tiếp tục viết, hay Esc ở hộp xác nhận.
  - Đổi tuyến và đóng cửa sổ dùng chung bộ điều phối. Một cổng đổi tuyến đã bắt đầu trước yêu cầu đóng cũng không đổi tuyến khi cửa sổ đang đóng.
- **Bộ thử:**
  - Playwright B10-10, ca tích hợp R3-01: khởi động vào A, giữ phản hồi mẫu SD-02, gọi đường đóng, chờ A chốt và ghi điểm, rồi bấm sang Thư viện. Kết quả mong đợi: địa chỉ trở lại A, vùng viết khóa, không có `ed_doc_open` mới, đóng chỉ xong sau phản hồi mẫu.
    - Trình duyệt không có sự kiện đóng, nên B10-10 gọi `requestWindowClose` qua một móc chỉ chạy ở dev trong `main.ts` (`lilikanSample.requestClose`). Bản phát hành không có nhánh này.
  - Hai ca Node:
    - "while the window is closing, navigation is refused…";
    - "the discard question keeps the window closing…".
- **Đỏ trước khi sửa** (`3921b9e`, cùng bộ thử mới):
  - `node --test src/lib/workspace/writing-session.test.js`: 2 ca hỏng. Cổng đổi tuyến trả `true` khi cửa sổ đang chờ mẫu SD-02, và vùng viết không khóa lúc hỏi.
  - `npx playwright test tests/writing-flow.spec.js -g B10-10`: hỏng, địa chỉ sang `#/library`.
  - Sau khi sửa: Node 37/37, Playwright 121/121.
- **Nên sửa:** đã xóa khoảng trắng ở dòng trống trong Bàn giao. `git diff --check origin/main..HEAD` sạch.

### Người kiểm trên Windows (08/12)

Chủ dự án chạy `pnpm tauri dev` trên `main` 274fcaa; Claude đọc bản sao `diagnostics.sqlite3` trên máy (chỉ đọc).

| Ca | Kết quả | Căn cứ |
| --- | --- | --- |
| Tạo Truyện, Chương, gõ, đóng, mở lại | Đạt | Lần chạy `CB5E4BDF` 15:02: SD-02 `automatic.right_doc_right_position`, HP-01 có `first_window`, `resume_editable` |
| End task `lilikan.exe` giữa lúc gõ | Đạt | Mất một từ chưa qua nhịp lưu, mở lại vào đúng Chương, con trỏ sau chữ cuối còn lại. Lần chạy `D812B6CE` 15:09: SD-02 `automatic.right_doc_wrong_position` (vị trí bị kẹp về cuối đoạn) |
| Dòng SD-02, HP-01 trong `diagnostics.sqlite3` | Đạt | Mỗi lần khởi động có HP-01; mỗi lần Viết tiếp có SD-02, khoảng 100 ms |

Lỗi phát hiện, mỗi lỗi một phiếu:

- [P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md): tắt nhóm "WebView2 Manager" làm cửa sổ đen không đóng được, tiến trình chính giữ kho.
- [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md): mở lần hai mở cửa sổ mới chỉ để báo `vault.locked`.
- [P-B18](P-B18-diem-viet-tiep-khop-ban-luu.md): điểm Viết tiếp có `offset` vượt đoạn đã lưu sau khi ngắt (trái bất biến 3, 6a).
- [P-C10](P-C10-ghi-bu-ket-cuc-lan-chay.md): lần chạy bị ngắt có `outcome` trống; `library_ready` tính cả lúc tác giả tự sang Thư viện.

### Câu hỏi cho chủ dự án

Đã có quyết định 07/12: B10-Q1, B10-Q2 và phần dự phòng của B10-Q7 chuyển sang P-B12; B10-Q5 tạm dùng `<html lang>` cho v0 (khoảng trống đã biết); B10-Q6 thay bằng bất biến kết phiên; B10-Q7 giữ lần sửa đầu làm hành động có ích đầu, nút "Trở lại vùng viết" và phép đo thủ công để phiếu sau.

- **B10-Q1 · Bộ ghi phiên.** Bộ ghi ở lõi Rust; adapter chưa gọi nó và không có lệnh IPC nào nhận tín hiệu gõ, đổi Doc. Cờ ghi hiệu lực theo đích cần `cfg_scope_get`, mà adapter chưa có. Nối được thì phải sửa `src-tauri/` (gọi bộ ghi trong `ed_doc_save`, `ed_doc_open`, mở và đóng kho) hoặc thêm lệnh: một cái ngoài phạm vi, một cái phiếu cấm. Chưa làm. Đề nghị tách phiếu cho adapter, hoặc cho phép P-B10 sửa `src-tauri/`.
- **B10-Q2 · `local_panes`.** N3 chỉ đọc bảng này (Doc dự phòng của Viết tiếp, A09-Q2); chưa có ca dùng ghi, không có lệnh. Cần ca dùng N3 (làn A) cùng lệnh, hoặc cho `ed_doc_open` ở khung chính ghi kèm như `local_doc_opens`. Chưa làm.
- **B10-Q3 · Kệ hẹp.** `lib_shelf_list` chỉ trả Truyện, không có Bản thảo độc lập, ảnh bìa, số chữ. Theo B05-Q6, Kệ bỏ ba phần đó; trang Truyện dùng bìa mặc định vì chưa giải được `cover_asset_id` thành ảnh. Muốn hiện lại cần lệnh hoặc trường mới.
- **B10-Q4 · `pane_id`.** Khung chính dùng `main`, như bộ thử adapter P-B05. Tên này chưa có trong danh mục.
- **B10-Q5 · Ngôn ngữ Doc.** `EdDocOpenRes` không trả `language_tag`; Studio tạm dùng ngôn ngữ giao diện (`<html lang>`).
- **B10-Q6 · Đóng khi chưa lưu được.** Lượt `session_end` lỗi (lỗi không gửi lại được, hoặc hết `gui_lai_toi_da`) thì cửa sổ vẫn đóng và phần chưa lưu mất. Chọn cách hẹp: không giữ cửa sổ, để tác giả luôn thoát được. Có cần chặn đóng và hỏi lại không?
- **B10-Q7 · Phân loại SD-02.** Ánh xạ đang dùng: điểm có `reason` → `fallback_doc`; không có điểm → `missing_context` (mỗi lần khởi động); `ed_resume_get` hay `ed_doc_open` lỗi → `open_failed`; không có `caret` → `right_doc_no_anchor`, hoặc `right_doc_default_position` khi lõi đã dò lại; đặt đúng → `right_doc_right_position`; `offset` bị kẹp → `right_doc_wrong_position`; mất đoạn → `right_doc_default_position`. Chỉ đo lượt tự động lúc khởi động; nút Trở lại vùng viết còn tắt nên chưa có lượt `manual`.
- **B10-Q8 · Cỡ trang mặc định.** Kệ cần cỡ trang để tính số trang, nên adapter luôn gửi `limit`, mặc định 24 theo `lib.page_size` của `danh_muc_ma.toml` (hằng có chú thích dẫn nguồn). Đề nghị `tools/gen_ts.py` sinh giá trị mặc định của thiết lập.
- **B10-Q9 · Tên mới rỗng.** Lõi tạo Truyện, Chương với tên rỗng; giao diện hiện "Truyện chưa đặt tên", "Chương chưa đặt tên". Đổi tên cần `lib_story_update` và lệnh đổi tên Chương, adapter chưa có.
- **B10-Q10 (đã trả lời ở duyệt vòng 2: theo bất biến 2, hủy đổi Chương khi lưu lỗi) · Lưu lỗi không thử được khi đổi Chương.** Lỗi không gửi lại được (ví dụ `conflict.stale`) hoặc hết `gui_lai_toi_da` làm `Autosave` dừng hẳn, nên cổng kết phiên luôn hủy việc rời Doc. Tác giả chỉ thoát được bằng đóng cửa sổ (có hộp xác nhận). Chọn hẹp: không thêm đường bỏ phần chưa lưu khi đổi Chương. Có cần không?
- **B10-Q11 · Lần đóng kế sau khi lưu lỗi.** Hiện hộp xác nhận chỉ khi phần đang sửa vẫn chưa lưu được. Nếu trong lúc đó lượt gửi lại tự động đã lưu xong thì lần đóng kế đi qua cổng bình thường, không hỏi. Cách hiểu này có đúng ý "mà lưu vẫn lỗi" không?
- **B10-Q12 (đã xử lý theo bất biến 5 sau #83: nút Đọc lại với mọi mã) · Đọc điểm lỗi không thử được lúc khởi động.** Nút Thử lại theo `retry` của `loi.toml` (`ErrorState`); lỗi `retry = false` chỉ hiện lỗi, không có đường vào Thư viện. Có cần nút vào Thư viện cho ca này không?
