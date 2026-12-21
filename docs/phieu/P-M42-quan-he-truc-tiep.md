# P-M42 · Quan hệ: quan hệ trực tiếp, thái độ hai nửa cạnh và khoảng tồn tại

- **Tạo lúc** 2026-12-20 22:30 (UTC+07:00)
- **Ảnh hưởng đến** các phiếu sau của 8A (gỡ quan hệ, gia phả và nơi chốn, cấp bậc, hợp đồng đọc Quan hệ, codec `m03_rel`), bước 9 (quan hệ có hiệu lực theo mốc), [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), 09 M3 §2 (câu khoảng tồn tại sửa 20/12).
- **Bản sửa của** Không có. Phiếu 8A-1 của Kế hoạch đợt 4, viết 20/12 sau khi chủ dự án chốt Q2 (22:03): `rel_spans` là khoảng tồn tại của quan hệ, giá trị đổi theo mốc chỉ ở M7; thống nhất tên chế độ `world` (đổi `calendar` của `rel_spans`).

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M03](P-M03-ho-17-khac-cho-loai-quan-he.md), [P-M19](P-M19-hop-dong-doc-wiki-v1-that.md) đã gộp); **Mở khóa** 8A-2 đến 8A-6, 9-5 (Kế hoạch đợt 4)

## Mục lục đọc

**6 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M42`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | M3. Quan hệ và thế giới | 785–819 | 847 |
| 2 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 1–77 | 1–77 | 606 |
| 3 | `docs/phat-trien/sqlite/workspace/m03_rel/0002_ho_17_khac.sql` | toàn tệp | 1–9 | 78 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/mod.rs` | dòng 1–70 | 1–70 | 203 |
| 5 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 150–183 | 150–183 | 207 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 10–25 | 10–25 | 80 |

## Mục tiêu

Truyện A có loại «Thầy của» (nghịch «Trò của», có hướng, không vòng) và «Thái độ» (nửa cạnh). Tác giả thêm «Lão Lục là thầy của Hạnh» tồn tại từ Chương 3 đến khi Chương 40 kết thúc, thêm «Hạnh với Lão Lục: kính trọng» và «Lão Lục với Hạnh: nghi ngờ» (hai nửa cạnh khác nhau). Mở hồ sơ Hạnh: thấy «Trò của Lão Lục» (tên nghịch) và hai thái độ. Thêm «Hạnh là thầy của Lão Lục» khi đã có chiều ngược: bị chặn vì loại không vòng. Kho có khoảng `calendar` cũ: sau migration đọc ra `world`, giá trị giữ nguyên.

## Bất biến

1. **Quan hệ là đối tượng.** ID quan hệ là `op_id`; dòng `objects` loại `rel_relation` (chủ `m03_rel`, phạm vi là Truyện) và hàng `rel_relations` trong cùng giao dịch. Hai đầu là hồ sơ đọc được qua `wiki.v1.profile_get` trong phạm vi Truyện, lưu ID hiện hành sau `resolve`; loại hồ sơ hai đầu khớp `from_types`, `to_types` của loại (mảng rỗng là mọi loại).
2. **Tính chất của loại** (chỉ đọc cờ của `rel_types`, không suy ra): tự trỏ chính mình bị từ chối; `directed = 0` coi A–B và B–A là một quan hệ (thêm chiều kia trả quan hệ đã có); `max_count` giới hạn số quan hệ cùng loại từ một nguồn; `acyclic` chặn tạo vòng (kể cả qua nhiều bước) trong cùng ngữ cảnh. Vi phạm: `input.invalid` với lý do theo cờ. Chỉ báo lỗi chắc chắn sai (09 M3 §2).
3. **Nửa cạnh.** Loại `half_edge = 1`: A→B và B→A là hai quan hệ độc lập, mỗi chiều tối đa một quan hệ cùng loại; sửa một chiều không đổi chiều kia.
4. **Khoảng tồn tại** (`rel_spans`, Q2): mỗi quan hệ có không hoặc nhiều khoảng, biên theo `chapter`, `scene`, `world`, `unknown`, `ongoing`; `[bắt đầu, kết thúc)`. Biên Chương phải thuộc Truyện, cảnh là `tl_scene` cùng phạm vi (qua sổ N1); `world` chỉ nhận khi `tl.world` bật. Không có khoảng nghĩa là tồn tại suốt truyện. Không ghi giá trị theo mốc (M7).
5. **Migration `m03_rel/0003`** đổi chế độ `calendar` thành `world` ở `rel_spans` (dựng lại bảng vì CHECK có tập giá trị), giữ mọi hàng, khóa ngoại và chỉ mục; không sửa migration cũ.
6. **Đọc theo hồ sơ.** Danh sách quan hệ của một hồ sơ gồm cả chiều vào (hiện tên nghịch `inverse_name` của loại; thiếu thì tên loại) và chiều ra, kèm khoảng tồn tại; quan hệ Lưu trữ không vào danh sách mặc định.
7. **Lưu trữ qua N1**; xóa hẳn và gỡ có xem trước (QH-01) thuộc phiếu sau.
8. **Tính năng.** Ghi kiểm `wiki.prof` và `wiki.rel` ở Truyện (`module.off`); đọc không chặn.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | đủ như Mục tiêu |
| 2 | Quan hệ tự trỏ | `input.invalid` |
| 3 | Đầu nguồn sai loại hồ sơ theo `from_types` | `input.invalid` (`source_id`) |
| 4 | Loại không hướng, thêm B–A khi đã có A–B | trả quan hệ đã có, không thêm hàng |
| 5 | `max_count = 1`, thêm quan hệ thứ hai cùng loại từ A | `input.invalid` |
| 6 | Vòng ba bước A→B→C→A với loại `acyclic` | `input.invalid` |
| 7 | Hai nửa cạnh khác giá trị, sửa một chiều | chiều kia không đổi |
| 8 | Khoảng biên `world` khi `tl.world` tắt | `input.invalid` |
| 9 | Khoảng biên Chương của Truyện khác | `input.invalid` |
| 10 | Đầu là hồ sơ đã gộp | lưu ID hồ sơ đích |
| 11 | Migration trên kho có khoảng `calendar` | đọc ra `world`, giá trị và khóa ngoại giữ |
| 12 | `wiki.rel` tắt | ghi trả `module.off`, đọc vẫn chạy |
| 13 | Gửi lại tạo quan hệ cùng `op_id` | một quan hệ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` (tệp mới cho quan hệ, khoảng tồn tại, kiểm tính chất, bộ thử) và migration `docs/phat-trien/sqlite/workspace/m03_rel/0003_*.sql`, kèm mục sổ chủ và số kỳ vọng Workspace (không ghi số tuyệt đối). Đọc hồ sơ, cảnh chỉ qua `crate::contracts` và sổ N1. Không lệnh Tauri.

## Hợp đồng

- Ca dùng (tên người làm đặt): tạo quan hệ, sửa (biến thể, ghi chú phạm vi, quan trọng), thêm, sửa, bỏ khoảng tồn tại, Lưu trữ và khôi phục, đọc một quan hệ, danh sách quan hệ của hồ sơ.
- Cờ `secret`, `is_real`, `proposition_id` giữ giá trị mặc định ở phiếu này (lớp ai biết thuộc M7, M6).
- Mã lý do lỗi mới (vòng, vượt số lượng) TL thêm vào `loi.toml` khi kế hoạch cần.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện vài nghìn quan hệ.
- Ngoài miền: quan hệ suy ra (vai vế, cấp trên, cai quản lan xuống), gia phả và xưng hô, cấp bậc, cây kỹ năng, nơi chốn, góc nhìn nhân vật, giá trị theo mốc.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Migration, quan hệ, khoảng tồn tại, kiểm tính chất
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười ba ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Gỡ quan hệ có xem trước, xóa loại (8A-2); gia phả, nơi chốn (8A-3); cấp bậc, kỹ năng (8A-4); hợp đồng đọc (8A-5); codec, lệnh Tauri, giao diện.

## Bàn giao
