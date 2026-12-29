# P-C32 · Nhật ký viết ghi riêng chữ gõ ở hồ sơ Wiki, Sản lượng đọc được hai cách

- **Tạo lúc** 2026-12-29 07:20 (UTC+07:00)
- **Ảnh hưởng đến** Sản lượng của Hành trình viết; bài viết ở hồ sơ ([P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md), [P-E53](P-E53-viet-bai-o-muc-ho-so.md)).
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 07:07: «mục 6 có thể có hai cách xem, xem sản lượng truyện thuần và xem cả khi thêm wiki».

- **Làn** C · **Bước** Đợt 3 (7D) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N6), Schema · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K07](P-K07-bai-viet-cua-muc-wiki.md), [P-M95](P-M95-so-tieng-theo-ngay.md); **Mở khóa** [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md), [P-E54](P-E54-san-luong-hai-cach-xem.md)

## Mục lục đọc

**10 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C32`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 60–75 | 60–75 | 83 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 134–150 | 134–150 | 88 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/mod.rs` | dòng 505–566 | 505–566 | 216 |
| 4 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 147–258 | 147–258 | 305 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/session_recorder/storage.rs` | dòng 339–383 | 339–383 | 173 |
| 6 | `src-tauri/src/journal.rs` | dòng 205–285 | 205–285 | 375 |
| 7 | `src-tauri/src/journal/worker.rs` | dòng 230–250 | 230–250 | 84 |
| 8 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 45–60 | 45–60 | 76 |
| 9 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 296–328 | 296–328 | 140 |
| 10 | `docs/phat-trien/sqlite/journal/nen/0005_n6_tong_phien_theo_pham_vi.sql` | dòng 1–13 | 1–13 | 102 |

## Mục tiêu

Sáng nay tác giả gõ 1.000 tiếng ở Chương 12 trong 40 phút, rồi 300 tiếng ở hồ sơ Ông Sáu trong 15 phút. Sản lượng «Truyện»: 1.000 tiếng, 40 phút. Sản lượng «Truyện và Wiki»: 1.300 tiếng, 55 phút. Mục tiêu viết vẫn chỉ thấy 1.000.

## Bất biến

1. **Số cũ không đổi nghĩa.** Mọi bảng và câu đọc đang có vẫn chỉ gồm chữ của bản văn. Phần Wiki ghi ở **bảng mới**, không thêm hàng vào bảng cũ, nên chỗ nào chưa biết tới Wiki thì vẫn đúng.
2. **Phút không lẫn sang nhau.** Rời Chương 12 sang hồ sơ thì quãng của Chương khép như khi đổi Doc; phút ở hồ sơ không cộng vào Chương vừa rời, và ngược lại.
3. **Mục tiêu viết, danh sách Phiên, Tiến độ** chỉ đọc phần Truyện, cả hai cách xem.
4. **Hồ sơ của Truyện tính cho Truyện đó và cho cả Thư viện. Hồ sơ Dùng chung chỉ tính cho cả Thư viện,** dù mở từ Truyện nào.
5. **Tắt ghi được tôn trọng:** hồ sơ của Truyện theo cờ của Truyện, hồ sơ Dùng chung theo cờ của Thư viện.
6. **Ghi một lần:** gửi lại cùng `op_id` hay cùng lô không cộng hai lần.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, qua bộ ghi thật | như Mục tiêu |
| 2 | Đan xen Chương, hồ sơ, Chương trong 10 phút | mỗi bên đúng phút của mình, tổng không quá 10 |
| 3 | Chỉ viết ở hồ sơ, không mở bản văn | Truyện 0 tiếng; Truyện và Wiki có số; không sinh phiên viết nào trong danh sách Phiên |
| 4 | Hồ sơ Dùng chung mở từ Truyện A | Truyện A không đổi ở cả hai cách; cả Thư viện có số ở cách gồm Wiki |
| 5 | Dán 500 tiếng vào hồ sơ | không tính tiếng |
| 6 | Viết ở hồ sơ qua nửa đêm | chia đúng hai ngày |
| 7 | Tắt ghi của Truyện, viết ở hồ sơ của Truyện; ở hồ sơ Dùng chung | không ghi; có ghi |
| 8 | Dừng ngang giữa lúc viết ở hồ sơ, mở lại | tiếng đã ghi còn; phút thiếu căn cứ thì trống, không phải 0 |
| 9 | Gửi lại cùng `op_id` | không cộng hai lần |
| 10 | Nhật ký cũ, chưa có bảng mới | hai cách xem bằng nhau |
| 11 | Đọc phạm vi Quyển, Bản thảo độc lập với cách gồm Wiki | `input.invalid`, vì hồ sơ không thuộc hai phạm vi đó |

## Phạm vi sửa

`docs/phat-trien/sqlite/journal/nen/` (một migration mới) và tệp mẫu, tệp sinh; `n6_framework/session_recorder/` và bộ thử; `n3_editor/mod.rs` chỉ để `DocScope` trả thêm loại Doc; `m08_journey/` chỉ để `output_by_day` nhận cách xem; `src-tauri/src/journal.rs`, `journal/worker.rs`, `journey.rs` và bộ thử (ngoài làn C, phiếu cho phép).

## Hợp đồng

- `Scope` của bộ ghi thêm biến thể Wiki, mang Truyện hoặc trống (Dùng chung). `marks` nhận ra bằng loại Doc `body` cùng ngữ cảnh của Doc.
- Hai bảng mới, chủ N6: số tiếng theo lô (khóa lô như `act_counts`), và thời lượng theo ngày. Gắn vào **phiên sử dụng**, không vào phiên viết, để danh sách Phiên không đổi. Không lưu quãng chi tiết của hồ sơ.
- `Journey::output_by_day` nhận `include_wiki`. Đúng thì `words`, `minutes` cộng thêm phần Wiki, kèm riêng `wiki_words`, `wiki_minutes` để màn nói rõ. `sessions` là số phiên viết Truyện ở **cả hai** cách. Phút thiếu căn cứ ở một bên thì tổng trống, như luật của P-M95.
- Lệnh `jour_output_get` thêm trường `include_wiki`, mặc định sai.
- Sao lưu nhật ký chép cả tệp nên không cần codec.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06; 366 ngày.
- **Ngoài miền:** mục tiêu riêng cho Wiki; chữ ghi ở ý tưởng, ghi chú, trường của hồ sơ (lưu theo lệnh, không qua trình soạn); tính lại chữ viết trước khi có phiếu này.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa; ca 10 hồi quy.
- [ ] Bộ thử của bộ ghi phiên, M8 sẵn có đạt, không sửa kỳ vọng.
- [ ] Số câu SQL của `output_by_day` không tăng theo số ngày khi bật cách gồm Wiki.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện ([P-E54](P-E54-san-luong-hai-cach-xem.md)).

## Bàn giao

Điền trước khi mở PR.
