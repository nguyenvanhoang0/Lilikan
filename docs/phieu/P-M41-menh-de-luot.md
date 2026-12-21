# P-M41 · Mệnh đề: lượt theo cảnh hoặc Chương, loại lượt và người trong lượt

- **Tạo lúc** 2026-12-20 22:30 (UTC+07:00)
- **Ảnh hưởng đến** phiếu luật R01–R25 và điểm kết thúc (8C-3), lượt mất cảnh (8C-4), codec `m06_prop` (8C-6), [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), `danh_muc_ma.toml` mục `[m06.prop]` (thêm 20/12), 09 M6 (MD-02 phần dữ liệu), hợp đồng D-03.
- **Bản sửa của** Không có. Phiếu 8C-2 của Kế hoạch đợt 4, viết 20/12 sau khi chủ dự án chốt Q1 (22:03): `prop_turns` thiếu loại lượt, người nói, người nghe mà A8 cần; phiếu này thêm migration `m06_prop/0002` và chốt phần dữ liệu của D-03.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M40](P-M40-menh-de-tao-dap-an-nguoi-tham-gia.md) (cùng thư mục, bảng mệnh đề và đáp án), [P-M22](P-M22-hop-dong-doc-timeline-v1-that.md) (thứ tự kể của cảnh); **Mở khóa** 8C-3, 8C-4, 8C-6 (Kế hoạch đợt 4)

## Mục lục đọc

**6 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M41`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | M6. Mệnh đề | 987–1014 | 446 |
| 2 | `docs/thiet-ke/van-ban/A8-Menh-de.md` | dòng 1–41 | 1–41 | 421 |
| 3 | `docs/phat-trien/sqlite/workspace/m06_prop/0001_khoi_tao.sql` | dòng 47–78 | 47–78 | 178 |
| 4 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 334–341 | 334–341 | 85 |
| 5 | `docs/phieu/P-M40-menh-de-tao-dap-an-nguoi-tham-gia.md` | Bất biến | 27–37 | 303 |
| 6 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 140–165 | 140–165 | 169 |

## Mục tiêu

Mệnh đề «Ai làm vỡ chậu cây?» (Truyện A, bắt đầu ở cảnh 20.1) có ba lượt: cảnh 20.1 «Chứng kiến», người có mặt là Anh thợ; cảnh 20.3 «Nói», Anh thợ nói với Lan và Minh đáp án «Dũng», Lan Tin, Minh Nghi, kèm ngụ ý sang mệnh đề «Dũng có nói dối không?» đáp án «Có»; cảnh 22.2 «Bằng chứng» cho Ông lão. Đọc lượt của mệnh đề theo thứ tự kể; tắt lượt 20.3 rồi bật lại. Tắt Timeline ở Truyện A: ba lượt hiện theo Chương 20, 20, 22; bật lại về đúng cảnh.

## Bất biến

1. **Một lượt thuộc một mệnh đề, gắn một chỗ kể.** Lượt luôn có `chapter_id` (Chương chứa cảnh, để dùng khi Timeline tắt) và có `scene_id` khi gắn cảnh; cảnh phải là `tl_scene` cùng phạm vi, Chương của cảnh đọc qua `timeline.v1` (không import M4). Lượt không đứng trước điểm bắt đầu của mệnh đề theo thứ tự kể: `input.invalid`.
2. **Loại lượt và trường bắt buộc** theo `[m06.prop] turn_kind` và A8: `say`, `rebut`, `reveal`, `pretend` cần ít nhất một người `from`; mọi loại trừ `witness` cần ít nhất một người `to`; `witness` không có `to` thì nhận người có mặt ở cảnh (đọc qua `timeline.v1.presence` khi có, không thì để trống); mọi loại cần đáp án (đáp án của mệnh đề ở phiên bản hiện hành, hoặc dạng «Không phải X»); `say`, `rebut`, `reveal` cần phản ứng cho từng người `to` theo `[m06.prop] reaction`. Thiếu hoặc thừa: `input.invalid` theo trường.
3. **Ngụ ý (R16)** cho `say`, `rebut`, `evidence`: tùy chọn một mệnh đề khác của cùng ngữ cảnh và một đáp án của nó; không trỏ chính mệnh đề, không trỏ mệnh đề đã Lưu trữ.
4. **Người trong lượt là hồ sơ** đọc qua `wiki.v1.profile_get`, lưu ID hiện hành sau `resolve`; vai theo `[m06.prop] turn_role`.
5. **Thứ tự và bật tắt.** Lượt xếp theo thứ tự kể của chỗ gắn (`timeline.v1.narrative_units`, Timeline tắt thì theo Chương), rồi `sort` trong cùng chỗ. Tắt lượt chỉ đổi cờ (dùng `hidden` hiện có), không xóa người hay đáp án; bật lại như cũ.
6. **Timeline tắt rồi bật** không ghi gì vào lượt: đọc khi tắt dùng `chapter_id`, bật lại dùng `scene_id` như trước.
7. **Migration `m06_prop/0002`** chỉ thêm, không đổi nghĩa cột cũ; hàng lượt cũ (nếu có) nhận loại mặc định `say`. Người làm đề xuất DDL trong kế hoạch (bảng con người trong lượt khóa (`turn_id`, hồ sơ, vai) kèm phản ứng; cột loại lượt; đáp án nói ra kèm cờ «Không phải»; ngụ ý trỏ mệnh đề khác); TL duyệt trước khi viết mã. Không thêm `CHECK IN` cho ba tập mã ở danh mục.
8. **Tính năng và Lưu trữ** như P-M40: ghi kiểm `wiki.prof`, `wiki.prop` (`module.off`); mệnh đề Lưu trữ không nhận lượt mới (`conflict.state`).

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | ba lượt đúng loại, người, phản ứng, ngụ ý; đọc theo thứ tự kể |
| 2 | Lượt «Nói» không có người `from` | `input.invalid` (`from`) |
| 3 | Lượt «Nói» thiếu phản ứng của Minh | `input.invalid` (`reaction`) |
| 4 | Lượt «Chứng kiến» không chọn người, cảnh có hai người có mặt đã xác nhận | hai người `to` |
| 5 | Lượt ở cảnh đứng trước cảnh bắt đầu | `input.invalid` |
| 6 | Ngụ ý trỏ chính mệnh đề | `input.invalid` |
| 7 | Đáp án «Không phải Dũng» | lưu đáp án Dũng kèm cờ «Không phải» |
| 8 | Sửa đáp án «Dũng» (phiên bản 2) sau khi có lượt | lượt giữ phiên bản đã nói; đọc thấy phiên bản lượt dùng |
| 9 | Tắt rồi bật lượt 20.3 | người, đáp án, phản ứng giữ nguyên |
| 10 | Timeline tắt rồi bật | Chương khi tắt, đúng cảnh khi bật; không có ghi |
| 11 | Người `to` là hồ sơ đã gộp | lưu ID hồ sơ đích |
| 12 | Kho có hàng `prop_turns` trước migration | hàng còn, loại `say`, không mất cột cũ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` (tệp mới cho lượt, bộ thử) và migration `docs/phat-trien/sqlite/workspace/m06_prop/0002_*.sql`, kèm mục sổ chủ sinh bằng `kiem_tra.py --tao-so` và số kỳ vọng Workspace ở `foundation/n1_vault/storage/tests.rs` tăng đúng số bảng, số migration (không ghi số tuyệt đối). Đọc hồ sơ, cảnh chỉ qua `crate::contracts`. Không lệnh Tauri.

## Hợp đồng

- Tám loại lượt (A8 «Loại»): `witness` Chứng kiến, `say` Nói, `rebut` Phản bác, `reveal` Lộ dấu hiệu, `pretend` Giả vờ, `evidence` Bằng chứng, `propaganda` Tuyên truyền, `unmask` Lật vỏ. Nhãn chữ do giao diện lấy qua `t()`.
- Phiếu chỉ ghi và đọc dữ liệu lượt; không tính câu trả lời theo người, không gắn nói dối, tin sai, không điểm kết thúc (8C-3). Ràng buộc riêng của `propaganda` (nhóm tin cứng, R13) và `unmask` (vỏ nhiều tầng, R9) thuộc 8C-3; ở đây chỉ kiểm trường bắt buộc như `say` và `evidence`.
- Phần dữ liệu của D-03 (lượt, đáp án) chốt theo phiếu này; ghi vào Bàn giao để TL cập nhật Tổng hợp quyết định.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; mệnh đề vài chục lượt.
- Ngoài miền: luật R01–R25, bảng câu trả lời, mệnh đề lồng, lượng từ, đánh giá, vỏ nhiều tầng; lượt mất cảnh (8C-4); mẫu lượt (`prop_turn_templates`, Nâng cao).

## Tiến độ

- [ ] Kế hoạch kèm DDL đề xuất (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Migration, ghi và đọc lượt
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười hai ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Luật và điểm kết thúc (8C-3); lượt mất cảnh (8C-4); gộp hồ sơ (8C-5); codec, lệnh Tauri, giao diện.

## Bàn giao
