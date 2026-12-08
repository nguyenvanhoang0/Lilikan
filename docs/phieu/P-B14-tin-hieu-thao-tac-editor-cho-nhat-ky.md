# P-B14 · Tín hiệu thao tác editor cho nhật ký

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B12](P-B12-noi-bo-ghi-phien-va-trang-thai-khung.md) · **Mở khóa** —

## Mục tiêu

Nhật ký (17 §6.6) xác định phiên viết, đo viết tích cực, cụm gõ và số đếm từ **từng thao tác đã chốt** của editor, không suy từ sự kiện lưu. Tách từ P-B12 ngày 07/12 sau duyệt vòng 1 PR #86: C1 (gõ nhiều lần trong một nhịp lưu thì 0 quãng) và câu hỏi B12-Q2/Q3 (số đếm, phạm vi khi chưa có bộ đếm); phiên viết thêm vào sau duyệt vòng 2 (B12-Q7), vì N6 gắn việc mở phiên viết với ghi dòng đếm. Hợp đồng chốt 08/12.

## Đọc

- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2, khối "Dấu thao tác cho nhật ký"; `lenh_nen_v0.toml` mục `cfg_activity_mark`
- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.6, khối "Dấu thao tác và quy tắc đếm bản 1" (bất biến 1–7) và các quyết định 05/12; §5.2 bất biến kết phiên 2, 6
- `danh_muc_ma.toml` `[n6.journal] txn_kind`; `tham_so_mac_dinh.toml` `[phien]`
- P-B12 Bàn giao (bộ ghi ở adapter, lọc `op_id`), P-C03 Bàn giao (`record_edit`, C03-6)
- Mã: `session_recorder` (N6), `src-tauri/src/journal.rs`, `src-tauri/src/editor.rs`, `app/src/lib/workspace/` (vòng lưu, phiên viết), editor Tiptap (P-B04)

## Quyết định 08/12 sau duyệt vòng 1 (PR #93)

- **C1:** phân loại theo siêu dữ liệu giao dịch (17 §6.6 bất biến 2), không so chuỗi.
- **C2:** `age_ms` tính tại từng lượt gọi IPC; gửi lại cùng `op_id` chỉ khác `age_ms` (Hợp đồng §2).
- **C3:** adapter nhớ mọi `op_id` của `cfg_activity_mark` trong lần mở kho.
- **C4, C5, B14-Q1:** cửa sổ `[phien] cua_so_sap_xep` (30 giây) cho dấu, hoạt động, tick; tín hiệu vòng đời đi thẳng; kẹp theo đơn điệu, `clock_changed` đặt lại sàn UTC (bất biến 8).
- **B14-Q2:** đích lô từ `revision_id`. **Q3:** nhận U+2019; thêm ca `l’eau` (1/0). **Q4:** Enter là `typing`, dấu phân cảnh và đổi kiểu khối bằng lệnh không cho dấu. **Q5:** trong cổng đóng gửi dấu một lượt, chờ tối đa `cho_ket_qua_toi_da`, hết hạn bỏ (17 §5.2 bất biến 5).
- Vòng 2 xét C1–C5 và ca cho từng câu trả lời; làm luôn hai mục Nên sửa (ca kết hợp hai lượt lưu, IPC chậm, chuyển Doc; câu "25 giây" ở Bàn giao).

## Quyết định 08/12 sau duyệt vòng 2 (PR #93)

- **C4b, R2-01:** ranh giới là mục của dòng sắp xếp tại mốc đơn điệu của tick phát hiện; dấu xếp theo mốc của chính nó; mọi ranh giới đặt lại sàn UTC, lý do chốt tách khỏi đổi miền UTC (17 §6.6 bất biến 8, làm rõ (a), (b)).
- **B14-Q6:** chỉ mở/đóng kho đi thẳng; thiết lập ghi đổi khi chuyển Doc vào dòng sắp xếp (làm rõ (c)).
- **B14-Q7:** giữ việc adapter ghi nhận revision mở và lưu cho v0; API đọc đích revision chỉ làm khi có đường tạo revision khác cần gửi dấu.
- **Hoàn tác cấu trúc:** hoàn tác/làm lại chỉ gỡ hay chèn dấu phân cảnh, đổi kiểu khối thì không cho dấu (bất biến 9).
- **Vòng 3 là vòng cuối trước Dừng vá**, chỉ xét C4b, R2-01 và ca cho Q6, bất biến 9. Làm luôn mục Nên sửa (gửi lại cùng mã khi đồng hồ đã tiến: chỉ `age_ms` tăng).

## Quyết định 08/12 sau duyệt vòng 3 (PR #93, Dừng vá)

- C4b, R2-01 đã sửa. R3-01 (đổi múi giờ giữa lượt lưu) là vòng thứ ba lộ thêm một kiểu đổi đồng hồ; hướng: thiết kế lại phần quy mốc theo **miền đồng hồ** (17 §6.6 bất biến 10): mốc neo `(đơn điệu, UTC, độ lệch)` mở tại tick phát hiện thay đổi; dấu lấy giờ lịch từ mốc neo của nó; mỗi mốc neo là một ranh giới.
- **Vòng 4** chỉ xét bất biến 10 và bảng ca chung (10 ô); các ca đã đạt giữ làm hồi quy. Còn Chặn trong phần quy mốc thì chủ dự án thu hẹp miền (K1) theo đúng kiểu đổi đồng hồ còn lỗi và gộp.

## Phạm vi sửa

- `crates/lilikan-core/src/foundation/n6_framework/session_recorder/` (chỉ thêm kiểu `CfgActivityMarkReq`, `CfgActivityMarkRes`, dấu và ánh xạ `txn_kind`; không đổi quy tắc ghi)
- `src-tauri/src/` (lệnh `cfg_activity_mark`, quy đổi mốc, chống trùng `op_id`)
- `app/src/lib/editor/`, `app/src/lib/workspace/`, `app/tests/`, kiểu TS sinh lại
- Bộ đếm tiếng ở `app/src/lib/editor/` (TypeScript) kèm tệp ca mẫu `app/src/lib/editor/word-count-cases.json`

## Tiến độ

- [x] Viết ca trước: bảng ca đếm tiếng (mục Nghiệm thu) và ca C1 của duyệt #86, đỏ với mã hiện có
- [x] Bộ đếm tiếng theo 17 §6.6 bất biến 3–4
- [ ] Editor sinh một dấu cho mỗi giao dịch đã chốt sau IME, phân loại theo bất biến 2
- [ ] Vòng lưu gom dấu theo lượt lưu, gửi `cfg_activity_mark` sau khi lượt lưu thành công; bỏ dấu khi tác giả bỏ phần chưa lưu
- [x] Lệnh `cfg_activity_mark` ở adapter: quy mốc theo `age_ms`, kẹp thứ tự, chống trùng `op_id`, gọi `record_edit`

## Nghiệm thu

- [ ] C1 của duyệt #86: gõ hai lượt trong một nhịp lưu ở mỗi Doc (M8 tắt) → mỗi Doc có quãng viết đúng `cap_thao_tac_tich_cuc`, có phiên viết
- [ ] Gõ năm phím cách nhau 1 giây rồi dừng → một cụm gõ; dừng 6 giây rồi gõ tiếp → cụm mới (`cum_go`)
- [ ] Dán và hoàn tác ghi dòng đếm với `txn_kind` đúng, không tạo cặp viết tích cực (17 §6.6: cặp bản 1 gồm gõ và xóa)
- [ ] Bảng ca đếm tiếng (tối thiểu): gõ "Xin" (1/0); gõ thêm "h" thành "Xinh" (0/0); gõ " chào" (1/0); xóa "chào" (0/1); dán "Hà Nội, 2026" (2/0, bỏ chuỗi số); gõ "anh-em" (2/0, tách gạch nối); "l'eau" (1/0); thay vùng chọn "mèo" bằng "chó" (0/0); NFD "Việt" cho cùng kết quả NFC; tiếng có chữ số "B52" (1/0)
- [ ] Lượt lưu lỗi rồi thành công ở lượt sau: dấu được gửi đúng một lần, kèm `revision_id` của lượt thành công; tác giả bỏ phần chưa lưu thì không gửi
- [ ] Gửi lại `cfg_activity_mark` cùng `op_id`: không tăng dòng đếm, không đổi quãng
- [ ] Gõ trong lúc IME đang soạn không sinh dấu; chốt IME sinh một dấu `typing`
- [ ] Không có dòng `act_counts` nào khi không có thao tác (không ghi giữ chỗ)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; mọi giao dịch Tiptap của P-B04; IPC chậm hoặc lỗi theo vòng lưu.
- Ngoài miền: đếm ký tự UAX #29 và từ ước tính (bản quy tắc sau); nguồn dán nội bộ/ngoài; văn bản trộn ngôn ngữ ngoài chữ Latinh có dấu.

## Không làm

Không đổi vòng đời phiên sử dụng, khoảng chưa đo, ranh giới đồng hồ (P-B12). Không đổi quy tắc ghi của N6, không thêm thiết lập phạm vi `all`.

## Bàn giao

(chưa có)
