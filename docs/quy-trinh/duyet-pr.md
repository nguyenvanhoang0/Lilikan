# Lilikan · Danh sách kiểm khi duyệt PR

- **Tạo lúc** 2026-12-03 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [.github/pull_request_template.md](../../.github/pull_request_template.md) (người mở PR điền theo cùng các mục). Cập nhật 04/12: duyệt hết danh sách một lần, phân mức góp ý, luật các vòng (mục 7). Cập nhật 05/12: bốn điều kiện của lỗi Chặn (điều kiện 4 tính theo đầu vào có thể xuất hiện thật), câu hỏi cho chủ dự án, ngân sách bản sửa (mục 7); loại phiếu, gộp sớm, đóng băng quy ước (mục 8); tra tài liệu trước khi hỏi, câu trả lời đòi thêm cơ chế (mục 7). Xem lại sau đợt 2 theo số vòng ghi ở phiếu; không giảm so với đợt đầu thì gỡ phần thêm. Cập nhật 23/12 (chủ dự án đồng ý 08:39): ca chập chờn trên Windows chỉ chạy lại **1 lần**, thêm nhóm `b37_*`, PR danh mục của TL không chạy lại (mục 1, mục 8); áp cho cả PR đang mở vì chỉ bớt thời gian chờ, không nới điều kiện về mã. Cập nhật 23/12 (chủ dự án đồng ý 11:04): CI chỉ chạy job nặng theo loại thay đổi, **job bị bỏ qua tính là đạt** (mục 1). Cập nhật 24/12 (chủ dự án đồng ý 16:37): gộp nhiều PR đã Đạt bằng một lượt CI, không chờ lại CI khi xung đột chỉ ở tài liệu (mục 8, "Gộp nhanh PR đã Đạt"); áp cho cả PR đang mở vì chỉ bớt thời gian chờ.
- **Bản sửa của** Không có.

Người duyệt (bạn, hoặc một AI khác duyệt chéo trước khi bạn duyệt lần cuối) đi **hết** danh sách theo thứ tự và báo mọi lỗi trong một lần; không dừng ở mục đầu tiên không đạt. Mục 1 đỏ (CI) là lỗi chặn (CI **đang chạy** thì không), nhưng vẫn duyệt các mục còn lại để người làm sửa một lượt. Cách phân mức và số vòng ở mục 7.

## 1. Máy kiểm

- [ ] **Khai báo đang duyệt trước khi đọc** (quyết định 19/12 của chủ dự án). Cổng bước 0 (`duyet-ke-hoach`, `duyet-1`, `duyet-2`) đạt thì bình luận một dòng lên PR «Đang duyệt kế hoạch · <tài khoản>» hoặc «Đang duyệt vòng N · <tài khoản>» rồi mới đọc. Đã có dòng khai báo của tài khoản khác cho cùng vòng mà chưa có báo cáo thì dừng, báo chủ dự án, không duyệt trùng. Lỡ có hai báo cáo cùng vòng, hoặc phiếu có hai PR mở: làm theo mục 9.
- [ ] **Duyệt song song với CI (chủ dự án đồng ý 2/1/2027 17:16).** CI còn chạy thì vẫn duyệt, không chờ. Không có lỗi Chặn thì kết luận «**Đạt, chờ CI**», ghi job nào chưa xong; gộp vẫn cần CI xanh. Sau đó CI đỏ thì `hang_viec.py tiep` tự đưa PR về người làm; bản sửa chỉ duyệt lại phần đã đổi. Có lỗi Chặn chắc chắn (đủ bốn điều kiện ở mục 7) mà CI của commit đó còn chạy thì người duyệt hủy lượt CI đó (`gh run cancel <id>`, chỉ lượt của đúng PR và đúng commit đang duyệt), ghi một dòng vào báo cáo: lượt đó chắc chắn phải chạy lại sau bản sửa.
- [ ] CI xanh ở mọi job được chạy; gộp thì cần lượt đủ cả Windows (dòng dưới). Không gộp khi đỏ, kể cả lỗi "không liên quan". Ngoại lệ: PR TL, PR bổ sung tài liệu hoặc quy trình gộp không chờ CI; PR danh mục của TL theo điều kiện riêng (mục 8, "Gộp PR TL, tài liệu và quy trình"); gộp theo đợt và xung đột chỉ ở tài liệu (mục 8, "Gộp nhanh PR đã Đạt").
- [ ] **CI theo loại thay đổi (23/12).** Job «Phạm vi thay đổi» xếp loại trước, rồi chỉ mở job nặng cần chạy. **Job bị bỏ qua (skipped) tính là đạt,** trừ khi có job «PR nháp, chưa chạy đủ»: PR nháp chỉ kiểm nhẹ (1/1/2027, chủ dự án đồng ý 14:51), chuyển sang xin duyệt thì CI tự chạy đủ. «CI 5/5», «CI xanh cả Linux và Windows» ở phiếu và quy trình cũ nay đọc là: mọi job được chạy đều xanh. **Windows dồn về lúc gộp (30/12, chủ dự án đồng ý 22:28):** xem đoạn dưới bảng.

  | PR đổi | Job nặng được chạy |
  |---|---|
  | Tài liệu, phiếu, báo cáo định kì | không có |
  | Chỉ `app/` | Giao diện Linux, hai job `1/2` và `2/2` |
  | Chỉ `crates/`, `src-tauri/`, `Cargo.*` | Lõi Rust Linux; Tauri Windows; thêm Lõi Rust Windows khi chạm phần kho, tệp |
  | `docs/phat-trien/sqlite/`, `docs/phat-trien/hop-dong/`, `tools/`, `.github/`, kiểu TS sinh, tệp của app mà mã Rust đọc, hoặc cả app và Rust | cả hai |

  **Lượt đủ hai hệ điều hành** (thêm Giao diện Windows `1/2`, `2/2` và Lõi Rust Windows `1/2`, `2/2`; từ 2/1, P-C45, Lõi Rust ở cả hai hệ chia hai phần, chạy song song) chạy ở bốn nơi: đợt gộp (nhánh `lam/TL-ghep-dot-*`), `main`, chạy tay, và PR gắn nhãn `chạy-đủ`. PR **gộp riêng**, không qua đợt, thì TL gắn nhãn này rồi bấm «Re-run all jobs», chờ xanh mới gộp. Người làm cần kiểm sớm trên Windows thì xin TL gắn nhãn. Người duyệt không coi thiếu job Windows là lỗi. PR đổi `.github/`, cấu hình Playwright, Vite hay gói phụ thuộc tự chạy thêm phần Windows tương ứng.

  Từ 23/12 (P-C22, #630) bộ thử `src-tauri` trên Windows chạy ở job riêng «Tauri (windows-latest)»; Lõi Rust Windows chỉ còn lõi, Lõi Rust Linux vẫn chạy cả hai. Nhánh chưa lấy #630 thì nhóm ca đó vẫn nằm trong Lõi Rust (windows-latest). Danh sách đúng nằm ở `tools/ci_scope.sh`; tệp chưa biết loại thì chạy đủ. PR có commit mới thì lượt cũ tự hủy: chỉ đọc kết quả ở commit đầu nhánh. Phiếu cần giữ mọi lượt để đo thì xin TL gắn nhãn `giữ-ci`. Ở `main`, lượt đang xếp hàng bị lượt mới hơn thay, nên commit cũ của `main` có thể hiện «đã hủy»; lượt sau tính bù phần mã đó. Lượt `main` so với lượt xanh gần nhất: sau một lượt đỏ, lượt kế chạy lại phần mã đó dù chỉ đổi tài liệu, tới khi xanh. Chạy đủ bằng tay: nút Run workflow của `kiem.yml`, dùng trước khi phát hành.
- [ ] Kiểu TS sinh ra đã commit (CI bước cuối).
- [ ] **Ca nhiễu đã biết (thường trực từ 13/12, theo kết luận của [P-B35](../phieu/P-B35-duong-thoat-sau-het-han-ghi-ket-cuc-cham-tren-windows.md)).** Ca `b33_native_close_latency` (job Tauri, windows-latest) thỉnh thoảng đỏ vì đuôi chậm lúc tiến trình thoát trên Windows và WebView2, không vì PR: P-B35 đo 1 mẫu trong 270 vượt 900 ms, đoạn chậm nằm sau lệnh thoát và không thấy ở mã Lilikan. PR không chạm `window_recovery.rs`, `state.rs`, `tests/incident.rs` mà chỉ đỏ ở ca này, và nhật ký có dòng `outside supported runner timing`: chạy lại job **1 lần**. Còn đỏ thì dừng, ghi dòng nhật ký vào bình luận PR và báo chủ dự án quyết định gộp. Mọi job khác đỏ, hoặc ca khác đỏ, vẫn theo quy tắc "không gộp khi đỏ". Ca vẫn chạy ở CI thường; không đánh dấu `#[ignore]`.
- [ ] **Quy tắc tạm cho nhóm ca Tauri Windows đã bỏ 31/12,** khi [P-B89](../phieu/P-B89-ca-thay-cua-so-va-duoi-thoat-tauri-windows.md) vào `main` (#1601): CI Windows nay tắt dịch vụ gây chậm. Ca `b17_*`, `b34_*`, `b35_*`, `b37_*` đỏ thì xét như mọi ca khác: chạy lại job một lần, còn đỏ thì không gộp. Riêng `b33_native_close_latency` theo dòng ngay trên.

## 2. Phạm vi

- [ ] PR trỏ đúng một phiếu; kết quả khớp mục Mục tiêu.
- [ ] Chỉ chạm thư mục của làn (SO_HUU.toml); ngoài làn có lý do và chấp nhận được.
- [ ] Không có tính năng ngoài phiếu, không có "dọn dẹp" lan sang tệp khác.

## 3. Dữ liệu

- [ ] Không sửa migration đã có; thay đổi schema là tệp mới đúng thư mục chủ, `kiem_tra.py --tao-so` đã chạy.
- [ ] Chỉ ghi bảng của phần sở hữu; FK chỉ tới bảng của mình và bảng nền.
- [ ] Đổi định dạng mà bản cũ không đọc đúng: có khóa `vault_capabilities`.
- [ ] Sự kiện nền ghi cùng giao dịch với thay đổi; mutation có `op_id`; sửa Doc kiểm `expected_rev`.

## 4. Hợp đồng

- [ ] Tên lệnh, kiểu, mã lỗi, mã loại, tham số lấy từ danh mục; không có hằng mới trong mã.
- [ ] Có đổi hợp đồng: bên dùng được liệt kê và đã theo, bản giả cập nhật, `kiem_hop_dong.py` đạt.
- [ ] Mô-đun không import mô-đun khác; đọc qua `contracts`.

## 4b. Quy ước mã

- [ ] Định danh, tên tệp mã, chuỗi chẩn đoán tiếng Anh; chú thích tiếng Việt; từ khớp bảng từ ([quy-uoc-ma.md](quy-uoc-ma.md) §1).
- [ ] Chữ hiện cho tác giả qua `t()`, không viết cứng; không `TODO` trống.
- [ ] Thư viện mới qua `[workspace.dependencies]`, `Cargo.lock` đã commit.

## 5. Hành vi

- [ ] Ca nghiệm thu của phiếu có bộ thử tương ứng và chạy. Ca giao diện mới có ghi «10/10» khi chạy lặp; phiếu nối màn có ca so cầu mẫu với lõi thật (31/12, [phien-code.md](phien-code.md)). PR mở trước 31/12 08:30 thiếu thì là Nên sửa.
- [ ] Lỗi có đường hiện cho tác giả (loi.toml `hien`), không nuốt lỗi.
- [ ] Giao diện: ảnh chụp các trạng thái đặt cạnh bảng **canvas gốc** (chuẩn, quyết định 08/12; `docs/thiet-ke` chỉ là bản sao); lệch canvas không có lý do trong Bàn giao là lỗi có căn cứ; bàn phím đi được, đóng hộp thoại trả focus. Phiếu UI/UX do tài khoản Claude mở được canvas duyệt; người duyệt không mở được thì ghi **Duyệt hạn chế** cho phần hình. Từ đợt 2: duyệt chia hai phần, tài khoản khác duyệt mã và bộ thử, tài khoản Claude chỉ duyệt phần hình ([phieu-viec.md](phieu-viec.md), Phiếu UI/UX). **Khung tạm** (11/12, [phien-code.md](phien-code.md) §1): phiếu có dòng "Khung tạm" bỏ duyệt hình ở từng PR; thay bằng ca đo hình học xanh, và phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md) để duyệt theo lô. Người duyệt mã đối chiếu **cấu trúc** với bản sao thiết kế (bảng khối và mục **Chỗ lệch bản sao** trong Bàn giao, [phien-code.md](phien-code.md) §1, "Bám cấu trúc thiết kế"): thiếu, thừa, gộp hay đổi thứ tự khối mà không có lý do trong Chỗ lệch bản sao là lỗi có căn cứ.
- [ ] Mô-đun: ba bộ thử (một mình, phụ thuộc tắt, kết hợp).

## 6. Bàn giao

- [ ] Mục Bàn giao của phiếu đã điền; phần tạm thời có mã việc; trạng thái phiếu đúng.
- [ ] Gộp bằng merge commit; phiếu kế được đổi `san_sang` nếu đủ phụ thuộc.

## 7. Phân mức và các vòng duyệt

**Kiểm đúng PR trước khi duyệt** (11/12, sau P-A21: prompt trên trang quản lý phiếu ghi #148, PR TL đã tạo phiếu, thay vì #155 của người làm). Số PR trong lời giao có thể sai. Việc đầu tiên của mọi lượt duyệt, gồm duyệt kế hoạch, duyệt vòng và duyệt phần hình, là `gh pr view <số> --json number,title,headRefName,state,author`: tiêu đề và nhánh phải chứa mã phiếu được giao, state OPEN, tác giả hoặc người nhận khớp dòng đầu phiếu. Không khớp thì **dừng**, ghi "Số PR không khớp phiếu <mã>: <số> là <tiêu đề>" cho chủ dự án, kèm số PR đúng nếu tìm được bằng `gh pr list --search "<mã>" --state open`. Không duyệt PR khác thay thế, không duyệt phiếu từ PR TL. Báo cáo duyệt ghi một dòng "PR đã kiểm: #<số> · <nhánh> · khớp phiếu <mã>" ở đầu mục Verdict.

**Kết luận Đạt cần đã chạy bộ thử.** Người duyệt chỉ ghi Đạt khi đã tự chạy các lệnh kiểm của AGENTS.md (hoặc phần áp dụng cho phiếu) trên đúng commit. Không chạy được (thiếu checkout, công cụ, máy) thì ghi **Duyệt hạn chế**, nêu phần đã và chưa kiểm; kết luận đó là tạm, chủ dự án không gộp phiếu Khó dựa trên nó (thêm 07/12 sau PR #64: lượt Đạt hạn chế bỏ sót hai lỗi Chặn).

**Không duyệt khi chưa có commit mới.** Từ vòng 2, người duyệt `git fetch` rồi so commit đã duyệt vòng trước với đầu nhánh. Diff rỗng (người làm chưa đẩy bản sửa) thì không viết báo cáo và không tính là một vòng; chỉ ghi một dòng "Chưa có bản sửa" nếu cần (thêm 06/12 sau PR #61).

**Không duyệt PR nháp.** PR ở trạng thái nháp (`draft`) chưa vào vòng duyệt: người duyệt không viết báo cáo, không ghi lỗi Chặn cho phần chưa làm. Vòng 1 bắt đầu khi PR chuyển sang sẵn sàng duyệt. Ngoại lệ: người làm ghi rõ trong PR cần xem trước một phần cụ thể; khi đó chỉ góp ý phần đó và không tính là vòng duyệt (thêm 06/12 sau PR #58).

**PR nháp mà phiếu đã `cho_duyet`** (thêm 14/12 sau PR #221): đây là sót của người làm, không phải lý do để duyệt. Người duyệt dừng ở cổng, không viết báo cáo, không tự chuyển PR sang sẵn sàng; báo chủ dự án hoặc TL một dòng nêu số PR. TL kiểm CI rồi chuyển PR sang sẵn sàng, người duyệt bắt đầu vòng 1 sau đó.

### Mức góp ý

| Mức | Nghĩa | Xử lý |
|---|---|---|
| **Chặn** | Đủ bốn điều kiện dưới đây, và thuộc một trong: sai ca nghiệm thu hoặc vi phạm mục "Không làm" của phiếu; vi phạm danh sách này hoặc [quy-uoc-ma.md](quy-uoc-ma.md); CI đỏ; mất hoặc hỏng dữ liệu | Sửa trước khi gộp |
| **Nên sửa** | Đúng nhưng chưa gọn, thiếu bộ thử phụ, tên chưa hay; lỗi thật nhưng đầu vào ngoài [miền hỗ trợ](mien-ho-tro.md) | Gộp trước; người duyệt ghi thành đề xuất phiếu dọn dẹp |
| **Gợi ý** | Sở thích, cách khác cũng được; ca ngoài miền chỉ để biết | Người làm tự quyết, không cần trả lời |

**Bốn điều kiện của lỗi Chặn.** Thiếu một điều kiện thì hạ xuống Nên sửa hoặc Gợi ý.

1. **Có bằng chứng:** bộ thử thất bại, hoặc ca tái hiện theo [mau-duyet.md](mau-duyet.md#ca-tái-hiện).
2. **Có căn cứ:** điều khoản của phiếu (Nghiệm thu, Không làm), tệp này, [quy-uoc-ma.md](quy-uoc-ma.md) hoặc mục đặc tả phiếu chỉ tới.
3. **Đầu vào thuộc miền hỗ trợ:** dòng MHT trong [mien-ho-tro.md](mien-ho-tro.md), hoặc điều phiếu ghi ở mục **Miền hỗ trợ**.
4. **Ảnh hưởng thật:** làm sai một ca nghiệm thu, hoặc phiếu phụ thuộc không dùng được, với đầu vào có thể xuất hiện thật: do một bên trong hệ thống tạo ra (mã, bản giả và dữ liệu mẫu đã commit, `JSON.stringify` của giao diện), hoặc đến qua đường dùng bình thường của tác giả và hệ điều hành. Bản giả hay đầu vào người duyệt tự dựng mà không bên nào tạo ra không tính; ghi ở mức Gợi ý hoặc Câu hỏi.

Lỗi ngoài miền vẫn được ghi, nhưng chỉ ở mức Nên sửa hoặc Gợi ý. **Ngoại lệ:** lỗi mất hoặc hỏng dữ liệu do chính PR đưa vào (ví dụ ghi vào tệp ngoài miền mà đáng lẽ để nguyên) vẫn là Chặn.

Chỗ đặc tả mơ hồ là **câu hỏi cho chủ dự án**, không phải lỗi, nếu người làm đã chọn cách hẹp và ghi câu hỏi ở Bàn giao. Người duyệt không hạ câu hỏi thành lỗi Chặn. Lỗi thật mà cách sửa đúng còn phụ thuộc một câu hỏi chưa trả lời thì ghi ở mục Câu hỏi, kèm hướng sửa dự kiến cho từng câu trả lời; lỗi mà đặc tả hoặc DDL đã quyết hướng sửa thì vẫn là Chặn.

**Lỗi ở mã của phiếu đã gộp** (không do PR này đưa vào) không chặn PR đang duyệt. Người duyệt đề xuất phiếu mới ở mục Câu hỏi.

**Đọc mã ngoài PR** (14/12). Người duyệt đọc bản đổi của PR và bộ thử của nó, không mở lại mã của phiếu đã gộp. Cần biết chỗ nối thì dùng mục Điểm nối của phiếu, chữ ký công khai và bộ thử của phần đó. Chỉ mở thân hàm của phiếu khác khi lỗi đang nêu phụ thuộc vào đó; ghi tệp và lý do ở báo cáo duyệt.

**Tra tài liệu trước khi hỏi hoặc nêu vấn đề** (05/12). Trước khi ghi một câu hỏi, hoặc một lỗi dựa trên chỗ "đặc tả chưa nói", người duyệt tra theo thứ tự:

1. Phiếu này và các phiếu kề: Miền hỗ trợ, Nghiệm thu, Không làm, Bàn giao của phiếu đang duyệt, phiếu phụ thuộc và phiếu nó mở khóa (một việc có thể đã giao cho phiếu khác).
2. Các mục đặc tả phiếu dẫn tới.
3. [mien-ho-tro.md](mien-ho-tro.md).
4. Quyết định đã ghi: các khối "Quyết định dd/mm" trong tài liệu sở hữu, [Tổng hợp quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md), tài liệu xử lý duyệt trong `docs/phat-trien/` (ví dụ [đợt 2](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md)) và bình luận quyết định của chủ dự án trên PR.
5. Danh mục và hợp đồng: `lenh_nen_v0.toml`, `loi.toml`, `danh_muc_ma.toml`, `tham_so_mac_dinh.toml`, `so_chu_so_huu.toml`, JSON Schema trong `docs/phat-trien/`.

Kết quả tra quyết định cách ghi:

| Tài liệu | Ghi |
|---|---|
| Đã trả lời | Không hỏi. Ghi lỗi hoặc hướng sửa, dẫn tệp và mục |
| Đã giao việc đó cho phiếu khác | Không phải lỗi của PR này. Ghi một dòng dẫn tới phiếu đó, nếu cần |
| Trả lời một phần | Câu hỏi nêu đoạn đã tra và phần còn thiếu |
| Không nói | Câu hỏi kèm dòng **Đã tra:** liệt kê các nguồn ở trên đã xem |

Câu hỏi thiếu dòng **Đã tra** thì chủ dự án trả về cho người duyệt.

**Câu trả lời đòi thêm cơ chế** (05/12). Khi câu trả lời của chủ dự án buộc người làm thêm một cơ chế (chế độ tương tác, bảng, cột, bước CI, công cụ kiểm), câu trả lời ghi kèm miền hỗ trợ và các bất biến của cơ chế đó: giá trị rỗng nghĩa là gì, đồng hồ đổi, hủy hoặc ngắt giữa chừng, các ca kề nhau, công cụ dùng. Người làm và người duyệt đọc ranh giới ở đó, không tự suy. Lý do: ở đợt 2, mọi lỗi Chặn vòng 3 nằm trong cơ chế sinh từ câu trả lời thiếu phần này (chế độ chọn dấu phân cảnh, `NULL` của cột phạm vi, công cụ kiểm schema).

**Bản sửa không tự mở rộng.** *Bản sửa* là commit người làm đẩy sau một vòng duyệt. Bản sửa thêm tệp mới ngoài phiếu, đổi feature hoặc phụ thuộc cấp workspace (`Cargo.toml` gốc, `[workspace.dependencies]`) là Chặn, trừ khi có phiếu `TL` đã gộp cho thay đổi đó. Người làm gặp ca cần mở rộng thì dừng và hỏi ở mục Câu hỏi cho chủ dự án.

Lượt làm đầu (trước vòng duyệt 1) được thêm thư viện mới qua `[workspace.dependencies]` kèm `Cargo.lock`, như prompt Bắt đầu phiếu cho phép. Lượt làm đầu **đổi feature hoặc phiên bản của thư viện đã có** trong workspace thì người duyệt ghi Câu hỏi cho chủ dự án (feature đó ảnh hưởng mọi crate), không ghi Chặn (làm rõ 06/12 sau duyệt P-A04).

### Phiếu Cơ chế và PR của TL

- **Ngôn ngữ** (09/12, phiếu sau P-B16): thân báo cáo duyệt viết tiếng Anh; khối Ý chính, từ khóa kết luận và Câu hỏi cho chủ dự án giữ tiếng Việt ([mau-duyet.md](mau-duyet.md), Ngôn ngữ của báo cáo duyệt).
- **Phiếu Cơ chế** có **đúng một** lượt duyệt kế hoạch trước khi có mã ([phien-code.md](phien-code.md) §2). Lượt này không tính là vòng duyệt, nhưng không có lượt hai: chỗ cần sửa ghi thành điều kiện của "Xác nhận kế hoạch kèm điều kiện", người làm sửa trong phiên viết mã, vòng 1 kiểm điều kiện như lỗi Chặn. Kiểm: bất biến hiểu đúng; mỗi ô của Bảng ca có ca đỏ, trừ ô ghi rõ là ca hồi quy ([phien-code.md](phien-code.md) §3); ca đỏ thật sự chạm điểm ngắt hay thứ tự. Từ vòng 1, ô nào của Bảng ca không có bộ thử là lỗi Chặn có căn cứ. PR của phiếu có mô phỏng đã duyệt không có lượt duyệt kế hoạch (chủ dự án 22/12, 29/12, [lam-tu-dong.md](lam-tu-dong.md) mục 4): thiếu kế hoạch không phải lỗi; vòng 1 đối chiếu bảng «ô Bảng ca → bộ thử» ở thân PR.
- **PR của TL** chạm bất biến, miền hỗ trợ hay phạm vi sửa của phiếu được duyệt như mã ([phieu-viec.md](phieu-viec.md), Quyết định của TL): mỗi câu có ví dụ số chưa; thuật ngữ mới đã định nghĩa chưa; câu nào hiểu được hai cách; ca nào vô tình bị đưa vào miền hay ra khỏi miền.

### Hạng phiếu, độ sâu duyệt và giới hạn vòng

Quyết định 08/12, sau thống kê số vòng của 39 phiếu đợt đầu: phiếu S một phần đạt trong 1 vòng; lõi CRUD 2 vòng; phiếu thời gian, thứ tự, ngắt 4 vòng trở lên; người duyệt càng về sau càng duyệt sâu (đồng hồ điều khiển được, Chromium thật), nên lỗi ở lớp sâu lộ muộn và kéo thêm vòng. Mốc dừng vá cố định ở vòng 3 thay bằng giới hạn theo **Hạng** của phiếu ([phieu-viec.md](phieu-viec.md), Hạng phiếu).

**Lớp độ sâu:**

| Lớp | Người duyệt làm | Ví dụ đợt đầu |
|---|---|---|
| L1 · Thủ tục | CI, phạm vi sửa, quy ước mã, Bàn giao | Thiếu `Cargo.lock`, sai tên tệp |
| L2 · Đặc tả | Mỗi mục đặc tả, ca nghiệm thu có mã và bộ thử | A02 thiếu hoàn tất đối chiếu |
| L3 · Bảng ca | Mỗi ô Bảng ca có bộ thử; ca kề bên trên từng trục | A09 surrogate, B12 gửi lại `op_id` |
| L4 · Tái hiện chủ động | Đồng hồ, điểm ngắt điều khiển được, Chromium thật, hệ tệp giả lập lỗi: tìm ca trong miền mà bảng chưa có | Các lỗi tìm ra ở B14, B15 |
| L5 · Máy thật | Windows thật, kho lớn, đo hiệu năng | P-B16, P-B18. Không giao AI duyệt: là ca **Người kiểm:** và bộ đo |

**Theo hạng:**

| Hạng | Người làm tự kiểm tới | Vòng 1 duyệt ở | Vòng dự kiến | Giới hạn (dự kiến + 1) | Chạm giới hạn còn Chặn thì |
|---|---|---|---|---|---|
| TL | L1 | L2 | 1 | 2 | Chủ dự án chốt câu chữ |
| Thẳng | L2 | L3 | 1 | 2 | TL xem lại phiếu (thường thiếu một mục đặc tả) |
| Thường | L2 | L3 | 2 | 3 | Gộp phần đã chắc, tách phần còn lỗi |
| Cơ chế | L3 | L4 | 2 (sau duyệt kế hoạch) | 3 | TL sửa bất biến, Bảng ca hoặc thu hẹp miền, rồi mới vá tiếp |
| Đầu nhóm | L3 | L4 | 3 (sau duyệt kế hoạch) | 4 | Như Cơ chế, kèm cập nhật bảng bất biến của nhóm |

`--gate duyet-1|duyet-2` in hạng, độ sâu và giới hạn của phiếu.

- **Chỉ vòng 1 đi sâu hơn một lớp.** Từ vòng 2, người duyệt chỉ kiểm lỗi cũ và phần đã đổi ở đúng độ sâu đã dùng, không xuống sâu thêm. Lỗi mới chỉ tìm được ở lớp sâu hơn ghi Nên sửa hoặc đề xuất phiếu sau, trừ mất hoặc hỏng dữ liệu.
- **Lỗi Chặn tìm ở lớp sâu hơn độ sâu tự kiểm** vẫn sửa bình thường, nhưng là dấu hiệu phiếu xếp hạng thấp: người duyệt ghi một dòng "Hạng nên là …" để TL chỉnh cho phiếu cùng loại về sau.
- **Dừng sớm:** số lỗi Chặn không giảm qua hai vòng liền thì dừng ngay, không chờ giới hạn.
- **Vòng thủ tục** (chỉ CI, tên kiểu, bước CI, không có lỗi logic) vẫn tính vào giới hạn vì tốn hạn mức thật, nhưng ghi riêng "vòng thủ tục" trong ghi chú phiếu để thống kê.
- **Cuối đợt** TL so số vòng thật với số dự kiến theo hạng, chỉnh bảng này cho đợt sau.

### Các vòng

Trước mỗi vòng, kể cả vòng 1: kiểm điều kiện bằng `python3 tools/check_phieu_doc.py --gate duyet-1|duyet-2 <mã-phiếu> <số PR>` trên nhánh của PR (08/12, [mục lục theo bước](muc-luc-doc-theo-buoc.md) Bước 0). Còn điều kiện DỪNG thì không đọc tài liệu, không viết báo cáo, không tính vòng.

1. **Vòng 1** duyệt đủ danh sách ở độ sâu theo hạng, báo mọi lỗi một lần, mỗi lỗi ghi mức. Câu hỏi về đặc tả hoặc miền ghi riêng ở mục **Câu hỏi cho chủ dự án**, để chủ dự án trả lời song song lúc người làm sửa, không chờ vòng 3.
1b. **Yêu cầu thêm sau khi PR mở.** Điểm TL thêm vào phiếu trên `main` hay qua Quyết định TL sau khi PR đã mở chỉ là lỗi của vòng duyệt khi Quyết định TL xếp điểm đó vào «làm ngay ở vòng này». Không có xếp loại thì người duyệt ghi vào **Câu hỏi cho chủ dự án**, không chấm Cần sửa vì điểm đó ([phieu-viec.md](phieu-viec.md), Sửa phiếu song song với người làm; 21/12).
2. **Từ vòng 2**: kiểm các lỗi Chặn của vòng trước đã sửa chưa, và chỉ xem phần đã đổi (`git diff <commit đã duyệt>..HEAD`), ở độ sâu đã dùng ở vòng 1. Không nêu góp ý mới về mã không đổi, trừ lỗi Chặn có bằng chứng.
3. **Người làm phản biện được**: không đồng ý thì trả lời kèm lý do; hai bên giữ ý thì chủ dự án chốt, quyết định ghi vào tài liệu sở hữu hành vi để không hỏi lại.
4. **Chạm giới hạn của hạng mà vẫn còn lỗi Chặn có bằng chứng** (hoặc dừng sớm): dừng vá. Hướng mặc định theo hạng ở bảng trên; chủ dự án chọn và ghi vào ghi chú phiếu, dùng bảng nguyên nhân dưới:

| Nguyên nhân | Hướng |
|---|---|
| Phiếu quá to hoặc gom nhiều cơ chế | Gộp phần đã chắc, tách phần còn lỗi thành phiếu mới |
| Đặc tả mơ hồ, mỗi vòng hiểu một kiểu | Chốt đặc tả trước rồi mới sửa mã |
| Tài khoản làm yếu ở loại việc này | Đổi người làm hoặc model |
| Thiết kế phần đó sai | Viết lại phần đó theo hướng mới, không vá tiếp |

Cùng một tài khoản duyệt cả các vòng của một PR. Ghi số vòng vào ghi chú phiếu.

### Dấu hiệu lặp

Lỗi đã sửa bị nêu lại; người duyệt trái với chính mình ở vòng trước; góp ý dồn vào mã PR không chạm. Gặp dấu hiệu nào thì dừng duyệt, chủ dự án tự đọc danh sách và phân mức. Số lỗi Chặn không giảm tính theo **Dừng sớm** ở trên (hai vòng liền, rồi dừng vá và theo bảng hướng xử lý), không tính ở đây.

## 8. Tiêu chuẩn theo loại phiếu, gộp sớm, đóng băng quy ước

### Loại phiếu

Loại suy từ phiếu, không cần ghi: phiếu mô-đun M1–M10 và phiếu đấu luồng (như P-B05) là `nghiep-vu`; phiếu hợp đồng đọc và bản giả (như P-D02) là `hop-dong`; còn lại là `nen`. Phiếu chỉ ghi **Loại** khi khác cách suy này.

| Loại | Áp dụng |
|---|---|
| `nen` | Mục 1, 2, 4, 4b, 6; mục 3 nếu có migration; ở mục 5 chỉ ca nghiệm thu và đường hiện lỗi |
| `hop-dong` | Mục 1, 2, 4, 4b, 6; schema, bản giả và ca mẫu |
| `nghiep-vu` | Cả danh sách |

Mục bỏ qua của `nen` (ảnh chụp đủ trạng thái, chuẩn focus đầy đủ) do phiếu bộ UI chung P-B02, P-B06, P-B07 nhận.

### Công cụ của người duyệt là công cụ của người làm

Cách kiểm nào người duyệt dùng để tìm lỗi (đồng hồ điều khiển được, điểm ngắt, Chromium thật, hệ tệp giả lập) phải có sẵn cho người làm trong hạ tầng thử chung hoặc [tools/quick_check.py](../../tools/quick_check.py), để người làm tự chạy trước khi bàn giao. Cách kiểm mới xuất hiện giữa đợt: TL mở phiếu đưa nó vào hạ tầng, áp cho phiếu mở sau; với PR đang duyệt chỉ ghi Nên sửa, trừ mất hoặc hỏng dữ liệu.

### Gộp sớm

Hết lỗi Chặn thì gộp, không chờ mục Nên sửa. Mục Nên sửa dồn vào một phiếu `TL` dọn dẹp mỗi đợt. Ca đã ghi **Người kiểm:** trong phiếu (ví dụ chạy trên Windows) không chặn gộp, trừ khi phiếu ghi rõ đó là điều kiện gộp; người làm ghi ca còn lại vào Bàn giao để chủ dự án kiểm sau.

### Gộp PR TL, tài liệu và quy trình

Quyết định 11/12 của chủ dự án: PR TL, và PR chỉ bổ sung tài liệu hoặc quy trình, **gộp không cần chờ CI xanh**.

- **Phạm vi.** PR do TL mở, hoặc PR chỉ đổi `docs/` (trừ `docs/phat-trien/sqlite/` và `docs/phat-trien/hop-dong/`, xem PR danh mục dưới đây), mẫu PR, quy trình, kế hoạch, phiếu (kể cả phần nội dung của phiếu) và công cụ kiểm tài liệu (`tools/check_phieu_doc.py`). PR đổi thư mục mã (`crates/`, `src-tauri/`, `app/src/`, `app/tests/`), `docs/phat-trien/sqlite/`, `docs/phat-trien/hop-dong/`, `.github/workflows/` hoặc kiểu TS sinh ra **không** thuộc phạm vi, kể cả khi TL mở: vẫn theo mục 1 (CI xanh và duyệt Đạt), trừ PR danh mục của TL.
- **Điều kiện vẫn giữ.** Chủ dự án nói rõ cho gộp (quy tắc của TL). Trước khi gộp, chạy cục bộ `python3 tools/check_phieu_doc.py --fix`, mọi `tools/check_*.py`, `docs/phat-trien/sqlite/kiem_tra.py` và `docs/phat-trien/hop-dong/kiem_hop_dong.py`, đạt cả; liên kết nội bộ mới thêm mở được.
- **CI đỏ hoặc chưa xong khi gộp.** Không chặn. Ghi một dòng trong bình luận quyết định hay lời báo kết quả: gộp lúc CI chưa xong hay đỏ ở job nào. Nếu job đỏ là job Hợp đồng dữ liệu và giao tiếp, báo ngay cho chủ dự án (có thể là lỗi tài liệu thật).
- **PR danh mục của TL** (chủ dự án đồng ý 23/12 08:39). PR do TL mở, chỉ đổi tệp TOML danh mục, tham số, lệnh, mã lỗi (`danh_muc_ma.toml`, `tham_so_mac_dinh.toml`, `lenh_nen_v0.toml`, `loi.toml`), tệp TS do `tools/gen_ts.py` sinh từ chúng và tài liệu đi kèm. Gộp khi mọi job khác xanh và job Tauri (windows-latest) xanh hoặc chỉ đỏ ở nhóm ca của quy tắc tạm (mục 1); **không chạy lại**. Ca khác đỏ hoặc job khác đỏ thì không gộp. Ghi tên ca đỏ vào bình luận PR. PR có thêm migration, schema JSON, mã hoặc `tools/` thì theo mục 1.
- **Không áp cho PR phiếu mã.** PR của người làm (kể cả PR đóng phiếu có mã) theo mục 1 và "Gộp nhanh PR đã Đạt" dưới đây.

### Gộp nhanh PR đã Đạt

Chủ dự án đồng ý 24/12 16:37. Hai cách dưới đây chỉ bớt lượt CI lặp lại. PR vẫn cần kết luận **Đạt** ở commit cuối của người làm và chủ dự án nói rõ cho gộp (lệnh thường trực và ngưỡng: [lam-tu-dong.md](lam-tu-dong.md) mục 8). Trước khi gộp, đọc cả bình luận lẫn mục **Review** của PR, vì có người duyệt đăng kết luận ở Review.

**Gộp theo đợt.** Dùng khi có từ hai PR mã đã Đạt trở lên; PR lệch `main` hay chưa có CI ở commit mới nhất vẫn vào đợt được.

1. TL tạo nhánh `lam/TL-ghep-dot-<ngày>-<giờ>` từ `main` mới nhất, gộp từng PR vào bằng merge commit (không squash, không rebase, để GitHub tự ghi các PR là đã gộp).
2. TL chỉ gỡ xung đột mà hai bên cùng thêm dòng và giữ được cả hai. Xung đột phải chọn hay viết lại mã thì đưa PR đó ra khỏi đợt, trả về người làm. Hai PR thêm migration trùng số cũng tách ra.
3. Chạy cục bộ biên dịch bộ thử và các lệnh kiểm nhanh, rồi mở một PR ghép, thân PR liệt kê số PR và commit của từng PR. CI chạy một lần ở PR này, thay cho CI của từng PR, và là lượt đầu tiên các PR đó chạy đủ trên Windows.
4. CI xanh (hoặc theo quy tắc ca nhiễu đã biết ở mục 1): gộp PR ghép bằng merge commit. Trước khi gộp, đối chiếu đầu nhánh của từng PR còn đúng commit đã ghép. `main` có thêm mã từ lúc ghép thì lấy `main` vào và chờ lượt CI mới; chỉ thêm tài liệu thì gộp luôn.
5. CI đỏ ngoài ca nhiễu đã biết: tìm PR gây đỏ (chỉ đỏ ở Windows thì tìm trước ở PR chạm cùng màn, cùng tệp), dựng lại đợt không có PR đó, báo người làm kèm nhật ký.

Ca nhiễu đã biết xét theo từng PR: PR nào trong đợt sửa các tệp nêu ở dòng đó thì cả đợt không được bỏ qua ca này.

**Xung đột chỉ ở tài liệu.** Một PR đã Đạt và CI đã xanh, sau đó phải lấy `main` vào chỉ vì xung đột tài liệu, được gộp không chờ lượt CI mới khi đủ các điều kiện:

- Mọi tệp xung đột nằm trong `docs/`, trừ `docs/phat-trien/sqlite/` và `docs/phat-trien/hop-dong/`. Commit lấy `main` không sửa tay tệp nào khác.
- PR và phần `main` mới thêm không chạm `src-tauri/` (máy của TL không chạy đủ bộ thử này), `.github/`.
- Bản đã lấy `main` chạy đạt trên máy TL: mọi `tools/check_*.py`, `kiem_tra.py`, `kiem_hop_dong.py`; PR có `app/` thì thêm `pnpm run check`, `lint`, `format:check`, `build`, `node --test` và trọn bộ Playwright; PR có mã Rust thì thêm `cargo clippy` và `cargo test -p lilikan-core`. Máy TL chạy Linux, nên phần Windows dựa vào lượt CI xanh trước đó; PR chưa có lượt đủ Windows thì đưa vào đợt gộp.
- TL ghi vào bình luận PR: commit có CI xanh, commit gộp, lệnh đã chạy và số ca đạt.

Thiếu một điều kiện thì chờ CI như mục 1. CI trên `main` đỏ ngay sau lượt gộp kiểu này thì TL xử lý trước mọi lượt gộp khác.

### Đóng băng quy ước và quy trình theo đợt

Quy trình (tệp trong `docs/quy-trinh/`, prompt trên trang quản lý phiếu, công cụ kiểm phiếu) chỉ đổi **giữa hai đợt** (08/12: bốn phiếu đầu đợt một mất 4 vòng vì luật Chặn, miền và quy ước mã được viết trong lúc đang duyệt). Trong đợt chỉ sửa chỗ đang chặn việc, ghi lý do trong PR TL.


Thay đổi quy ước mã hoặc luật duyệt chỉ áp dụng cho phiếu mở sau thời điểm đổi (ghi ở dòng "Cập nhật" đầu tài liệu). PR đang duyệt giữ quy ước lúc phiếu mở. Ngoại lệ: lỗi an toàn dữ liệu.

## 9. Hai PR cùng một phiếu

Quyết định 28/12 23:04 của chủ dự án: không dùng khóa giữ chỗ; lỡ mở trùng thì **chọn một PR hoặc hợp nhất**. Ai thấy trước (người làm, người duyệt, TL) ghi số PR kia vào cả hai PR. PR `[Mô phỏng]`, PR chỉ để đo và phiếu cho phép nhiều PR (P-T21, P-T22, mẫu thiết kế) không tính là trùng.

| Lúc phát hiện | Làm gì |
|---|---|
| Cả hai mới khai báo, chưa có mã | Giữ PR số nhỏ hơn, đóng PR kia |
| Chỉ một PR có mã | Giữ PR có mã, đóng PR kia |
| Cả hai có mã, chưa bên nào xin duyệt | Cả hai làm tiếp; bên nào xin duyệt trước thì theo dòng dưới |
| Một PR đã xin duyệt, một PR còn dở | Duyệt PR đã xong như thường, không chờ. PR còn dở dừng thêm mã, đẩy phần đang có, ghi chỗ nào của mình đáng lấy |
| Cả hai đã xin duyệt | **So một lượt** (dưới đây) thay cho hai lượt duyệt riêng |
| Một PR đã gộp | Đóng PR kia; phần còn đáng lấy ghi thành đề xuất phiếu mới |

**So một lượt.** Một người duyệt không làm PR nào trong hai PR đọc cả hai, chạy bộ thử của PR này trên mã của PR kia khi chạy được, rồi xét theo thứ tự:

1. Mất hoặc hỏng dữ liệu, trái Bất biến hay Quyết định TL: PR có lỗi này không được chọn làm nền khi PR kia không có.
2. Đủ ô Bảng ca và dòng Nghiệm thu; ca thử bắt đúng lỗi.
3. Ít lỗi Chặn hơn; CI xanh.
4. Phạm vi sửa gọn hơn, dùng lại thứ có sẵn.
5. Vẫn ngang nhau: PR số nhỏ hơn.

Đăng cùng một kết luận lên cả hai PR, có bảng so ngắn, commit đã đọc của từng PR và một trong ba:

- **A · Chọn #…:** PR kia không có gì cần lấy.
- **B · Hợp nhất, nền là #…:** liệt kê từng phần lấy từ PR kia (tệp, hàm hoặc ca thử, vì sao). Chỉ lấy phần sửa được lỗi hoặc phủ thêm ca của phiếu; không lấy vì khác cách viết.
- **C · Cần TL chọn:** hai PR hiểu phiếu khác nhau và cả hai cách đều hợp lệ. Nêu hai cách và đề xuất; TL trả lời bằng Quyết định TL.

**Sau kết luận.** Lượt so tính là vòng 1 của PR nền, kèm danh sách Chặn của riêng PR đó. Người làm PR nền đưa các phần ở kết luận B vào, ghi nguồn «từ #…» trong commit, rồi xin duyệt lại; vòng kế chỉ xem phần mới lấy và lỗi cũ. Hợp nhất không tính thêm vào giới hạn vòng. PR không được chọn: người làm PR đó hoặc TL đóng, dẫn tới kết luận, **giữ nhánh**. Không so lại lần hai.

**Hai báo cáo cùng một vòng.** Người làm sửa theo gộp của hai danh sách Chặn. Một bên Đạt, một bên Cần sửa thì tính là Cần sửa. Hai góp ý trái nhau thì hỏi TL, không tự chọn.
