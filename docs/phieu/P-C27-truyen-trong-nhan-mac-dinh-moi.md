# P-C27 · Mở lại Truyện còn trống thì nhận mặc định hiện hành

- **Tạo lúc** 2026-12-25 21:27 (UTC+07:00)
- **Ảnh hưởng đến** `lib_story_create`, bản chụp mặc định của Truyện; [17 §6.10](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) (dòng «Thêm là tạo-hoặc-mở lại»).
- **Bản sửa của** Không có. Câu hỏi của lượt duyệt #866 ([P-C24](P-C24-truyen-moi-mac-dinh-ket-hop.md)): «Tạo Truyện» mở lại Truyện còn trống, nên Truyện đó giữ bản chụp cũ. chủ dự án đồng ý 25/12 21:22. Sửa 26/12 (TL) theo mô phỏng #901, chủ dự án đồng ý 08:30: so bản chụp theo cả nội dung, sao lưu tự động dùng chung phép kiểm trống, ca quy tắc riêng.

- **Làn** C · **Bước** Đợt 3 (bước 2) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N6) · **Mô phỏng** #901 đã duyệt 26/12 · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-C24](P-C24-truyen-moi-mac-dinh-ket-hop.md) đã gộp #866, [P-A29](P-A29-tao-hoac-mo-lai-muc-trong.md) đã gộp); **Mở khóa** ca «đổi mặc định rồi tạo Truyện» của [P-E04](P-E04-noi-bo-cong-cu.md)

## Mục lục đọc

**10 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C27`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/configuration/received.rs` | dòng 1–149 | 1–149 | 506 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 278–290 | 278–290 | 50 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/empty_items.rs` | dòng 1–56 | 1–56 | 243 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 109–171 | 109–171 | 219 |
| 5 | `docs/phat-trien/sqlite/workspace/nen/0007_n6_cau_hinh.sql` | dòng 6–88 | 6–88 | 465 |
| 6 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 549–562 | 549–562 | 1.035 |
| 7 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tests/new_story.rs` | dòng 1–60 | 1–60 | 164 |
| 8 | `crates/lilikan-core/src/foundation/n6_framework/configuration/mod.rs` | dòng 14–30 | 14–30 | 55 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/backup/candidates.rs` | dòng 15–60 | 15–60 | 233 |
| 10 | `crates/lilikan-core/src/foundation/n2_library/tests/empty_items.rs` | dòng 176–237 | 176–237 | 283 |


## Mục tiêu

Tác giả bấm Tạo Truyện, chưa viết gì, rồi vào «Mặc định cho Truyện mới» chọn Viết tự do. Bấm Tạo Truyện lần nữa: app mở lại đúng Truyện trống đó, và Truyện theo cách Viết tự do, không phải Kết hợp như lúc đầu. Kho cũ có một Truyện trống tạo trước P-C24 (mọi mô-đun tắt) thì lần Tạo Truyện kế tiếp cũng nhận mặc định hiện hành.

## Bất biến

1. **Chỉ Truyện còn trống được mở lại** mới chụp lại. Truyện có nội dung, đã đặt tên, ở Lưu trữ thì không đổi.
2. **Tác giả đã chỉnh công cụ của Truyện thì không còn trống.** Phép kiểm hiện chỉ xét `scope_settings`; phải xét cả mức mô-đun, tính năng, quy tắc riêng và bộ đã áp của Truyện. Khi đó Tạo Truyện tạo Truyện mới, và sao lưu tự động **không** bỏ qua Truyện đó nữa, vì hai nơi dùng chung phép kiểm này. `policy_exceptions` không xét.
3. **Bằng Truyện mới.** Sau khi mở lại, cấu hình đọc ra giống hệt một Truyện vừa tạo lúc đó, cả nguồn từng giá trị.
4. **Trong một giao dịch** với phép kiểm trống. Bản chụp đang đúng thì không ghi gì, giữ `received_utc_ms` cũ. «Đúng» là cả tập khóa, giá trị và `defaults_version` khớp hoàn toàn; **không** chỉ so `defaults_version`, vì kho cũ và gói nhập có thể trùng số mà khác nội dung.
5. **Phần khác của §6.10 giữ nguyên:** cùng ID, `reused = true`, không sự kiện tạo, không đổi `updated_utc_ms`.
6. Truyện trống do nhập gói mang bản chụp của gói cũng theo quy tắc này khi được mở lại.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Truyện trống có bản chụp cũ, mọi mô-đun tắt; thử cả khi `defaults_version` trùng Thư viện hiện hành | sau Tạo Truyện: đúng mặc định hiện hành |
| 3 | Truyện trống, đã bật một mô-đun riêng; đã tắt một tính năng; đã đặt một quy tắc riêng (chèn thẳng `policy_rules`, chưa có hàm ghi); đã áp một bộ | mỗi trường hợp: Tạo Truyện ra Truyện mới, Truyện cũ không đổi |
| 4 | Đã chỉnh rồi hoàn tác hết, không còn dòng riêng nào | vẫn là trống nếu không còn dòng nào; còn lịch sử áp bộ thì coi là không trống |
| 5 | Mặc định không đổi, bấm Tạo Truyện hai lần | không ghi dòng nào ở lần hai |
| 6 | Gửi lại cùng `op_id` | như §6.10 hiện nay. Lượt đầu là mở lại (`reused`) thì không để dấu vết, nên gửi lại sau khi mặc định đổi được chụp theo mặc định mới |
| 7 | Đặt tên Truyện trống rồi đổi mặc định, Tạo Truyện | Truyện mới; Truyện đã đặt tên giữ bản chụp |
| 8 | Lỗi giữa lúc chụp lại (điểm ngắt) | bản chụp cũ còn nguyên |
| 9 | Sao lưu **chọn đích** rồi phục hồi, sau khi chụp lại (sao lưu tự động bỏ qua Truyện trống) | cấu hình như trước khi sao lưu |
| 10 | Truyện chưa có chữ, chỉ tắt một tính năng; sao lưu tự động rồi phục hồi | Truyện có trong bản sao lưu, giữ cấu hình |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/configuration/` (`received.rs`, `scope.rs`, `mod.rs` để xuất hàm chụp lại) và bộ thử; bộ thử ở `crates/lilikan-core/src/foundation/n1_vault/backup/tests/` (chỉ thêm ca, không sửa `candidates.rs`); `crates/lilikan-core/src/foundation/n2_library/` (`empty_items.rs`, `story.rs`) và bộ thử (ngoài làn C, phiếu cho phép); 17 §6.10: hai câu ở Hợp đồng. Không migration, không lệnh mới.

[P-C25](P-C25-doi-cong-cu-xem-truoc-hoan-tac.md) cũng sửa `configuration/`; bên gộp sau lấy `main`.

## Hợp đồng

- Hàm chụp hiện bỏ qua khi đã có bản chụp. Thêm đường chụp lại riêng cho Truyện vừa được xác định là trống, không nới hàm cũ, để đường tạo và đường gửi lại không đổi.
- `has_story_overrides` xét đủ nhóm ở Bất biến 2. Hai chỗ đang gọi: `n2_library/empty_items.rs` và `n1_vault/backup/candidates.rs`, cả hai đều theo nghĩa mới.
- 17 §6.10 sửa: Truyện «trống» gồm cả điều kiện chưa chỉnh công cụ; mở lại Truyện thì được chụp lại mặc định, là ngoại lệ duy nhất của «không ghi dòng mới».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- Ngoài miền: Truyện đã có nội dung theo mặc định mới; Quyển, bản thảo trống.

## Tiến độ

- [x] Kế hoạch: bất biến → ca đỏ, danh sách chỗ gọi `has_story_overrides`
- [ ] Ca đỏ theo Bảng ca
- [ ] Phép kiểm trống, chụp lại, 17 §6.10
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười ca của Bảng ca đạt; ca 1, 2, 3, 10 đỏ trước khi sửa.
- [ ] Bộ thử của P-A29, P-C24 đạt; ca nào phải đổi kỳ vọng thì liệt kê ở PR kèm lý do.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hỏi tác giả có muốn đổi cấu hình Truyện cũ không; màn Bộ công cụ.

## Bàn giao
