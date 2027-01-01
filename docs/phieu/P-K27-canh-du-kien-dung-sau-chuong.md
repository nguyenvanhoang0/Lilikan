# P-K27 · Đặt một cảnh dự kiến vào giữa hai Chương đã viết

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, cảnh dự kiến.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 50 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). [Đối chiếu mục đích 1/1 3:13](https://github.com/nguyenvanhoang0/Lilikan/tree/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01).

- **Làn** D · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N10), Hợp đồng, UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K27`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 48–175 | 48–175 | 366 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 275–345 | 275–345 | 243 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 520–565 | 520–565 | 220 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 25–207 | 25–207 | 763 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/exchange/wire.rs` | dòng 70–135 | 70–135 | 141 |
| 6 | `app/src/lib/features/timeline/ScenePlaceDialog.svelte` | dòng 1–84 | 1–84 | 224 |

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
| 4 | Chương 12 vào Lưu trữ; lấy lại; xóa vĩnh viễn | cảnh về nhóm của Quyển như nay, dấu «đứng sau» giữ; hiện lại chỗ cũ; dấu mất |
| 5 | Quyển chứa Chương 12 bị xóa, Chương dời lên Truyện | vẫn sau Chương 12 |
| 6 | Chia Chương 12 | cảnh đứng sau **Chương sau** của lượt chia; Hoàn tác trả lại |
| 7 | Cảnh bắt đầu được viết | vào đúng chỗ trong bài như nay; dấu «đứng sau» bỏ trong cùng giao dịch |
| 8 | Chọn Chương của Truyện khác, Chương ở Lưu trữ | `input.invalid` |
| 9 | Kéo cảnh về đầu nhóm Quyển, về «Chưa phân bổ» | bỏ dấu |
| 10 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; gói cũ; gói chỉ có cảnh mà không có Chương 12 | đủ; trống; trống kèm ghi nhận như Quyển ngoài gói |
| 11 | Timeline tắt | không hiện, dữ liệu giữ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` gồm `exchange/`, và bộ thử; **một** migration ở `docs/phat-trien/sqlite/workspace/m04_tl/`; `src-tauri/src/timeline.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `tl_scene_create`, `tl_scene_move`, lệnh đọc Timeline; phiếu cho phép); `app/src/lib/features/timeline/` (cả `vi.json`), `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Cột `after_chapter_id` ở `tl_scenes`, trống được. `volume_id` vẫn ghi theo Quyển của Chương **lúc đặt**, để ca 4 có chỗ lùi về; lúc đọc thì theo Quyển hiện tại của Chương.
- `ScenePosition` thêm `after_chapter_id`; gửi cùng `volume_id` khác Quyển của Chương là `input.invalid`.
- Bản đọc trả các cảnh này ở Chương (`planned_after`), không lặp ở nhóm của Quyển.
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
