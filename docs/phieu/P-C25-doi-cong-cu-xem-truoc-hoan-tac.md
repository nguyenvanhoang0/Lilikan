# P-C25 · Đổi từng công cụ: xem trước, áp và hoàn tác trong lõi

- **Tạo lúc** 2026-12-25 10:39 (UTC+07:00)
- **Ảnh hưởng đến** `n6_framework/configuration`; màn Bộ công cụ.
- **Bản sửa của** Không có. Bàn giao của [P-B84](P-B84-bo-cong-cu-cua-truyen.md) ghi «hoàn tác một lượt đổi mức còn chờ chốt», và quyết định TL 25/12 08:47: kết quả lấy từ lõi, bỏ phép tính ở giao diện. Lõi mới xem trước và hoàn tác được **bộ**, chưa có cho từng công cụ; lệnh đọc chưa trả bộ đang áp. Chủ dự án đồng ý 25/12 10:18. Sửa 25/12 (TL) theo mô phỏng #857, chủ dự án đồng ý 15:37: cách viết áp ở Truyện thay hẳn phần nhận lúc tạo, giữ mục tự chỉnh; mô-đun gốc không bị rỗng; hàm đọc riêng.

- **Làn** C · **Bước** Đợt 3 (bước 2) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N6) · **Mô phỏng** #857 đã duyệt 25/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-C24](P-C24-truyen-moi-mac-dinh-ket-hop.md) đã gộp #866); **Mở khóa** [P-E04](P-E04-noi-bo-cong-cu.md)

## Mục lục đọc

**15 mục · khoảng 4.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C25`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/configuration/module.rs` | dòng 46–175 | 46–175 | 549 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/configuration/module.rs` | dòng 252–412 | 252–412 | 430 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 59–80 | 59–80 | 113 |
| 4 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 225–238 | 225–238 | 54 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 335–446 | 335–446 | 426 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/configuration/kit.rs` | dòng 20–185 | 20–185 | 652 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/core_events.rs` | dòng 235–275 | 235–275 | 128 |
| 8 | `docs/phieu/P-B84-bo-cong-cu-cua-truyen.md` | dòng 44–58 | 44–58 | 659 |
| 9 | `docs/phieu/P-B84-bo-cong-cu-cua-truyen.md` | dòng 122–133 | 122–133 | 188 |
| 10 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 307–333 | 307–333 | 84 |
| 11 | `crates/lilikan-core/src/foundation/n6_framework/configuration/received.rs` | dòng 63–102 | 63–102 | 144 |
| 12 | `crates/lilikan-core/src/foundation/n6_framework/configuration/kit.rs` | dòng 217–256 | 217–256 | 97 |
| 13 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tests/kits.rs` | dòng 468–501 | 468–501 | 76 |
| 14 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 136–149 | 136–149 | 677 |
| 15 | `crates/lilikan-core/src/foundation/n6_framework/configuration/catalog.rs` | dòng 102–128 | 102–128 | 72 |


## Mục tiêu

«Mùa gió chướng» đang Kết hợp. Tác giả bấm tắt Wiki: lõi trả trước rằng Wiki và Quan hệ sẽ tắt, chưa ghi gì. Áp thì cả hai tắt trong một lượt; Hoàn tác thì trở lại đúng như cũ, kể cả khi trước đó Quan hệ đang ở Nâng cao. Bật Quan hệ khi Wiki tắt thì Wiki bật theo.

## Bất biến

1. **Xem trước và áp cho cùng kết quả,** qua cùng một phép tính. Xem trước không ghi.
2. **Một lượt, một giao dịch, một sự kiện** `scope.level_changed`, dù đổi bao nhiêu dòng.
3. **Kết quả của từng thao tác** (theo Hợp đồng của P-B84):
   - *Bật* từ tắt: bật mọi tính năng Cơ bản của mô-đun. *Lên Nâng cao*: thêm mọi tính năng Nâng cao. *Về Cơ bản*: tắt mọi tính năng Nâng cao, giữ tính năng Cơ bản đang bật; không còn cái nào thì bật đủ phần Cơ bản.
   - *Tắt*: mô-đun và mọi mô-đun cần nó tắt theo; lựa chọn riêng của các mô-đun đó còn nguyên để tự về khi mô-đun gốc bật lại.
   - *Bật thứ cần mô-đun gốc đang tắt*: mô-đun gốc bật theo ở phần Cơ bản, **kể cả tính năng của nó**, không chỉ mức; nếu chính tác giả đã tắt mô-đun gốc thì bỏ dấu tắt đó. Điều này giữ đúng sau **mọi** thao tác, gồm đổi cách viết và đặt lại: thao tác tự ghi bù dòng cho mô-đun gốc ở đúng phạm vi. Mô-đun gốc bật kèm vì vậy có lựa chọn riêng.
   - *Đặt lại*: bỏ mọi lựa chọn riêng của mô-đun ở phạm vi này, gồm cả phần tự chỉnh nằm trong bộ đang áp.
4. **Hoàn tác đúng hàng:** trả từng dòng của lượt về giá trị cũ, dòng trước đó không có thì bỏ. Có lượt sau đã chạm một dòng của lượt đó (dù giá trị nay giống nhau), hoặc hoàn tác sẽ để lại mô-đun gốc không có tính năng nào: `conflict.state`, không đổi gì.
5. **Không ghi trên bản xem trước đã cũ:** bên gọi gửi dấu cấu hình đã xem; khác hiện trạng thì `conflict.stale`. Chỉ `apply` kiểm; `preview` trả dấu mới, `undo` không cần dấu.
6. **Quyển giữ lựa chọn riêng.** Đổi ở Truyện không sửa dòng nào của Quyển; kết quả nêu những Quyển có lựa chọn riêng, trước và sau.
7. **Cách viết áp ở Truyện thay hẳn phần tính năng và mức đã nhận lúc tạo** (chủ dự án chốt 25/12 15:37); mục tác giả tự chỉnh và các thiết lập khác giữ nguyên. Hiện nay Truyện tạo với Kết hợp rồi đổi sang «Viết tự do» không tắt được công cụ nào. Ngoài điều này, phép giải (`resolve_scope`) không đổi: Quyển chỉ bật Wiki thì Quan hệ ở Quyển vẫn tắt tới khi Quyển bật; mô-đun không có tính năng nào bật thì kết quả ghi là tắt.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, hai chiều, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Bật Quan hệ khi Wiki tắt, ở kho «Viết tự do» | tạo được hồ sơ Wiki và quan hệ, không `module.off` |
| 3 | Tác giả đã tắt Wiki, rồi bật Quan hệ | dấu tắt của Wiki bỏ; hoàn tác thì Wiki tắt lại |
| 4 | Gói Trinh thám trên «Viết tự do» (chỉ có `wiki.relx`), đưa Quan hệ về Cơ bản | vẫn bật, mức Cơ bản |
| 5 | Lên Nâng cao rồi về Cơ bản khi chỉ có `wiki.prof` | không tự bật thêm `wiki.cite` |
| 6 | Tắt Wiki khi Quan hệ, Mệnh đề, Dữ kiện theo mốc đang bật; bật lại Wiki | bốn mô-đun tắt; bật lại thì ba mô-đun kia về như trước, Wiki có đủ phần Cơ bản |
| 7 | Tự chỉnh, đổi cách viết, Đặt lại | giữ qua lần đổi; đặt lại thì theo cách viết mới |
| 8 | Đổi ở Quyển; Theo Truyện (đặt lại ở Quyển) | chỉ Quyển đổi; trở về theo Truyện |
| 9 | Đổi ở Truyện khi Quyển 2 có lựa chọn riêng, thêm một Quyển ở Lưu trữ | dòng của Quyển 2 nguyên; kết quả nêu Quyển 2 trước và sau |
| 10 | Đổi ở Thư viện | chỉ Truyện tạo sau đổi; `cfg.defaults_version` tăng một, hoàn tác tăng một |
| 11 | Hoàn tác khi đã có lượt sau đổi cùng dòng; lượt sau đổi mô-đun khác | `conflict.state`; hoàn tác được |
| 12 | Dấu cũ; gửi lại cùng `op_id` khi dấu đã khác | `conflict.stale`; kết quả cũ |
| 13 | Đọc: có bộ đã áp, có tự chỉnh, chưa có bộ | trả đúng cách viết, gói, danh sách mô-đun có lựa chọn riêng; chưa có bộ thì cách viết trống |
| 15 | Truyện tạo với Kết hợp, đổi sang Viết tự do; Hoàn tác | chỉ còn Ý tưởng; bốn công cụ về |
| 16 | Tự chỉnh Quan hệ lên Nâng cao rồi đổi sang Viết tự do | Quan hệ giữ, Wiki còn dùng được: tạo được hồ sơ |
| 17 | Bật Quan hệ (kèm Wiki), bật Mệnh đề, hoàn tác lượt đầu | `conflict.state` |
| 18 | `kit` ở Quyển; `level` bằng `off` | `input.invalid` |
| 14 | Mã mô-đun lạ; phần nền; mô-đun không có Nâng cao mà yêu cầu Nâng cao | `input.invalid`, không ghi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/configuration/` và bộ thử, kiểu TS sinh lại. Không migration, không lệnh Tauri, không đổi danh mục. `cfg_module_set` giữ nguyên hành vi; `cfg_kit_apply` ở Truyện đổi theo Bất biến 7 (chưa lệnh nào gọi). Hai câu ở đặc tả đã sửa cùng lượt với phiếu này: 17 §4.1 và LT-02.

## Hợp đồng

- `change_tools(vault, req, now)`: `req { op_id, target, stamp, action }`, `action` là `preview { edit }`, `apply { edit }`, `undo { op_id }`. `edit` là `switch { module, on }`, `level { module, level }`, `reset { module }`, hoặc `kit { base, packs }`.
- Kết quả: `before`, `after` (mức và tính năng từng mô-đun, kèm mô-đun gốc còn thiếu), `volumes` (chỉ Quyển có lựa chọn riêng), `stamp`.
- Dữ liệu để hoàn tác lưu ở phần `payload` của sự kiện của lượt đó (dòng cũ và dòng mới); sự kiện đã bị dọn thì hoàn tác trả `notfound.object`. Phần `kit` dùng lịch sử `kit_applies` sẵn có.
- **Hàm đọc mới** `read_tools(vault, target) -> { configuration, kit: { apply_id, base, packs } | null, own_modules, stamp }`; `own_modules` là mô-đun có lựa chọn riêng tại đúng phạm vi hỏi. Đích `library` **không cần ID**, vì giao diện không có ID đó. `CfgScopeGetReq`, `CfgScopeGetRes` không đổi; lệnh `cfg_scope_get` ở P-E04 gọi hàm mới.
- **Dấu** là SHA-256 của các dòng cấu hình và bộ đang áp ở đích, ở cấp trên của đích và ở các Quyển có lựa chọn riêng; không gồm giờ và mã lượt.
- **Hoàn tác** tìm `op_id` ở `kit_applies` trước, rồi mới tới sự kiện; `op_id` thuộc đích khác thì `conflict.state`. Gửi lại lượt áp: `before` dựng từ dòng cũ trong sự kiện, phần còn lại đọc hiện tại.
- Các kiểu cần cho giao diện có `TS`. Tên lệnh Tauri ở P-E04.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện 100 Quyển.
- Ngoài miền: bật từng tính năng lẻ; mức kiểm tra; hoàn tác nhiều cấp.

## Tiến độ

- [ ] Kế hoạch: bất biến → ca đỏ
- [ ] Ca đỏ theo Bảng ca
- [ ] Đổi, xem trước, hoàn tác; lệnh đọc
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười tám ca của Bảng ca đạt.
- [ ] Ca ngẫu nhiên: 200 chuỗi thao tác, mỗi thao tác xem trước bằng đúng kết quả áp; hoàn tác ngược cả chuỗi về trạng thái đầu (không so bộ đếm mặc định, giờ và lịch sử bộ).
- [ ] Bộ thử cấu hình hiện có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri và giao diện ([P-E04](P-E04-noi-bo-cong-cu.md)).

## Bàn giao
