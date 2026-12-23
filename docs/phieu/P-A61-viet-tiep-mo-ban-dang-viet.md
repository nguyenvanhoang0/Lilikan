# P-A61 · Viết tiếp mở lại đúng bản và đoạn đang viết

- **Tạo lúc** 2026-12-23 14:08 (UTC+07:00)
- **Ảnh hưởng đến** [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) «Mở tài liệu và Viết tiếp»; Studio; thẻ Viết tiếp của [P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md) khi nối lệnh.
- **Bản sửa của** Không có. Câu 2 của mô phỏng #649; chủ dự án đồng ý mở phiếu 23/12 14:01.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N6, N10) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** — ([P-A08](P-A08-don-lich-su-va-so-sanh.md), [P-A09](P-A09-mo-kho-va-viet-tiep.md) đã gộp); **Mở khóa** phiếu nối thẻ Viết tiếp (dự kiến)

**Cần chốt trước `san_sang`.** Phiếu này thay một quy tắc đã chốt. 09 ghi ngày 06–07/12: Viết tiếp luôn mở **bản chính**, chỉ dò lại chỗ đứng. Thiết kế A24 §5 và quyết định #105 ngày 22/12: Viết tiếp mở **bản đang viết lần trước**, kể cả khi khác bản chính. Ví dụ: bản chính là v1, tối qua viết dở ở v2; hôm nay bấm Viết tiếp thì hiện vào v1, chữ mới ghi tiếp vào v1. TL đề xuất theo 22/12. Quy tắc 07/12 sinh ra để đích mở luôn là đích ghi được; phiếu này giữ điều đó ở Bất biến 1.

## Mục lục đọc

**6 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A61`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 260–280 | 260–280 | 701 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 219–270 | 219–270 | 178 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 449–500 | 449–500 | 205 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 301–362 | 301–362 | 268 |
| 5 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 386–465 | 386–465 | 264 |
| 6 | `crates/lilikan-core/src/foundation/n4_versions/tests/resume.rs` | dòng 325–340 | 325–340 | 49 |

## Mục tiêu

Chương 1 có bản chính v1 do tác giả chọn tay. Tối qua tác giả viết dở ở v2, đoạn 4. Sáng nay bấm Viết tiếp: vào v2, đoạn 4, gõ và lưu được ngay. Mở Chương từ mục lục vẫn vào v1. Đoạn 4 đã bị xóa thì đứng ở đoạn 3; v2 đã vào Lưu trữ thì vào v1 và nói rõ vì sao.

## Bất biến

1. **Mở đâu ghi được đó.** Nội dung, phiên bản, revision và chỗ đứng trả về thuộc cùng một tip còn dùng; lần lưu kế với đúng revision đó phải đạt.
2. **Hai lối mở tách nhau.** Mở thông thường luôn vào bản chính. Chỉ Viết tiếp đọc phiên bản của điểm đã lưu.
3. **Phiên bản của điểm còn dùng thì mở tip của phiên bản đó**, kể cả khi điểm trỏ revision cũ hơn hay đã bị dọn.
4. **Mất đoạn thì về đoạn gần nhất còn lại:** đoạn đứng trước gần nhất theo revision của điểm, không có thì đoạn đứng sau. Revision đó đã bị dọn thì về đầu Doc.
5. **Rơi về bản chính thì có lý do.** Phiên bản ở Lưu trữ hoặc đã mất: vào bản chính, đầu Doc, kết quả nêu lý do và ID phiên bản cũ. Chưa có điểm: bản chính, không lý do.
6. **Mở không ghi.** Mở, đọc không đổi điểm, bản chính hay đầu làm việc. Đổi bản chính vẫn dời điểm như nay.
7. **Không nới quyền lưu.** Lưu vào tip của phiên bản không phải bản chính, không phải đầu làm việc chỉ nhận khi `expected_rev` đúng là tip đó; mọi revision khác vẫn `conflict.stale`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | v2, đoạn 4; lưu đạt, bản chính vẫn v1 |
| 2 | Như ca 1, mở từ mục lục | v1 |
| 3 | Điểm ở revision cũ của v2; revision đó đã bị dọn | tip của v2; đoạn cùng ID nếu còn |
| 4 | Đoạn 4 bị xóa; đoạn 1–4 bị xóa | đoạn 3; đoạn 5 |
| 5 | Đoạn bị xóa và revision của điểm đã bị dọn | đầu Doc của v2 |
| 6 | v2 vào Lưu trữ | v1, đầu Doc, có lý do |
| 7 | Chưa có điểm trên máy | v1, đầu Doc, không lý do |
| 8 | Điểm không gian ở Doc A bản v2, Doc A vào Lưu trữ | Doc ở khung chính, lý do như nay |
| 9 | Bản chính tự động, điểm ở phiên bản vừa tạo chưa có chữ mới | phiên bản đó; bản chính tự động không đổi |
| 10 | Đặt v1 làm bản chính khi đang ở v2 | điểm sang v1, như nay |
| 11 | Khung khác vừa lưu vào v2 sau khi mở | lưu với revision cũ: `conflict.stale` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` (`resume.rs`, `mod.rs`), hàm đọc tip của `n4_versions/`, bộ thử hai phần; `src-tauri/src/editor.rs` và kiểu TS sinh lại; đoạn quyết định 06–07/12 ở `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md`. Không migration: `local_resume_points` đã có `version_id`.

## Hợp đồng

- `EdDocOpenReq` thêm `continue_writing: bool`, mặc định `false`. `true` thì đi lối Viết tiếp và cần `workspace_key`. Studio chỉ gửi `true` khi vào từ Viết tiếp.
- `EdResumeGetRes`, `EdDocOpenRes` thêm `fallback` (trống khi mở đúng chỗ): `nearest_paragraph`, `document_start`, `main_version`; và `lost_version_id` khi là `main_version` do Lưu trữ. `resume_relocated` giữ nghĩa cũ.
- Ca cũ `review_a08_b7…` và `review_resume_uses_the_document_start…` khẳng định quy tắc cũ: sửa theo quy tắc mới, nêu tên ca trong PR.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06, MHT-12. Doc tới 5.000 đoạn, 60 phiên bản. Ngoài miền: điểm Viết tiếp theo tài khoản hay đồng bộ giữa hai máy; đoạn bị gộp hoặc tách (dò theo ID như nay).

## Tiến độ

- [ ] Kế hoạch: bất biến, ca đỏ
- [ ] Chọn đích và dò đoạn
- [ ] Lưu vào phiên bản của điểm, adapter, Bàn giao

## Nghiệm thu

- [ ] Mười một ca của Bảng ca đạt; ca 1, 3–6, 9 đỏ trước khi sửa.
- [ ] 09 ghi quy tắc mới, đoạn 07/12 chuyển thành ghi chú «thay bởi P-A61».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thẻ Viết tiếp và ba dải ở giao diện (P-B76 và phiếu nối dây); điểm ở khung phụ; đổi cách tính bản chính tự động.

## Bàn giao
