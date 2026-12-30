# P-E04 · Bộ công cụ chạy thật: bật tắt Wiki, Timeline và các mô-đun khác

- **Tạo lúc** 2026-12-25 10:39 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện; mọi màn có mô-đun bật tắt được.
- **Bản sửa của** Không có. Phiếu nối của [P-B84](P-B84-bo-cong-cu-cua-truyen.md). Mô phỏng #830 thấy app không có chỗ nào bật mô-đun. Chủ dự án đồng ý 25/12 10:18. Sửa 25/12 (TL) theo mô phỏng #858, chủ dự án đồng ý 15:37: cách viết của Truyện mới, đường lấy lệnh, trạng thái chờ của bản xem trước. Sửa 26/12 (TL) theo mô phỏng #909, chủ dự án đồng ý 08:30: lệnh đọc riêng `cfg_tools_get`, bỏ tính năng đã nhớ sau khi áp hoặc hoàn tác, chỗ đặt ca chung. Xét lại sau khi bật công cụ thêm 29/12 theo mô phỏng [#1080](https://github.com/nguyenvanhoang0/Lilikan/pull/1080). TL sửa 29/12 08:15 theo [tổng hợp #539](https://github.com/nguyenvanhoang0/Lilikan/pull/539). [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1330.md), mục 3 (TL 29/12).

- **Làn** B · **Bước** Đợt 3 (bước 4) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #909 đã duyệt 26/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md) đã gộp #911, [P-B84](P-B84-bo-cong-cu-cua-truyen.md) đã gộp #822) ([P-C25](P-C25-doi-cong-cu-xem-truoc-hoan-tac.md) đã gộp #1157); **Mở khóa** —

## Mục lục đọc

**17 mục · khoảng 5.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E04`; không mở cả tệp. Đọc đủ 17/17 mục trước khi sửa, ghi "Đã đọc 17/17" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/toolset/ToolsetPage.svelte` | dòng 38–190 | 38–190 | 632 |
| 2 | `app/src/lib/features/toolset/ToolsetSample.svelte` | dòng 1–89 | 1–89 | 421 |
| 3 | `app/src/lib/features/toolset/toolset.ts` | dòng 1–85 | 1–85 | 464 |
| 4 | `app/src/lib/features/toolset/preview.ts` | dòng 1–110 | 1–110 | 439 |
| 5 | `app/src/lib/features/toolset/labels.ts` | dòng 1–138 | 1–138 | 511 |
| 6 | `app/src/lib/features/toolset/sample.ts` | dòng 1–13 | 1–13 | 77 |
| 7 | `app/src/lib/shell/registry.ts` | dòng 1–50 | 1–50 | 257 |
| 8 | `src-tauri/src/configuration.rs` | dòng 20–75 | 20–75 | 145 |
| 9 | `docs/phieu/P-B84-bo-cong-cu-cua-truyen.md` | dòng 94–133 | 94–133 | 658 |
| 10 | `app/src/lib/bridge/app-commands.ts` | dòng 1–37 | 1–37 | 239 |
| 11 | `app/src/lib/features/transfer/ExportMarkdownView.svelte` | dòng 1–60 | 1–60 | 248 |
| 12 | `tools/gen_ts.py` | dòng 27–44 | 27–44 | 73 |
| 13 | `app/src/lib/bridge/scope-features.ts` | dòng 1–112 | 1–112 | 403 |
| 14 | `app/src/lib/features/toolset/ToolsetPage.svelte` | dòng 190–265 | 190–265 | 216 |
| 15 | `app/src/lib/features/toolset/PreviewDialog.svelte` | dòng 1–90 | 1–90 | 287 |
| 16 | `app/src/lib/features/toolset/register.sample.ts` | dòng 1–12 | 1–12 | 46 |
| 17 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tools.rs` | dòng 30–160 | 30–160 | 645 |


## Mục tiêu

Trong app thật, ở trang «Mùa gió chướng», tác giả bấm «Bộ công cụ»: thấy cách viết «Theo mặc định lúc tạo Truyện» và bốn công cụ đang bật. Bấm bật Mệnh đề, xem trước, Áp: công cụ bật, thông báo có Hoàn tác. Đổi sang Lập kế hoạch thì Lịch hư cấu và Dữ kiện theo mốc bật thêm, vài công cụ lên Nâng cao. Đổi sang Viết tự do thì chỉ còn Ý tưởng và những gì tác giả tự chỉnh. Mở lại app mọi thứ còn nguyên.

## Phạm vi sửa

`app/src/lib/features/toolset/` (`register.ts` mới, thành phần nối, `ToolsetPage.svelte`, `toolset.ts`, `preview.ts`, bộ thử Node), `app/src/lib/features/library/` (một lối vào ở Thư viện), `app/src/app/App.svelte`, `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `src-tauri/src/configuration.rs`, `main.rs` và bộ thử adapter; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: **chỉ** thêm hai dòng `cfg_tools_get`, `cfg_tools_change`; `docs/phat-trien/hop-dong/mau-cong-cu/cfg_tools_cases.json` (mới; `gia/` chỉ dành cho hợp đồng đọc) kèm một dòng ở `hop-dong/README.md` và một tệp thử `crates/lilikan-core/src/foundation/n6_framework/configuration/tests/tools_cases.rs` đọc nó (ngoài làn B, phiếu cho phép); `tools/gen_ts.py` (phiếu cho phép).

**Thiết kế:** `docs/thiet-ke/bang/` A22 mục 1, A10. Khung tạm: phần hình đã có ở P-B84.

[P-E02](P-E02-tao-quyen-va-doi-chuong-that.md) cũng sửa `StoryPage.svelte`, `App.svelte`; PR gộp sau lấy `main`.

## Hợp đồng

- **Hai lệnh mới.** `cfg_tools_get` (loại `query`, bước 2, mô tả «Cấu hình, cách viết, gói và dấu của một phạm vi cho màn Bộ công cụ (dùng: E04, TL 26/12)») gọi `read_tools`. **Không** đổi `cfg_scope_get` của [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md): lệnh đó đòi ID Thư viện, không trả cách viết và dấu, và các màn khác đang dùng. `cfg_tools_change` (loại `mutation`, bước 2, mô tả «Xem trước, áp hoặc hoàn tác một thay đổi công cụ ở Truyện, Quyển hay mặc định cho Truyện mới (dùng: E04, TL 25/12)») gọi `change_tools`. Đích mặc định cho Truyện mới gửi không kèm ID.
- **Màn lấy lệnh** qua `appCommands()` của [P-B97](P-B97-xuat-markdown-that.md); không sửa `lib/shell/`.
- **Mọi kết quả lấy từ lõi.** Bỏ phép tính trạng thái ở `toolset.ts`; `preview.ts` chỉ dựng dòng chữ từ `before`, `after`, `volumes`. Hai ca Quyển ở quyết định TL của P-B84 theo lõi, đổi ca thử tương ứng; mô-đun gốc bật kèm có dấu «tự chỉnh» và nút Đặt lại, đổi ca `turning_on_a_module_brings_its_roots_at_basic_without_marking_them`. Phép tính cũ dời sang một tệp **chỉ dùng cho cầu mẫu và bản mẫu**, sửa theo lõi; khoảng 20 dòng ca chung ở `docs/phat-trien/hop-dong/mau-cong-cu/cfg_tools_cases.json` được bộ thử Rust và Node cùng đọc để hai bên không lệch.
- **Mở màn:** đăng ký ở `register.ts` với `place: "story"`: [P-E10](P-E10-noi-man-can-xu-ly.md) đã làm mọi màn như vậy tự thành liên kết ở trang Truyện, **không thêm nút riêng**; bản mẫu đổi ID thành `toolset-sample`. Địa chỉ `#/p/toolset?story=<ID>`. Phạm vi là Truyện này, từng Quyển, và «Mặc định cho Truyện mới» (chưa có nhóm Soạn thảo trong Cài đặt thật nên đặt tạm ở đây, ghi Chỗ lệch). Thêm địa chỉ `#/p/toolset?scope=new-story`, không cần Truyện, chỉ hiện «Mặc định cho Truyện mới»: Thư viện chưa có Truyện nào vẫn đặt được mặc định. Lối vào là nút «Bộ công cụ cho Truyện mới» ở Thư viện, hiện cả khi Kệ trống: app không có thanh địa chỉ để gõ.
- **Danh mục mô-đun, cách viết, gói** lấy từ bản sinh tự `danh_muc_ma.toml`: `tools/gen_ts.py` thêm phần đó vào `codes.ts` (phiếu cho phép), thay bảng chép tay ở `sample.ts`. Tên cho tác giả qua `t()`, kèm một ca Node: mọi mã trong bản sinh đều có tên.
- **Truyện chưa áp bộ nào:** ô cách viết ghi «Theo mặc định lúc tạo Truyện»; chọn một cách viết thì áp từ đó. Ô gói mờ tới khi đã có cách viết, kèm một câu giải thích. «Mặc định cho Truyện mới» chưa áp bộ nào thì hiện Kết hợp, lấy từ `[kit_new_story]`.
- **Hộp xem trước** mở ngay, có trạng thái đang tải và lỗi; kết quả về trễ của lượt cũ bị bỏ.
- **Dòng «Giữ»:** khi tắt Wiki, không nêu số hồ sơ, chỉ nói dữ liệu được giữ; không gọi thêm lệnh để đếm.
- **Áp** gửi `stamp` của bản xem trước; `conflict.stale` thì hiện dải «Tải lại» như `?case=stale`. Mất kết quả thì hộp giữ nguyên, bấm Áp lại gửi cùng `op_id`; đổi thao tác thì `op_id` mới. **Hoàn tác** gọi lõi với phạm vi và `op_id` đã nhớ ở thông báo, cả khi tác giả đã đổi Phạm vi; `conflict.state` thì báo «Công cụ đã đổi tiếp, không hoàn tác được»; `notfound.object` thì báo «Lượt này đã quá cũ, không hoàn tác được» và gỡ nút Hoàn tác. Hoàn tác mất kết quả thì bấm lại gửi cùng `op_id` của yêu cầu hoàn tác.
- **Đang xem một Quyển** thì đọc thêm Truyện để biết mục nào «Khác Truyện»; không suy từ nguồn của từng giá trị.
- **Sau khi áp hoặc hoàn tác thành công,** gọi `invalidate()` không kèm phạm vi của `bridge/scope-features.ts`, vì đổi ở Truyện hay Thư viện còn ảnh hưởng các Quyển. Màn đang mở và các màn khác đọc lại khi được mở; không cần tải lại app.
- **Xét lại:** áp hoặc hoàn tác làm một công cụ bật lên thì adapter gọi hàm xét lại cả kho của [P-A84](P-A84-diem-noi-chung-cua-lenh.md) sau khi lượt đổi đã xong; phiếu đó chưa gộp thì ghi vào Còn mở, bên gộp sau nối.
- **Kho chỉ đọc:** xem được, mọi nút ghi mờ.
- **Bản mẫu** còn xem được ở `#/p/toolset-sample` với các tình huống của P-B84; ca của P-B84 đổi đường dẫn.

## Miền hỗ trợ

- Trong miền: Truyện 100 Quyển; cửa sổ từ 840 px; Telex, VNI; MHT-05, MHT-06.
- Ngoài miền: bật từng tính năng lẻ; mức kiểm tra; Bộ của tôi; lời nhắc ở các màn khi mô-đun đang tắt.

## Tiến độ

- [x] Hai lệnh và bộ thử adapter, bản sinh danh mục, tệp ca chung cho Rust
- [x] Ca đỏ của giao diện trên cầu mẫu
- [x] Nối màn, nút ở trang Truyện
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Quyển bật riêng Quan hệ, Truyện đổi sang Viết tự do: áp được, và dòng Quyển nêu «còn thiếu Wiki» từ `missing_dependencies` (TL 29/12, P-C25 câu 1).
- [x] Thư viện chưa có Truyện: bấm «Bộ công cụ cho Truyện mới», đổi sang Viết tự do, tạo Truyện: Truyện mới theo.
- [x] Hoàn tác hết hạn chờ khi lõi đã làm, bấm lại: báo đã hoàn tác, không báo «đã đổi tiếp».
- [x] Ca ở Mục tiêu, kiểm thân yêu cầu gửi đi; tải lại trang giữa các bước.
- [x] Truyện tạo với Kết hợp, đổi sang Viết tự do: chỉ còn Ý tưởng; Hoàn tác thì bốn công cụ về.
- [x] Đã đọc tính năng của một Quyển, rồi áp và hoàn tác ở Truyện: lần đọc kế tiếp của Quyển gọi lại lõi và ra giá trị mới.
- [x] Tắt Wiki: xem trước nêu Quan hệ tắt theo; Hủy thì công tắc đứng yên, không có lượt ghi.
- [x] Đổi ở Quyển, «Theo Truyện»; đổi mặc định cho Truyện mới rồi tạo Truyện: Truyện mới theo, Truyện cũ không.
- [x] Cấu hình đổi ở nơi khác khi hộp đang mở; hết hạn chờ rồi gửi lại; hoàn tác khi đã đổi tiếp.
- [x] Bản sinh của danh mục khớp `danh_muc_ma.toml` (cổng sinh mã của CI).
- [x] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1246 đã duyệt Đạt.
- [ ] **Người kiểm:** bật, tắt và hoàn tác Timeline trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Nhóm Soạn thảo ở Cài đặt; danh mục đủ chức năng (F9).

## Bàn giao

**Trạng thái:** xong, chờ duyệt. Đã đọc 17/17 ở cả hai phiên.

**Đã có**

- Lõi và adapter như phiên trước. Thêm: P-A84 đã gộp nên lượt làm một công cụ của Truyện bật lên thì `cfg_tools_change` xét lại Truyện đó.
- `bridge/sample-tools.ts`: phép tính của cầu mẫu, khớp 22 ca chung với lõi. `cfgScopeGet` mẫu đọc cùng trạng thái.
- Màn: `StoryToolset` (app thật) và `ToolsetSample` cùng dùng `ToolsetScreen`; `change.svelte.ts` giữ xem trước, `op_id`, dấu. Không còn phép tính ở `toolset.ts`, `preview.ts`.
- Cấu hình đổi ở nơi khác được báo ngay khi hộp mở, nếu dấu của bản xem trước khác dấu màn đang hiện.
- Nút «Bộ công cụ cho Truyện mới» ở Thư viện, cả khi Kệ trống.

**Chỗ lệch**

- Hai ca Quyển ở quyết định 25/12 của P-B84 theo lõi sau P-C25 (Quyết định TL 29/12 22:55).
- «Mặc định cho Truyện mới» nằm ở ô Phạm vi, chờ nhóm Soạn thảo trong Cài đặt.
- `TOOL_CATALOG` ở `tool-catalog.ts` (TL đồng ý). Tên cho tác giả ở `vi.json`, một ca Node so với danh mục.
- Bỏ câu «vì không còn công cụ nào cần»: lõi ghim mô-đun gốc bật kèm nên không còn lúc nào xảy ra.
- 14 tệp Playwright chỉ thêm `exact: true` cho nút «Truyện mới», vì nhãn nút mới chứa chữ đó.
- Cầu mẫu mở sẵn mục tiêu, tiến độ cho Truyện chưa chỉnh công cụ, để ca của các màn đó còn chạy.

**Câu hỏi cho TL**

1. Phiếu ghi xét lại «cả kho»; đã xét lại đúng Truyện vừa đổi, vì M5, M6, M7 chỉ hỏi tính năng ở Truyện. Đổi mặc định Thư viện không xét lại Truyện nào; kho rất cũ có Truyện chưa nhận mặc định thì bị bỏ qua. Giữ vậy?

**Chưa làm:** ô Người kiểm trên Windows. Nợ hình: `docs/phat-trien/no-hinh/P-E04.md`.

**Mở ngoài mục lục:** `tool_edit.rs`, `module.rs`, `scope.rs`, `received.rs`, `tool_history.rs`, để chép phép tính cho cầu mẫu.

**Tiêu hao:** 2 phiên; không đọc được % hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1246 đã gộp vào `main` qua PR ghép #1368. TL trả lời: giữ, chỉ xét lại đúng Truyện vừa đổi. Mục Nên sửa giao [P-F33](P-F33-cai-dat-chung-tim-duoc-dat-lai-duoc.md).
