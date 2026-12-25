# P-C25 · Đổi từng công cụ: xem trước, áp và hoàn tác trong lõi

- **Tạo lúc** 2026-12-25 10:39 (UTC+07:00)
- **Ảnh hưởng đến** `n6_framework/configuration`; màn Bộ công cụ.
- **Bản sửa của** Không có. Bàn giao của [P-B84](P-B84-bo-cong-cu-cua-truyen.md) ghi «hoàn tác một lượt đổi mức còn chờ chốt», và quyết định TL 25/12 08:47: kết quả lấy từ lõi, bỏ phép tính ở giao diện. Lõi mới xem trước và hoàn tác được **bộ**, chưa có cho từng công cụ; lệnh đọc chưa trả bộ đang áp. Chủ dự án đồng ý 25/12 10:18.

- **Làn** C · **Bước** Đợt 3 (bước 2) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N6) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C24](P-C24-truyen-moi-mac-dinh-ket-hop.md) (cùng tệp, cùng phép đọc); **Mở khóa** [P-E04](P-E04-noi-bo-cong-cu.md)

## Mục lục đọc

**9 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C25`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/configuration/module.rs` | dòng 46–175 | 46–175 | 549 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/configuration/module.rs` | dòng 252–405 | 252–405 | 397 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 55–75 | 55–75 | 111 |
| 4 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 219–232 | 219–232 | 54 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 330–400 | 330–400 | 252 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/configuration/kit.rs` | dòng 20–175 | 20–175 | 613 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/core_events.rs` | dòng 235–275 | 235–275 | 128 |
| 8 | `docs/phieu/P-B84-bo-cong-cu-cua-truyen.md` | dòng 44–58 | 44–58 | 659 |
| 9 | `docs/phieu/P-B84-bo-cong-cu-cua-truyen.md` | dòng 122–133 | 122–133 | 188 |


## Mục tiêu

«Mùa gió chướng» đang Kết hợp. Tác giả bấm tắt Wiki: lõi trả trước rằng Wiki và Quan hệ sẽ tắt, chưa ghi gì. Áp thì cả hai tắt trong một lượt; Hoàn tác thì trở lại đúng như cũ, kể cả khi trước đó Quan hệ đang ở Nâng cao. Bật Quan hệ khi Wiki tắt thì Wiki bật theo.

## Bất biến

1. **Xem trước và áp cho cùng kết quả,** qua cùng một phép tính. Xem trước không ghi.
2. **Một lượt, một giao dịch, một sự kiện** `scope.level_changed`, dù đổi bao nhiêu dòng.
3. **Kết quả của từng thao tác** (theo Hợp đồng của P-B84):
   - *Bật* từ tắt: bật mọi tính năng Cơ bản của mô-đun. *Lên Nâng cao*: thêm mọi tính năng Nâng cao. *Về Cơ bản*: tắt mọi tính năng Nâng cao, giữ tính năng Cơ bản đang bật; không còn cái nào thì bật đủ phần Cơ bản.
   - *Tắt*: mô-đun và mọi mô-đun cần nó tắt theo; lựa chọn riêng của các mô-đun đó còn nguyên để tự về khi mô-đun gốc bật lại.
   - *Bật thứ cần mô-đun gốc đang tắt*: mô-đun gốc bật theo ở phần Cơ bản, **kể cả tính năng của nó**, không chỉ mức; nếu chính tác giả đã tắt mô-đun gốc thì bỏ dấu tắt đó.
   - *Đặt lại*: bỏ mọi lựa chọn riêng của mô-đun ở phạm vi này, gồm cả phần tự chỉnh nằm trong bộ đang áp.
4. **Hoàn tác đúng hàng:** trả từng dòng của lượt về giá trị cũ, dòng trước đó không có thì bỏ. Có dòng nào đã đổi tiếp sau lượt đó: `conflict.state`, không đổi gì.
5. **Không ghi trên bản xem trước đã cũ:** bên gọi gửi dấu cấu hình đã xem; khác hiện trạng thì `conflict.stale`.
6. **Quyển giữ lựa chọn riêng.** Đổi ở Truyện không sửa dòng nào của Quyển; kết quả nêu những Quyển có lựa chọn riêng, trước và sau.
7. **Phép giải cấu hình hiện có không đổi** (`resolve_scope`); hai ca Quyển ở quyết định TL của P-B84 đúng như lõi đang tính.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, hai chiều, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Bật Quan hệ khi Wiki tắt, ở kho «Viết tự do» | tạo được hồ sơ Wiki và quan hệ, không `module.off` |
| 3 | Tác giả đã tắt Wiki, rồi bật Quan hệ | dấu tắt của Wiki bỏ; hoàn tác thì Wiki tắt lại |
| 4 | Gói Trinh thám trên «Viết tự do» (chỉ có `wiki.relx`), đưa Quan hệ về Cơ bản | vẫn bật, mức Cơ bản |
| 5 | Lên Nâng cao rồi về Cơ bản khi chỉ có `wiki.prof` | không tự bật thêm `wiki.cite` |
| 6 | Tắt Wiki khi Quan hệ, Mệnh đề, Dữ kiện theo mốc đang bật; bật lại Wiki | bốn mô-đun tắt; bật lại thì cả bốn về như trước |
| 7 | Tự chỉnh, đổi cách viết, Đặt lại | giữ qua lần đổi; đặt lại thì theo cách viết mới |
| 8 | Đổi ở Quyển; Theo Truyện (đặt lại ở Quyển) | chỉ Quyển đổi; trở về theo Truyện |
| 9 | Đổi ở Truyện khi Quyển 2 có lựa chọn riêng | dòng của Quyển 2 nguyên; kết quả nêu Quyển 2 trước và sau |
| 10 | Đổi ở Thư viện | chỉ Truyện tạo sau đổi; `cfg.defaults_version` tăng một, hoàn tác tăng một |
| 11 | Hoàn tác khi đã có lượt sau đổi cùng dòng; lượt sau đổi mô-đun khác | `conflict.state`; hoàn tác được |
| 12 | Dấu cũ; gửi lại cùng `op_id` khi dấu đã khác | `conflict.stale`; kết quả cũ |
| 13 | Đọc: có bộ đã áp, có tự chỉnh, chưa có bộ | trả đúng cách viết, gói, danh sách mô-đun có lựa chọn riêng; chưa có bộ thì cách viết trống |
| 14 | Mã mô-đun lạ; phần nền; mô-đun không có Nâng cao mà yêu cầu Nâng cao | `input.invalid`, không ghi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/configuration/` và bộ thử, kiểu TS sinh lại. Không migration, không lệnh Tauri, không đổi danh mục. `cfg_module_set`, `cfg_kit_apply` giữ nguyên hành vi.

## Hợp đồng

- `change_tools(vault, req, now)`: `req { op_id, target, stamp, action }`, `action` là `preview { edit }`, `apply { edit }`, `undo { op_id }`. `edit` là `switch { module, on }`, `level { module, level }`, `reset { module }`, hoặc `kit { base, packs }`.
- Kết quả: `before`, `after` (mức và tính năng từng mô-đun, kèm mô-đun gốc còn thiếu), `volumes` (chỉ Quyển có lựa chọn riêng), `stamp`.
- Dữ liệu để hoàn tác lưu ở phần `payload` của sự kiện của lượt đó (dòng cũ và dòng mới); sự kiện đã bị dọn thì hoàn tác trả `notfound.object`. Phần `kit` dùng lịch sử `kit_applies` sẵn có.
- `CfgScopeGetRes` thêm `kit: { apply_id, base, packs } | null`, `own_modules` (mô-đun có lựa chọn riêng tại đúng phạm vi hỏi) và `stamp`. Đích Thư viện nhận được **không cần ID**, vì giao diện không có ID đó.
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

- [ ] Mười bốn ca của Bảng ca đạt.
- [ ] Ca ngẫu nhiên: 200 chuỗi thao tác, mỗi thao tác xem trước bằng đúng kết quả áp; hoàn tác ngược cả chuỗi về trạng thái đầu.
- [ ] Bộ thử cấu hình hiện có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh Tauri và giao diện ([P-E04](P-E04-noi-bo-cong-cu.md)).

## Bàn giao
