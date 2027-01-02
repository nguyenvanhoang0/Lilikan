# P-K27 · Đặt một cảnh dự kiến vào giữa hai Chương đã viết

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, cảnh dự kiến.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 50 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). [Đối chiếu mục đích 1/1 3:13](https://github.com/nguyenvanhoang0/Lilikan/tree/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01). TL sửa 1/1 theo mô phỏng [#1869](https://github.com/nguyenvanhoang0/Lilikan/pull/1869). TL sửa 1/1 theo mô phỏng [#1879](https://github.com/nguyenvanhoang0/Lilikan/pull/1879).

- **Làn** D · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N10), Hợp đồng, UI/UX · **Mô phỏng** #1879 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md); **Mở khóa** —

## Mục lục đọc

**13 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K27`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 48–175 | 48–175 | 366 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 275–345 | 275–345 | 243 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 25–207 | 25–207 | 763 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/exchange/wire.rs` | dòng 70–135 | 70–135 | 141 |
| 5 | `app/src/lib/features/timeline/ScenePlaceDialog.svelte` | dòng 1–84 | 1–84 | 224 |
| 6 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 228–247 | 228–247 | 73 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/volume_lifecycle.rs` | dòng 45–134 | 45–134 | 306 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/parts.rs` | dòng 199–263 | 199–263 | 201 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 395–422 | 395–422 | 73 |
| 10 | `app/src/lib/features/timeline/live.ts` | dòng 112–181 | 112–181 | 251 |
| 11 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 519–560 | 519–560 | 172 |
| 12 | `crates/lilikan-core/src/modules/m04_tl/commands/narrative_list.rs` | dòng 172–241 | 172–241 | 212 |
| 13 | `crates/lilikan-core/src/modules/m04_tl/chapter_scenes.rs` | dòng 239–258 | 239–258 | 62 |

## Mục tiêu

Truyện đã viết tới Chương 20. Tác giả định chèn cảnh «Hạnh gặp lại bà Tư» vào giữa Chương 12 và 13. Ở ⋯ của cảnh dự kiến chọn «Đứng sau Chương…», chọn Chương 12: Timeline hiện cảnh đó, nét dự kiến, ngay sau Chương 12. Nay cảnh dự kiến chỉ thuộc Quyển và luôn đứng sau Chương cuối của Quyển.

## Bất biến

1. Không bắt buộc. Để trống thì y như nay.
2. Cảnh dự kiến vẫn không thuộc thứ tự kể: không có chỉ số đơn vị kể, không vào Mệnh đề, Dữ kiện, giờ của cảnh kề.
3. Dời, gom, đổi số Chương thì cảnh đi theo Chương nó đứng sau, không phải ghi lại.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; Hoàn tác | như Mục tiêu; về chỗ cũ |
| 2 | Ba cảnh cùng đứng sau Chương 12; kéo đổi thứ tự | theo khóa dự kiến như nay, trong nhóm đó |
| 3 | Dời Chương 12 sang Quyển khác | cảnh hiện ở Quyển mới, sau Chương 12 |
| 4 | Chương 12 vào Lưu trữ; lấy lại; đã xóa hẳn | cảnh về nhóm của Quyển như nay, dấu «đứng sau» giữ; hiện lại chỗ cũ; như không có dấu |
| 5 | Quyển chứa Chương 12 bị xóa, Chương dời lên Truyện | vẫn sau Chương 12 |
| 6 | Chia Chương 12 | cảnh đứng sau **Chương sau** của lượt chia; Hoàn tác trả lại |
| 7 | Cảnh được gắn đoạn chữ đầu tiên | vào đúng chỗ trong bài như nay; dấu «đứng sau» bỏ trong cùng giao dịch. Gỡ gắn thì về nhóm Quyển như nay, không tự có lại dấu |
| 8 | Chọn Chương của Truyện khác, Chương ở Lưu trữ | `input.invalid` |
| 9 | Kéo cảnh về đầu nhóm Quyển, về «Chưa phân bổ» | bỏ dấu |
| 10 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; gói cũ; gói chỉ có cảnh mà không có Chương 12 | đủ; trống; trống, không thành việc, như Quyển ngoài gói nay |
| 11 | Timeline tắt | không hiện, dữ liệu giữ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` gồm `exchange/`, và bộ thử; **một** migration ở `docs/phat-trien/sqlite/workspace/m04_tl/`; `src-tauri/src/timeline.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `tl_scene_create`, `tl_scene_move`, lệnh đọc Timeline; phiếu cho phép); `app/src/lib/features/timeline/` (cả `vi.json`), `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Cột `after_chapter_id` ở `tl_scenes`, trống được. `volume_id` vẫn ghi theo Quyển của Chương **lúc đặt**, để ca 4 có chỗ lùi về; lúc đọc thì theo Quyển hiện tại của Chương. Xóa Quyển ghi ở `volume_id` mà Chương đã sang Quyển khác: cảnh nhận Quyển hiện tại của Chương, không rơi về Truyện; áp cho cả Lưu trữ lẫn Xóa Quyển, chỉ khi Chương đang dùng ở một Quyển đang dùng. Cảnh đó không nằm trong danh sách trả về khi Hoàn tác, và không làm Quyển cũ bị coi là còn mục (`holds_items`).
- `TlScenePosition` thêm `after_chapter_id` không bắt buộc (`#[serde(default)]`, `#[ts(optional)]`, để các mẫu và nơi gọi cũ còn chạy); vắng hay trống là **bỏ dấu**, nên màn luôn gửi kèm khi kéo trong nhóm đó. Gửi cùng `volume_id` khác Quyển của Chương là `input.invalid`.
- **Hai bản đọc** trả các cảnh này ở Chương (`planned_after`) và không lặp ở nhóm Quyển: `tl_view_get` và `tl_narrative_list` (màn thật của Truyện đọc bản thứ hai). `tl_chapter_scenes_get` của cột bên giữ như nay: nó dùng chung `read_planned`, nên lọc ở nơi gọi, không lọc trong hàm đó. Không đổi `timeline.v1`.
- `UPDATE` ở `scene.rs` nay bỏ qua khi Quyển và thứ tự không đổi: thêm điều kiện `after_chapter_id` khác.
- **Chương đã xóa hẳn:** chưa có lệnh xóa vĩnh viễn Chương và `archive::purge` không xóa `chapter_placements`, nên lúc đọc chỉ nhận Chương đang dùng; không dựa vào khóa ngoại.
- **Ca 7** nối vào `parts::append`, `parts::attach`. **Ca 10** dùng trường riêng `outside_after_chapter_id`: dùng `outside_chapter_id` thì cả bản ghi cảnh bị bỏ qua.
- Phần màn mới là thành phần riêng, không viết thêm vào `TimelineTab.svelte`.
- Ca 6 nối vào điểm nối của [P-A99](P-A99-chia-chuong-loi.md); phiếu đó chưa gộp thì để bên gộp sau nối.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** cảnh dự kiến xen giữa hai cảnh trong một Chương; Chương dự kiến.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4, 10 đỏ trước khi sửa. «Đứng sau Chương…» dùng được chỉ bằng bàn phím.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách cảnh đã viết đứng.

## Bàn giao

Điền trước khi mở PR.
