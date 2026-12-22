# P-M42 · Quan hệ: quan hệ trực tiếp, thái độ hai nửa cạnh và khoảng tồn tại

- **Tạo lúc** 2026-12-20 22:30 (UTC+07:00)
- **Ảnh hưởng đến** các phiếu sau của 8A (gỡ quan hệ, gia phả và nơi chốn, cấp bậc, hợp đồng đọc Quan hệ, codec `m03_rel`), bước 9 (quan hệ có hiệu lực theo mốc), [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), 09 M3 §2 (câu khoảng tồn tại sửa 20/12).
- **Bản sửa của** Không có. Sửa 21/12 theo báo cáo định kì 23:30 và 05:30: `max_side`, tối đa và vòng theo khoảng tồn tại, mỗi thái độ là một loại, mở rộng tạo loại và gieo loại mẫu, biên cuối Chương, đổi `calendar` ở cả bốn bảng. Phiếu 8A-1 của Kế hoạch đợt 4, viết 20/12 sau khi chủ dự án chốt Q2 (22:03): `rel_spans` là khoảng tồn tại của quan hệ, giá trị đổi theo mốc chỉ ở M7; thống nhất tên chế độ `world` (đổi `calendar` của `rel_spans`). Sửa 21/12 theo mô phỏng (nhóm 3): kiểm phạm vi hồ sơ qua `objects` trước `wiki.v1.profile_get`. Sửa 21/12 theo mô phỏng #499 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo báo cáo định kì 08:30: `builtin_code`, gieo ở lần ghi đầu, `max_side` của từng loại mẫu, không gieo «đã học».

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** L · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M03](P-M03-ho-17-khac-cho-loai-quan-he.md), [P-M19](P-M19-hop-dong-doc-wiki-v1-that.md) đã gộp); **Mở khóa** 8A-2 đến 8A-6, 9-5 (Kế hoạch đợt 4)

## Mục lục đọc

**7 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M42`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | M3. Quan hệ và thế giới | 785–819 | 969 |
| 2 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 1–77 | 1–77 | 606 |
| 3 | `docs/phat-trien/sqlite/workspace/m03_rel/0002_ho_17_khac.sql` | toàn tệp | 1–9 | 78 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/mod.rs` | dòng 1–70 | 1–70 | 203 |
| 5 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 150–183 | 150–183 | 207 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 10–25 | 10–25 | 80 |
| 7 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 4.3. Loại quan hệ mẫu và tính chất | 230–257 | 564 |

## Mục tiêu

Truyện A bật Quan hệ thì có sẵn bộ loại mẫu của đặc tả 30/11 §4.3. Tác giả thêm «Lão Lục là sư phụ của Hạnh» (loại mẫu «sư phụ của · đệ tử của»: có hướng, tối đa 1 tính ở đầu đích, không vòng) tồn tại từ Chương 3 đến hết Chương 40, rồi thêm «Lão Lục là sư phụ của Minh»: đạt, vì mỗi đệ tử chỉ có một sư phụ. Thêm «Hạnh kính trọng Lão Lục» và «Lão Lục nghi ngờ Hạnh»: hai loại thái độ của họ 7, mỗi loại một nửa cạnh. Mở hồ sơ Hạnh: thấy «Đệ tử của Lão Lục» (tên nghịch) và hai thái độ. Thêm «Hạnh là sư phụ của Lão Lục»: bị chặn vì loại không vòng. Kho có khoảng `calendar` cũ: sau migration đọc ra `world`, giá trị giữ nguyên.

## Bất biến

1. **Quan hệ là đối tượng.** ID quan hệ là `op_id`; dòng `objects` loại `rel_relation` (chủ `m03_rel`, phạm vi là Truyện) và hàng `rel_relations` trong cùng giao dịch. Hai đầu là hồ sơ đọc được qua `wiki.v1.profile_get` trong phạm vi Truyện, lưu ID hiện hành sau `resolve`; loại hồ sơ hai đầu khớp `from_types`, `to_types` của loại (mảng rỗng là mọi loại). **Kiểm phạm vi hồ sơ** (sửa 21/12, mô phỏng #496, #499, #501): `wiki.v1` không trả phạm vi của hồ sơ, và `profile_get` trả `contract.provider_off` khi phạm vi chủ của hồ sơ tắt Wiki. Vì vậy, trước khi gọi `profile_get`, tra bảng `objects` của N1 trong giao dịch (khuôn `m02_wiki/mod.rs` dòng 58–68): hồ sơ phải có `owner_scope_id` là Truyện của ngữ cảnh, `presence = 'present'` và không Lưu trữ khi thêm mới; sai thì `input.invalid` với trường tương ứng. Hồ sơ Dùng chung của Thư viện chưa nhận ở phiếu này (chờ quy tắc sau P-M27).
2. **Tính chất của loại** (chỉ đọc cờ của `rel_types`, không suy ra): tự trỏ chính mình bị từ chối; `directed = 0` coi A–B và B–A là một quan hệ (thêm chiều kia trả quan hệ đã có); `max_count` đếm số quan hệ cùng loại ở đầu `max_side` (`source`: một nguồn tối đa n đích; `target`: một đích tối đa n nguồn; loại không hướng đếm ở mỗi đầu); `acyclic` chặn tạo vòng (kể cả qua nhiều bước) trong cùng ngữ cảnh. Vi phạm: `input.invalid` với lý do theo cờ. Chỉ báo lỗi chắc chắn sai (09 M3 §2).
3. **Tối đa và vòng tính theo khoảng tồn tại.** Hai quan hệ chỉ cùng tính khi khoảng tồn tại của chúng **chắc chắn chồng nhau**. Quan hệ không có khoảng chồng với mọi quan hệ. So được khi hai biên cùng chế độ `chapter` (theo thứ tự Chương của N2) hoặc cùng `world`; `ongoing` là không có biên cuối. Biên `unknown`, biên cảnh hoặc hai chế độ khác nhau thì coi là không chắc chồng, không chặn. Tạo quan hệ nhận kèm các khoảng trong cùng yêu cầu và kiểm một lần; thêm, sửa hay bỏ khoảng cũng kiểm lại.
4. **Nửa cạnh.** Loại `half_edge = 1`: A→B và B→A là hai quan hệ độc lập, mỗi chiều tối đa một quan hệ cùng loại; sửa một chiều không đổi chiều kia. Mỗi thái độ là một loại riêng của họ 7 (đặc tả 30/11 §4.1, §4.3), nên «vừa thích vừa hận» là hai quan hệ của hai loại. Không lưu thái độ ở `variant`.
5. **Khoảng tồn tại** (`rel_spans`, Q2): mỗi quan hệ có không hoặc nhiều khoảng, biên theo `chapter`, `scene`, `world`, `unknown`, `ongoing`. Biên đầu `chapter`, `scene` là đầu Chương, cảnh đó; biên cuối `chapter`, `scene` là **hết** Chương, cảnh đó (khoảng gồm cả Chương cuối). Khi tạo hay thay tập khoảng, nếu N2 biết cả hai vị trí trong ngữ cảnh hiện tại, từ chối Chương đầu sau Chương cuối bằng `input.invalid` (trường `spans`, lý do `invalid`), không đổi kho. Hai vị trí bằng nhau là trọn một Chương. Thiếu vị trí thì không kết luận đảo. Chương đổi thứ tự về sau thuộc luồng sắp lại Chương (TL sau vòng 1). Biên Chương phải thuộc Truyện, cảnh là `tl_scene` cùng phạm vi (qua sổ N1); `world` chỉ nhận khi `tl.world` bật. Không có khoảng nghĩa là tồn tại suốt truyện. Không ghi giá trị theo mốc (M7).
6. **Loại quan hệ.** `CreateRelationType` nhận thêm `inverse_name`, `directed`, `max_count`, `max_side`, `variants`, `important`. Loại có hướng có `max_count` thì phải có `max_side` (thiếu: `input.invalid`). **Gieo loại mẫu:** ca dùng gieo các loại ở bảng 30/11 §4.3 cho một Truyện (`builtin = 1`; dấu «;» tách loại, dấu «·» tách tên nghịch; mỗi thái độ của họ 7 là một loại `half_edge = 1`), **trừ «đã học»** (ghi ở cây kỹ năng `rel_skill_learned`, 8A-4). Theo TL 22/12, hoãn «là điều kiện của · cần» và «giữ chức» tới khi Wiki có nhãn Kỹ năng và Chức vụ. «bảo hộ» nối hai Nhân vật. «sở hữu» và «đang giữ» có đích Vật phẩm, mặc định không quan trọng. Mỗi loại mẫu có `builtin_code` cố định trong mã M3; gieo chỉ thêm mã chưa có ở Truyện, loại mẫu đã đổi tên hay đã Lưu trữ vẫn tính là có; Truyện đã có loại tự đặt cùng tên thì không gieo loại đó. Gieo chạy ở **lần ghi đầu tiên** vào mục Quan hệ của Truyện (tạo loại, tạo quan hệ), không chạy khi đọc. **`max_side` của loại mẫu:** cha/mẹ của, sư phụ của, chỉ huy trực tiếp, cai quản, sở hữu, đang giữ: `target`; nằm trong, đặt tại, đang ở: `source`; vợ chồng không hướng, đếm ở mỗi đầu (sửa 21/12, báo cáo định kì 08:30).
7. **Migration `m03_rel/0003`**: thêm cột `max_side TEXT CHECK (max_side IN ('source', 'target'))` và cột `builtin_code TEXT` vào `rel_types`, kèm chỉ mục duy nhất `(scope_id, builtin_code) WHERE builtin_code IS NOT NULL`; đổi chế độ `calendar` thành `world` ở `rel_spans`, `rel_rank_holdings`, `rel_skill_learned`, `rel_goals` (dựng lại bảng vì CHECK có tập giá trị; ba bảng sau chưa có dữ liệu nhưng vẫn giữ hàng). Giữ mọi hàng, khóa ngoại và chỉ mục; không sửa migration cũ.
8. **Đọc theo hồ sơ.** Danh sách quan hệ của một hồ sơ gồm cả chiều vào (hiện tên nghịch `inverse_name` của loại; thiếu thì tên loại) và chiều ra, kèm khoảng tồn tại; quan hệ Lưu trữ không vào danh sách mặc định.
9. **Lưu trữ qua N1**; xóa hẳn và gỡ có xem trước (QH-01) thuộc phiếu sau.
10. **Tính năng.** Ghi kiểm `wiki.prof` và `wiki.rel` ở Truyện (`module.off`); đọc không chặn.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | đủ như Mục tiêu |
| 2 | Quan hệ tự trỏ | `input.invalid` |
| 3 | Đầu nguồn sai loại hồ sơ theo `from_types` | `input.invalid` (`source_id`) |
| 4 | Loại không hướng, thêm B–A khi đã có A–B | trả quan hệ đã có, không thêm hàng |
| 5 | «nằm trong» (tối đa 1, `max_side = source`): thêm nơi chứa thứ hai cho cùng một nơi | `input.invalid` |
| 6 | «sư phụ của» (tối đa 1, `max_side = target`): Lão Lục nhận hai đệ tử; Hạnh có sư phụ thứ hai | lần đầu đạt; lần sau `input.invalid` |
| 7 | «vợ chồng» (không hướng, tối đa 1): A–B Chương 1–10, thêm A–C từ Chương 20; thêm A–D từ Chương 5 | A–C đạt; A–D `input.invalid` |
| 8 | Biên cuối Chương: «sư phụ của» Lão Lục–Hạnh Chương 3–40, thêm sư phụ khác cho Hạnh từ Chương 40 rồi từ Chương 41. Tạo và thay khoảng 40→3, 3→3 | từ Chương 40 `input.invalid`; từ Chương 41 đạt. 40→3 bị từ chối nếu biết cả hai vị trí, kho giữ nguyên. 3→3 đạt và tính giao ở Chương 3 |
| 9 | Biên `unknown`: quan hệ cũ có biên cuối `unknown`, thêm quan hệ thứ hai cùng loại | đạt (không chắc chồng) |
| 10 | Vòng ba bước A→B→C→A với loại `acyclic` | `input.invalid` |
| 11 | Hạnh vừa thích vừa hận Minh; sửa ghi chú «thích» | hai quan hệ của hai loại; «hận» và chiều Minh→Hạnh không đổi |
| 12 | Khoảng biên `world` khi `tl.world` tắt | `input.invalid` |
| 13 | Khoảng biên Chương của Truyện khác | `input.invalid` |
| 14 | Đầu là hồ sơ đã gộp | lưu ID hồ sơ đích |
| 15 | Migration trên kho có khoảng `calendar` ở `rel_spans` và một hàng `calendar` ở `rel_goals` | đọc ra `world`, giá trị và khóa ngoại giữ; `rel_types.max_side` có, trống ở loại cũ |
| 16 | Gieo loại mẫu cho Truyện mới, gọi lại lần hai | đủ loại của bảng 30/11 §4.3 trừ «đã học» và hai mẫu hoãn «là điều kiện của · cần», «giữ chức» (TL 22/12). Cả hai lần «sở hữu» và «đang giữ» có `important = 0`, `max_count = 1`, `max_side = target`. Các mẫu có `builtin = 1`, `max_side` đúng danh sách ở Bất biến 6; lần hai không thêm loại |
| 17 | Tạo loại tự đặt có hướng, `max_count = 2`, thiếu `max_side`; rồi có `max_side`, `inverse_name`, `variants` | lần đầu `input.invalid`; lần sau đọc lại đủ cờ |
| 18 | `wiki.rel` tắt | ghi trả `module.off`, đọc vẫn chạy |
| 19 | Gửi lại tạo quan hệ cùng `op_id` | một quan hệ |
| 20 | Đổi tên «sư phụ của» rồi tạo quan hệ; Truyện có sẵn loại tự đặt «kính trọng» rồi gieo | không có loại mới «sư phụ của»; không gieo thêm «kính trọng» |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` (mở rộng `CreateRelationType`, gieo loại mẫu, tệp mới cho quan hệ, khoảng tồn tại, kiểm tính chất, bộ thử) và migration `docs/phat-trien/sqlite/workspace/m03_rel/0003_*.sql`, kèm mục sổ chủ sinh bằng `kiem_tra.py --tao-so` (bộ thử Workspace ở `storage/tests.rs` đọc số bảng, số migration tự động; cập nhật bộ thử migration cũ `m03_rel/tests/migration.rs` đang ghim mốc 2 và chế độ `calendar`). Đọc hồ sơ, cảnh chỉ qua `crate::contracts` và sổ N1. Không lệnh Tauri.

## Hợp đồng

- Ca dùng (tên người làm đặt): gieo loại mẫu, tạo quan hệ (kèm khoảng), sửa (biến thể, ghi chú phạm vi, quan trọng), thêm, sửa, bỏ khoảng tồn tại, Lưu trữ và khôi phục, đọc một quan hệ, danh sách quan hệ của hồ sơ.
- Cờ `secret`, `is_real`, `proposition_id` giữ giá trị mặc định ở phiếu này (lớp ai biết thuộc M7, M6).
- Mã lý do lỗi mới (vòng, vượt số lượng) TL thêm vào `loi.toml` khi kế hoạch cần.

**Chốt 21/12** (mô phỏng #499, chủ dự án đồng ý 09:03):

- Quan hệ đã Lưu trữ không tính vào tối đa và không vào đồ thị kiểm vòng.
- Loại vừa `directed = 0` vừa `half_edge = 1`: tạo loại trả `input.invalid`.
- Gửi lại tạo quan hệ cùng `op_id` mà khác nội dung (đầu, loại, khoảng) trả `conflict.state`.
- Khoảng có cả hai biên `world` thì phải có `start_world_min < end_world_min`, sai trả `input.invalid`.
- Mã lý do lỗi (tự trỏ, vòng, vượt tối đa, sai loại hồ sơ, thiếu `tl.world`) do người làm liệt kê trong kế hoạch; TL thêm vào `loi.toml` trước khi viết mã.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện vài nghìn quan hệ.
- Ngoài miền: quan hệ suy ra (vai vế, cấp trên, cai quản lan xuống), gia phả và xưng hô, cấp bậc, cây kỹ năng, nơi chốn, góc nhìn nhân vật, giá trị theo mốc.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Migration, loại và loại mẫu, quan hệ, khoảng tồn tại, kiểm tính chất
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Hai mươi ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #535, Hà Đạt vòng 2, CI 5/5, gộp `77a3b47` 22/12).

## Không làm

Gỡ quan hệ có xem trước, xóa loại (8A-2); cờ `must_coexist`, `min_age_gap` (cần trạng thái sống và tuổi theo mốc, kiểm ở 9-2) và `transitive` (chỉ dùng cho quan hệ suy ra, 8A-3): phiếu này lưu nhưng không đọc ba cờ này; chuyển quan hệ khi gộp hồ sơ (8A-9); gia phả, nơi chốn (8A-3); cấp bậc, kỹ năng (8A-4); hợp đồng đọc (8A-5); codec, lệnh Tauri, giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bắt đầu, 5/5 mục tiếp tục, 6/6 mục sửa theo góp ý, 7/7 mục phiếu, 1/1 Rust và các quyết định trên PR #535. Đọc thêm mẫu PR, SO_HUU, danh mục nhãn và lỗi để đối chiếu phạm vi và mã. Tra DDL 0001 phần bậc, kỹ năng, mục tiêu, chỉ mục và DDL nền để dựng kho cũ. Tra thứ tự N2, kiểm tính năng M2, chữ ký N1, N6 và bộ thử M4 để dựng dữ liệu.
- **Đã xong** tạo loại, gieo mẫu, tạo và đọc quan hệ hai chiều, sửa, đổi khoảng, Lưu trữ và khôi phục. Điều kiện 1 đã kiểm giao chung, đếm ID riêng, Chương 40/41, biên chưa biết và bỏ khoảng cuối. Điều kiện 2 đã mở lại kho 0002 có hàng ở bốn bảng, so giá trị, khóa ngoại và chỉ mục sau 0003. Khôi phục kiểm trong giao dịch N1, ca từ chối so toàn bộ bảng gồm sự kiện và khoảng. Đã nối năm khóa từ #553 và kiểm mã, trường, lý do khi tạo, đổi khoảng và khôi phục.
- **Kiểm** 20 ca có lượt đỏ, dùng đầu nối thử khi thiếu ca dùng. Trên 5c65f8d1, `cargo test -p lilikan-core --lib m03_rel::tests::direct` đỏ 4 ca gồm gieo mẫu, Chương đảo khi tạo và thay khoảng, hai dấu của phút 0. Ca Chương đơn và thiếu vị trí xanh từ đầu. Sau sửa, `cargo test -p lilikan-core --lib m03_rel` đạt 42/42. Ca 16 so cả hai lần gieo. SQLite, hợp đồng, mọi tools/check_*.py và ba lệnh app đạt.
- **Còn mở** Theo dõi riêng hai job Rust của C1 trên PR. Hoãn «là điều kiện của · cần» và «giữ chức» theo TL 22/12. Thứ tự Chương đổi sau khi lưu thuộc luồng sắp lại Chương.
- **Tiêu hao** 4 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn.
