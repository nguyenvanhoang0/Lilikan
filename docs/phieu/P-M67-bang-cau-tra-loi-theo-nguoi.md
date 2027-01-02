# P-M67 · Bảng câu trả lời theo người: ai biết gì, ai nói dối

- **Tạo lúc** 2026-12-24 21:38 (UTC+07:00)
- **Ảnh hưởng đến** `m06_prop`; màn Mệnh đề (8C-8), mục Ai biết gì của hồ sơ.
- **Bản sửa của** Không có. Nửa đầu của hàng 8C-3, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 24/12 21:31. Điểm kết thúc, «Nền» và kiểm tra mâu thuẫn tách sang phiếu sau (8C-3b). Sửa 25/12 (TL) theo mô phỏng #793, chủ dự án đồng ý 08:26: «năm lời nói», tính ngụ ý theo hai bước, các biên của Bất biến 4, 7, 10. Sửa 28/12 (TL) theo báo cáo 28/12 06:30, chủ dự án đồng ý 28/12 07:37: chỉ biết «Không phải X» mà nói một đáp án khác là nói bừa, không phải nói dối (khác bản chạy thử A8); nêu rõ các lần đọc cho nhãn ngụ ý.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N11) · **Mô phỏng** #793 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — ([P-M41](P-M41-menh-de-luot.md) đã gộp #605); **Mở khóa** 8C-3b, 8C-7 (Kế hoạch đợt 4)

## Mục lục đọc

**9 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M67`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/turn_types.rs` | dòng 1–188 | 1–188 | 686 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 5–62 | 5–62 | 214 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 207–238 | 207–238 | 124 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 33–64 | 33–64 | 166 |
| 5 | `docs/phieu/P-M41-menh-de-luot.md` | dòng 31–48 | 31–48 | 754 |
| 6 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1673–1696 | 1673–1696 | 576 |
| 7 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1707–1732 | 1707–1732 | 719 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/read.rs` | dòng 1–64 | 1–64 | 194 |
| 9 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 63–163 | 63–163 | 341 |

Hai hàng cuối là bản chạy thử của A8. Chỗ nào phiếu này khác bản chạy thử thì theo phiếu.


## Mục tiêu

Mệnh đề «Ai làm vỡ chậu cây?», đáp án cuối là Anh thợ. Các lượt theo thứ tự kể:

| Lượt | Nội dung |
|---|---|
| 20.3 Chứng kiến | Dũng, Lan, Minh, Anh thợ, Độc giả |
| 20.4 Nói | Anh thợ nói với Ông lão: Dũng. Ông lão tin |
| 20.5 Phản bác | Lan, Minh nói với Ông lão: không phải Dũng. Ông lão không tin |
| 20.6 Nói | Dũng nói với Mẹ: không phải Dũng. Mẹ tin |
| 22.1 Nói | Minh nói với Ông lão: Minh. Ông lão không tin |
| 22.2 Giả vờ | Ông lão tỏ ra tin là Minh trước Minh, Lan |

Đọc bảng sau lượt 22.2: Dũng, Lan, Minh, Anh thợ, Độc giả **Biết**; Mẹ **Biết một phần**; Ông lão **Tin sai**, tin thật là Dũng, thể hiện là Minh. Lời Anh thợ ở 20.4 và Minh ở 22.1 là **nói dối**; lời Lan, Minh, Dũng là **nói thật**. Đổi đáp án cuối sang Minh rồi đọc lại: lời Minh ở 22.1 thành nói thật, không phải ghi gì thêm.

## Bất biến

1. **Chỉ đọc, luôn tính lại.** Không lưu kết quả, không migration. Đổi đáp án cuối, bật tắt hay sửa lượt thì lần đọc sau khác theo.
2. **Sự thật** là các đáp án có `is_final` ở phiên bản hiện hành. Không có: sự thật chưa xác định, mọi phép đúng sai trả «chưa rõ». Có nhiều: biết đủ cả số đó mới là «biết», biết một số là «biết một phần» ([P-G54](P-G54-biet-mot-phan-khi-nhieu-dap-an.md)); «Không phải X» đúng khi X không thuộc số đó. So bằng `answer_id`, không so phiên bản hay chữ.
3. **Mỗi người giữ hai tầng** (R7): tin thật và thể hiện. Tin thật gồm điều giữ, mức và căn cứ. Điều giữ: chưa rõ, một hay nhiều đáp án, một hay nhiều «Không phải X», hoặc sự thật (từ Chứng kiến, Bằng chứng, để đổi sự thật thì đổi theo); mỗi điều có mức và căn cứ riêng, điều mới chỉ thay điều trái với nó (P-G54 Bất biến 2). Mức: biết, tin, nghi, tin cứng. Căn cứ: tận mắt, nghe, nghe lời dối, tự nói.
4. **Ai có hàng.** Người tham gia và Độc giả có hàng từ đầu, bắt đầu ở «chưa rõ». Người khác có hàng từ lượt đầu tiên họ là người nói hoặc người nhận; trước đó là «không biết có câu hỏi» (R10). Ngoại lệ: người **nhận** của `pretend` không được thêm hàng. Một hồ sơ có nhiều vai vẫn một hàng. Chưa rõ thì mức và căn cứ để trống. Vai của người tham gia không dùng để suy.
5. **Thứ tự** đúng như `list_turns`. Lượt đang tắt bỏ qua. Lượt mất cảnh bỏ qua khi [P-M70](P-M70-luot-menh-de-mat-canh.md) có `orphan_code` khác `none`.
6. **Tác động của từng loại lượt** theo bảng dưới. «Tin cứng thì giữ» là hàng có mức tin cứng không đổi (R13).

   | Loại | Người nói | Người nhận |
   |---|---|---|
   | `witness`, `evidence` | — | giữ sự thật, biết, tận mắt; phá được tin cứng |
   | `unmask` | — | giữ đáp án của lượt, biết, tận mắt; phá được tin cứng |
   | `say`, `rebut` | xếp loại lời nói; đang chưa rõ thì giữ điều mình nói, tin, tự nói | theo phản ứng, Bất biến 7 |
   | `reveal` | không đổi, không xếp loại | theo phản ứng, căn cứ tận mắt |
   | `propaganda` | như `say` | không ghi phản ứng: nhân vật giữ đáp án, tin cứng; Độc giả tin. Có ghi phản ứng: như `say` |
   | `pretend` | chỉ đổi thể hiện | không đổi, và không thêm hàng |

7. **Phản ứng.** Tin cứng thì giữ. Tin: đã giữ đúng điều đó và nó không trái với điều khác đang giữ thì không đổi, ngược lại nhận thêm lời nói, mức tin. Nghi: nhận thêm lời nói, mức nghi. Cả hai chỉ thay điều trái với lời nói (P-G54 Bất biến 2). Không tin: giữ nguyên; chưa có hàng thì thành chưa rõ. Điều giữ đổi thì thể hiện đổi theo, tới lượt Giả vờ kế tiếp; `witness`, `evidence`, `unmask` luôn đặt lại thể hiện, kể cả khi điều giữ không đổi.
8. **Nhất quán** (R3): cùng đáp án; hoặc lời là «Không phải X» và người đó giữ một đáp án khác X. Vế sau chỉ áp khi mệnh đề có không quá một đáp án cuối. Luật này một chiều: đang giữ «Không phải X» mà nói Y thì **không** tính là nhất quán, cũng **không** phải trái (xem Bất biến 9); ghi vào chú thích mã.
9. **Xếp loại lời nói** (R6, R12), so với tin thật của người nói ngay trước lượt:

   | Đang giữ | Lời đúng | Lời sai | Sự thật chưa xác định |
   |---|---|---|---|
   | chưa rõ | nói bừa mà đúng | nói bừa mà sai | nói không căn cứ |
   | nhất quán với lời | nói thật | hiểu lầm | nói thật |
   | trái với lời | nói dối, vô tình đúng | nói dối | nói dối |

   Đang giữ «Không phải X» mà lời không nói về X (kể cả «Không phải Y» với Y khác X): xếp như hàng «chưa rõ», vì người đó chỉ đoán; điều đang giữ không đổi. Lời là X thì là trái. Cùng người nói và nhận thì xử lý vai nói trước, xếp loại theo tin thật trước lượt.

   Người nói đang giữ sự thật (từ Chứng kiến, Bằng chứng) thì lời đúng là nhất quán, lời sai là trái. Khi đó mà sự thật chưa xác định thì lời **chưa xếp được**, người nói không đổi.

   Có người nói thuộc nói dối, nói dối vô tình đúng hoặc nói bừa mà đúng thì căn cứ của người tin, nghi ở lượt đó là «nghe lời dối».
10. **Ngụ ý** (R16). Lượt của mệnh đề Q ngụ ý đáp án của P tác động lên bảng của P như một lượt Nói riêng, với cùng người nhận và phản ứng; loại không ghi phản ứng thì coi là Tin. Người nói không đổi ở P. Căn cứ là «nghe lời dối» khi đáp án ngụ ý sai. Cùng một chỗ kể thì lượt của chính P đi trước, trong từng nhóm xếp theo `sort`, `turn_id`. Đọc trực tiếp mệnh đề Lưu trữ vẫn được. Q đang Lưu trữ thì bỏ qua. Khi đọc bảng của Q, mỗi người nói ở lượt có ngụ ý thêm một nhãn: ngụ ý sai mà người nói đang giữ điều đúng ở P với mức biết, tin hoặc tin cứng (nghi chưa đủ) thì «đánh lừa bằng sự thật» nếu lời chính không sai; ngụ ý sai khác thì «ngụ ý sai, không chủ ý». «Lời chính không sai» gồm cả khi sự thật của Q chưa xác định; giữ đúng «Không phải X» cũng là giữ điều đúng ở P; P đang Lưu trữ thì không thêm nhãn; `propaganda` ngụ ý chỉ thành tin, không thành tin cứng.
    **Tính hai bước để không lặp:** bước một tính tin thật của P từ lượt gốc của P và lượt gốc của các mệnh đề ngụ ý P, không cần nhãn lời nói nào; bước hai mới dán nhãn cho lời nói của Q theo kết quả bước một.
11. **Nhãn của ô**, xét theo thứ tự: không có hàng → không biết có câu hỏi; chưa rõ → chưa rõ; mức nghi → nghi (đúng, sai hoặc chưa xác định); sự thật chưa xác định → tin, chưa xác định; đúng và căn cứ «nghe lời dối» → đúng mà căn cứ sai (R15); đúng và là «Không phải X» → biết một phần (R20); đúng → biết; sai và tin cứng → tin sai, tin cứng; còn lại → tin sai.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | đúng từng ô sau mỗi lượt, đúng nhãn năm lời nói (Anh thợ, Lan, Minh, Dũng, rồi Minh ở 22.1) |
| 2 | Ca 1, đổi đáp án cuối sang Minh | 20.3: năm người Biết; 22.1 nói thật; Ông lão vẫn Tin sai; Mẹ Biết một phần |
| 3 | Ca 1, bỏ mọi đáp án cuối | người chứng kiến: tin, chưa xác định; lời Anh thợ ở 20.4 chưa xếp được, Ông lão vẫn tin Dũng, chưa xác định |
| 4 | Ca 1, thêm lượt Bằng chứng cho Ông lão ở 22.2 sau lượt Giả vờ | Ông lão Biết, thể hiện cũng theo sự thật |
| 5 | Ca 1, tắt lượt 20.4 | Ông lão «chưa rõ» sau 20.5; lời Minh ở 22.1 vẫn nói dối |
| 6 | Lan chưa rõ, nói với Mẹ đáp án đúng, Mẹ tin | Lan: nói bừa mà đúng, giữ điều mình nói; Mẹ: đúng mà căn cứ sai |
| 7 | Anh thợ tưởng là Minh, nói «Minh» trong khi sự thật là Dũng | hiểu lầm |
| 8 | Anh thợ giữ Dũng (sai), nói Minh (đúng) để đổ lỗi | nói dối, vô tình đúng; người tin: đúng mà căn cứ sai |
| 9 | Tuyên truyền tới Lan và Độc giả, không ghi phản ứng; rồi Minh phản bác, cả hai Tin | Lan giữ nguyên, tin sai và tin cứng; Độc giả đổi |
| 10 | Tiếp ca 9, Lan nhận Bằng chứng | Lan Biết, hết tin cứng |
| 11 | Tuyên truyền có ghi phản ứng Nghi cho Lan | Lan nghi, không tin cứng |
| 12 | Nửa sự thật: Anh thợ đã chứng kiến ở cả P và mệnh đề Q «Dũng có đá bóng trước hiên?»; ở Q anh nói Có (đúng) với Ông lão, Ông lão Tin, ngụ ý P là Dũng | bảng của P: Ông lão Tin sai, căn cứ nghe lời dối; bảng của Q: Anh thợ nói thật, thêm nhãn đánh lừa bằng sự thật |
| 13 | Như ca 12, Anh thợ chưa rõ ở P | ngụ ý sai, không chủ ý |
| 14 | Hai đáp án cuối Dũng và Minh; Lan giữ Dũng, nói «Không phải Minh» | hiểu lầm: Lan chưa biết Minh cũng là đáp án (P-G54 ca 3) |
| 15 | Người tham gia chưa có lượt nào; người không tham gia, chưa có lượt | chưa rõ; không có hàng |
| 16 | Lộ dấu hiệu, người thấy Nghi; lộ dấu hiệu trước người tin cứng | nghi, đúng; giữ nguyên |
| 17 | Hai lượt Q ngụ ý lẫn nhau (Q ngụ ý P, P ngụ ý Q) | cả hai bảng đọc được, không lặp vô hạn |
| 18 | Timeline tắt rồi bật | thứ tự như `list_turns` ở mỗi trạng thái, kết quả theo thứ tự đó |
| 19 | Sửa chữ của đáp án (thêm phiên bản) sau khi có lượt | nhãn không đổi |
| 20 | Mệnh đề không có trong ngữ cảnh | `notfound.object` |
| 21 | Ca 1, thêm lượt sau 22.2: Mẹ (giữ «không phải Dũng») nói với Ông lão «Minh»; một lượt khác Mẹ nói «Dũng» | nói bừa mà sai, Mẹ vẫn giữ «không phải Dũng»; nói dối |
| 22 | Mẹ giữ «Không phải Dũng», nói «Không phải Minh», sự thật là Anh thợ | nói bừa mà đúng, giữ nguyên |
| 23 | Như ca 12, Anh thợ chỉ nghi đúng ở P | ngụ ý sai, không chủ ý |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` (tệp mới, ví dụ `answers.rs`) và bộ thử của nó. Không migration, không lệnh Tauri, không đổi cách ghi lượt.

## Hợp đồng

- Hàm công khai `answer_table(tx, timeline, ctx, proposition) -> Result<AnswerTable, AppError>`, nhận tham số như `list_turns`.
- `AnswerTable { people: Vec<TurnSubject>, steps: Vec<Step> }`; `people` xếp người tham gia theo ID, rồi người vào sau theo lượt đầu tiên (cùng một lượt thì người nói trước người nhận, rồi theo ID), Độc giả cuối. `Step { turn_id, statements: Vec<Statement>, cells: Vec<Cell> }`, mỗi lượt đang bật của chính mệnh đề một bước, `cells` cùng thứ tự với `people`. Ảnh hưởng của lượt ngụ ý từ mệnh đề khác hiện ở bước kế tiếp; đứng sau lượt cuối thì gộp vào **một** bước có `turn_id` trống.
- `Cell { verdict, held, level: Option, basis: Option, shown }`; `Statement { speaker, kind, implied }`. Loại lời nói, nhãn ô, mức, căn cứ là enum Rust, tên tiếng Anh; không trả chữ hiện cho tác giả, không thêm mã vào danh mục.
- Phần luật là hàm thuần nhận danh sách lượt đã đọc, không chạm SQLite, để bộ thử gọi thẳng.
- Đọc lượt của mệnh đề khác có ngụ ý trỏ tới mệnh đề này bằng **một** câu truy vấn, theo chỉ mục `ix_prop_turns_context_implied`; bỏ mệnh đề Lưu trữ hoặc vắng mặt, lượt đang tắt, và lượt có `orphan_code` khác `none` kể cả khi chưa ẩn, áp dụng cả cho lượt gốc.

- Nhãn ngụ ý của Q cần tin thật của người nói ở P: với mỗi P mà lượt đang bật của Q ngụ ý, đọc thêm lượt của P, lượt ngụ ý vào P và đáp án cuối của P. Chỉ một tầng, không đọc tiếp mệnh đề mà P ngụ ý. Gom người và đích để số câu SQL không tăng theo số lượt (1 và 200) hay số đích P (1 và 20).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; mệnh đề tới 200 lượt, 100 người.
- **Ngoài miền** (có trong A8, để sau): mệnh đề lồng (R8), vỏ bọc nhiều tầng (R9), phụ thuộc và Đánh giá (R11, R14), lời ghép (R17), sự thật theo mốc (R18), lượng từ (R19), nhóm người; gộp nhiều «Không phải X» thành đáp án còn lại; người đã chết hay vắng mặt (R4); kiểm người có mặt ở cảnh.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch, kèm bảng tay của ca 1, 8, 12)
- [x] Ca đỏ theo Bảng ca
- [x] Phần luật thuần, hàm đọc
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Hai mươi ba ca của Bảng ca đạt, ca 20 hồi quy xanh trên mã cũ, còn lại đỏ trước khi sửa.
- [x] Mỗi hàng của bảng ở Bất biến 6 và mỗi ô của bảng ở Bất biến 9 có ít nhất một ca chạm tới; ghi bảng đối chiếu vào thân PR.
- [x] Các ca của P-M40, P-M41 vẫn đạt, không sửa kỳ vọng.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp 28/12 15:43: PR #987 đã duyệt Đạt, CI xanh, bằng chứng ở Bàn giao và báo cáo duyệt.

## Không làm

Điểm kết thúc và gợi ý đóng (R21–R25), điểm bắt đầu «Nền», kiểm tra `prop.answer_conflict` (8C-3b); giao diện (8C-8); lệnh Tauri (8C-7).

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục, 9/9 mục phiếu, 1/1 Rust. Đọc thêm Mục tiêu đến Không làm để lập ca, #964 và quyết định TL #987 để chốt biên, mẫu PR để bàn giao. Tra `SO_HUU.toml`, vai trong danh mục, chỉ mục P-M70, `turns.rs` (lỗi trùng chỗ kể), cuối `list_turns` và truy vấn `read.rs` (thứ tự, Lưu trữ), bộ thử M4/M6 (đo SQL, dựng truyện), incident.rs (chẩn đoán tiến trình con B16).
- **Đã xong** Hàm đọc và luật thuần hai bước. Giữ ¬X nói ¬Y khác X là đoán. Nghi đúng chưa đủ chủ ý. Bỏ mọi lượt mất cảnh. Đọc trực tiếp được mệnh đề Lưu trữ, bỏ nguồn ngụ ý Lưu trữ. Cùng vị trí ưu tiên lượt gốc rồi xét thứ tự và ID trong nhóm. Xử lý người nói trước người nhận. Đã bỏ bộ chuyển tạm.
- **Kiểm** 22 ca đỏ và ca 20 hồi quy xanh trên mã cũ, 6 ca bổ sung đỏ. Cả 126 ca M6 đạt. Với Timeline giả, số câu SQL ở 1 lượt/1 đích, 200/1, 200/20 từ 4/203/203 xuống 5/5/5. Đạt fmt, clippy, cargo test, SQLite, hợp đồng, mọi tools/check_*.py, pnpm check, lint và format:check. Dùng môi trường có sẵn vì máy thiếu sudo.
- **Còn mở** CI trên PR. Điểm kết thúc và kiểm tra mâu thuẫn thuộc 8C-3b.
- **Tiêu hao** 2 phiên. Hệ thống không cung cấp % hạn mức 5 giờ trước → sau hoặc số đo ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không có.

**Đóng phiếu (TL, 28/12):** PR #987 đã gộp vào `main`, chủ dự án cho gộp 28/12 15:43. Báo cáo duyệt vòng 1 còn sáu chỗ thiếu ca thử (bốn ý của Bất biến 10, đặt lại thể hiện ở Bất biến 7, lượt ẩn của mệnh đề nguồn): thêm ở phiếu 8C-3b.
