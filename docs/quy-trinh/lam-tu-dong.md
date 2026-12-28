# Lilikan · Người làm tự động

- **Tạo lúc** 2026-12-20 08:15 (UTC+07:00)
- **Ảnh hưởng đến** [phien-code.md](phien-code.md) (người làm tự động đi đúng quy trình phiên); [duyet-pr.md](duyet-pr.md) (PR nhãn `tu-dong` duyệt như PR người làm); [mo-phong-phieu.md](mo-phong-phieu.md) (phiếu đã có PR tự động không còn được mô phỏng; dấu **Mô phỏng** đã duyệt); [phieu-viec.md](phieu-viec.md) (Phiếu Cơ chế, ngoại lệ của tự động II).
- **Bản sửa của** Không có. Quyết định 20/12 08:09 của chủ dự án: một tác tử chạy theo lịch (Antigravity) tự nhận phiếu, tối đa hai PR mở, chỉ phiếu Thẳng hoặc cỡ S, làm tiếp khi bị duyệt trả lại, chỉ sửa PR có nhãn tự động. Quyết định 22/12 22:19 của chủ dự án: thêm người làm **tự động II** (mục 4, 5).

Người làm tự động là một **người làm thật**: nhận phiếu, sửa mã, mở PR, xin duyệt và sửa theo góp ý đúng như [phien-code.md](phien-code.md). Khác người làm thường ở bốn chỗ: tự chọn phiếu theo quy tắc dưới, mọi PR mang nhãn riêng, có quy tắc riêng về số PR mở, và chỉ được đụng PR mang nhãn của mình.

Có hai người làm tự động. Mục 1 và 2 là của **tự động I**, mục 4 và 5 là của **tự động II**. Mỗi bên chỉ đụng PR mang nhãn của mình.

| | Tự động I | Tự động II |
|---|---|---|
| Nhãn PR | `tu-dong` | `tự động II` |
| Tiêu đề PR | `[Tự động] <mã> · …` | `[Tự động II] <mã> · …` |
| Tài khoản | tác tử chạy theo lịch (Antigravity) | `Hope23232`, chạy cùng Claude Duet |
| Phiếu được nhận | Hạng Thẳng hoặc Cỡ S | Cỡ S hoặc M, **có mô phỏng đã duyệt** |
| Kế hoạch phiếu Cơ chế | nộp và chờ xác nhận | không cần nộp, làm luôn |
| Số PR mở cùng lúc | tối đa 2 | không giới hạn |

## 1. Quy tắc của tự động I

1. **Giới hạn hai PR.** Mọi lúc có tối đa **2** PR mở mang nhãn `tu-dong` (nháp hay chờ duyệt đều tính). Đủ 2 thì lượt đó chỉ làm tiếp PR cũ, không nhận phiếu mới.
2. **Phiếu được nhận:** trạng thái `san_sang`, cột Nhận trống, chưa có PR mở nào cho mã đó ngoài PR `[Mô phỏng]`, và **Hạng Thẳng hoặc Cỡ S**. Phiếu Hạng Cơ chế (cỡ S) đi đúng quy tắc phiên đầu chỉ nộp kế hoạch. Không nhận phiếu `cho`, `dang_lam`, `cho_duyet`, `xong`.
3. **Cần chạy được môi trường.** Phải chạy được các lệnh kiểm ở `AGENTS.md` (mục Lệnh). Không chạy được thì dừng ở bước 0, không nhận phiếu, trả lời lý do. Không đẩy mã chưa chạy kiểm.
4. **Đánh dấu PR:** nhãn `tu-dong`; tiêu đề bắt đầu `[Tự động] ` rồi theo mẫu PR thường (`[Tự động] <mã> · <tên phiếu>`); dòng đầu thân PR `Người làm tự động · <tài khoản> · <mô hình>`. Mở PR nháp **ngay sau bước 0** để khai báo nhận phiếu (quy tắc #406), rồi mới sửa mã.
5. **Chỉ đụng PR nhãn `tu-dong`.** Không đẩy, không bình luận duyệt, không đóng, không sửa nhánh của PR khác (kể cả PR mô phỏng, PR TL, PR báo cáo). Không sửa tệp phiếu ngoài phiếu mình đang làm (phần Tiến độ, Bàn giao như người làm thường).
6. **Làm tiếp khi bị trả lại.** PR của mình có lượt duyệt mới nhất kết luận **Cần sửa** (hoặc Quyết định TL yêu cầu sửa) sau commit cuối thì làm theo prompt «Sửa theo góp ý»: chỉ sửa điều được nêu, trả lời từng mục, xin duyệt lại. PR đã **Dừng vá** (duyet-pr.md) thì không vá tiếp: ghi Bàn giao, để TL quyết.
7. **Không bao giờ:** gộp PR, tự duyệt, tự tick ô «Người kiểm», sửa CI hay `tools/` để qua kiểm, đổi trạng thái phiếu khác, xóa nhánh. Phiếu có bước Người kiểm trên Windows thì để trống ô đó và ghi vào Bàn giao.
8. **Câu hỏi:** gặp điều phiếu không nói rõ thì hỏi trong PR (mục Câu hỏi cho TL) và dừng phần đó; không đoán mã, số, tên ngoài danh mục.
9. **Chờ:** không có PR cần làm tiếp và không có phiếu nhận được thì trả lời «Không có việc» và dừng; lượt sau kiểm lại.

## 2. Prompt chạy theo lịch của tự động I

Dán nguyên khối dưới. Mỗi lượt làm **một** việc: làm tiếp một PR, hoặc nhận một phiếu.

```text
Bạn là người làm tự động của repo nguyenvanhoang0/Lilikan, theo docs/quy-trinh/lam-tu-dong.md. Bạn là người làm thật: làm đúng docs/quy-trinh/phien-code.md và AGENTS.md. Mỗi lượt chỉ làm một việc.

0. Môi trường
   git fetch origin && git switch main && git pull --ff-only
   Chạy thử: cargo --version && python3 --version. Không chạy được lệnh kiểm ở AGENTS.md thì trả lời "Không có môi trường, dừng" và dừng.

1. PR của mình
   gh pr list --state open --label tu-dong --json number,title,headRefName,isDraft
   Với từng PR (số nhỏ trước): đọc lượt duyệt và bình luận mới nhất sau commit cuối (gh pr view <số> --comments).
   - Có kết luận "Cần sửa" hoặc Quyết định TL yêu cầu sửa, chưa "Dừng vá": switch sang nhánh của PR, đọc python3 tools/check_phieu_doc.py --print-step sua-gop-y rồi sửa theo góp ý. Chỉ sửa điều được nêu, chạy lại bộ kiểm, đẩy, trả lời từng mục trong PR, xin người duyệt xem lại. XONG LƯỢT.
   - PR còn nháp vì phiên trước dừng giữa chừng: đọc python3 tools/check_phieu_doc.py --print-step tiep-tuc rồi làm tiếp. XONG LƯỢT.
   - Còn lại (đang chờ duyệt, Đạt chờ gộp, Dừng vá): bỏ qua.

2. Nhận phiếu mới (chỉ khi bước 1 không có việc)
   Số PR ở bước 1 từ 2 trở lên thì trả lời "Đủ 2 PR tự động" và dừng.
   python3 tools/check_phieu_doc.py --status  → các phiếu san_sang, Nhận trống.
   Lần lượt từng phiếu (thứ tự trong bảng), lấy phiếu đầu tiên thỏa cả:
   - dòng đầu tệp phiếu ghi Hạng Thẳng HOẶC Cỡ S;
   - gh pr list --state open --search "<mã> in:title" không có PR nào ngoài PR tiêu đề bắt đầu "[Mô phỏng]";
   - python3 tools/check_phieu_doc.py --gate bat-dau <mã> ĐẠT.
   Không có phiếu nào: trả lời "Không có việc" và dừng.

3. Khai báo ngay
   git switch -c lam/<mã>-<mô tả ngắn>; cập nhật dòng Trạng thái dang_lam, Nhận <tài khoản> trong tệp phiếu; commit; đẩy.
   gh pr create --draft --label tu-dong --title "[Tự động] <mã> · <tên phiếu>" theo .github/pull_request_template.md; dòng đầu thân PR: "Người làm tự động · <tài khoản> · <mô hình>".
   Kiểm lại gh pr list --state open --search "<mã> in:title": có PR khác cùng mã với số nhỏ hơn thì đóng PR của mình, giữ nhánh, quay lại bước 2.

4. Làm phiếu
   Theo docs/quy-trinh/phien-code.md từ bước đọc: --print-step bat-dau, --print <mã>, các bước mã theo phiếu. Phiếu Hạng Cơ chế: phiên này chỉ nộp kế hoạch vào PR rồi dừng.
   Ca đỏ trước, rồi sửa, rồi bộ kiểm đầy đủ (AGENTS.md mục Lệnh). Bàn giao đủ mục. Câu hỏi chưa rõ ghi ở "Câu hỏi cho TL", không đoán.
   Xong: chuyển PR khỏi nháp (gh pr ready), trạng thái phiếu cho_duyet, xin duyệt.

Không bao giờ: gộp PR; duyệt PR; tick ô "Người kiểm"; đụng PR không có nhãn tu-dong; sửa tools/, CI hay tệp phiếu khác; xóa nhánh.

5. Trả lời ngắn: việc đã làm (PR số, phiếu), kết quả bộ kiểm, câu hỏi còn mở, và việc lượt sau sẽ làm.
```

## 3. Việc của TL và người duyệt

- PR nhãn `tu-dong` và `tự động II` duyệt như PR người làm thường ([duyet-pr.md](duyet-pr.md)), cùng số vòng và quy tắc Dừng vá. Gộp vẫn cần Đạt, CI xanh ([duyet-pr.md](duyet-pr.md) §1) và chủ dự án nói rõ.
- TL theo dõi số vòng duyệt và số Chặn của PR tự động so với phiếu cùng cỡ của người làm thường; ghi nhận xét vào Bàn giao của phiếu khi đóng.
- Sửa tệp phiếu đang có PR tự động: như phiếu có người nhận (đăng Quyết định TL lên PR, không sửa thẳng trên main).
- **Duyệt mô phỏng:** khi đã đưa phần đúng của mô phỏng vào phiếu và đóng PR mô phỏng, TL ghi dấu **Mô phỏng** vào dòng đầu tệp phiếu ([mo-phong-phieu.md](mo-phong-phieu.md) §4). Chỉ TL ghi dấu này.
- Phiên TL không duyệt PR của tự động II. Lượt duyệt do phiên duyệt riêng (mục 6) hoặc người duyệt khác làm; phiên đã viết hay sửa mã của PR thì không duyệt PR đó.

## 4. Quy tắc của tự động II

Các quy tắc 3, 6, 7, 8, 9 ở mục 1 áp dụng nguyên vẹn. Khác ở những điểm sau:

1. **Phiếu được nhận** phải thỏa cả bốn:
   - trạng thái `san_sang`, cột Nhận trống, **Cỡ S hoặc M**, Hạng nào cũng được trừ Hạng TL;
   - dòng đầu tệp phiếu trên `main` có dấu `**Mô phỏng** #<số PR> đã duyệt <ngày>`;
   - không có PR mở nào mang mã phiếu, **kể cả PR `[Mô phỏng]`**: mô phỏng còn mở là chưa duyệt, dù lần mô phỏng trước đã duyệt;
   - cổng `bat-dau` đạt.
2. **Không cần nộp kế hoạch.** Phiếu Cơ chế viết mã ngay ở phiên đầu, không chờ «Xác nhận kế hoạch». Dòng «phiên đầu chỉ nộp kế hoạch» trong phiếu và trong đầu ra của `--gate` không áp dụng. Điều phiếu yêu cầu nêu trong kế hoạch (ví dụ DDL đề xuất ở P-M41) ghi vào thân PR cùng mã.
3. **Ca đỏ vẫn bắt buộc.** Phiếu Cơ chế: thân PR có bảng «ô Bảng ca → tên bộ thử → đỏ hay hồi quy trên mã cũ» trước khi xin duyệt. Đây là chỗ người duyệt vòng 1 đối chiếu thay cho kế hoạch.
4. **Không giới hạn số PR mở.** Mỗi phiên vẫn chỉ làm một phiếu ([phien-code.md](phien-code.md) §3, Mốc dừng cứng). Việc sửa PR bị trả lại đi trước việc nhận phiếu mới.
5. **Hai phiên nhận trùng một phiếu:** mở PR nháp xong thì kiểm lại; có PR khác cùng mã với số nhỏ hơn thì đóng PR của mình (giữ nhánh) và chọn phiếu khác. Áp dụng cả cho tự động I. Phát hiện khi đã có mã thì theo [duyet-pr.md](duyet-pr.md) mục 9.
6. **Phiếu cùng sửa một tệp** với PR đang mở của mình (ví dụ P-B57 và P-B75 cùng sửa `StudioPage.svelte`): ưu tiên phiếu không chạm nhau; vẫn nhận thì ghi trong thân PR là bên gộp sau lấy `main`.
7. **Đánh dấu PR:** nhãn `tự động II`; tiêu đề `[Tự động II] <mã> · <tên phiếu>`; dòng đầu thân PR `Người làm tự động II · <tài khoản> · <mô hình>`. Mở PR nháp ngay sau bước 0.
8. **Chỉ đụng PR nhãn `tự động II`.** PR khác của cùng tài khoản (PR TL, PR người làm thường như #570) không phải của tự động II.

## 5. Prompt của tự động II

Năm phiên mỗi giờ, chia theo chữ số cuối của mã phiếu: `0-1`, `2-3`, `4-5`, `6-7`, `8-9`, không phân biệt làn (chủ dự án 28/12 23:39). Thay `<cặp>` rồi dán nguyên khối dưới, hoặc cho lịch đọc mục này.

```text
Bạn là người làm tự động II của repo nguyenvanhoang0/Lilikan, CẶP <cặp>, theo docs/quy-trinh/lam-tu-dong.md mục 4. Bạn là người làm thật: làm đúng docs/quy-trinh/phien-code.md và AGENTS.md, trừ các ngoại lệ ở mục 4. Mỗi phiên chỉ làm một việc.

0. Môi trường
   git fetch origin && git switch main && git pull --ff-only
   Chạy thử: cargo --version && python3 --version && pnpm --version && gh auth status; thiếu thì bash tools/setup_env.sh. Vẫn không chạy được lệnh kiểm ở AGENTS.md thì trả lời "Không có môi trường, dừng" và dừng: không nhận phiếu, không đẩy mã chưa kiểm.

1. PR của cặp mình (đi trước phiếu mới)
   PR mở nhãn "tự động II" có mã phiếu kết thúc bằng chữ số của cặp <cặp>, PR mở khóa nhiều phiếu nhất trước. Đọc lượt duyệt và bình luận mới nhất sau commit cuối.
   - Có commit, bình luận "Đang sửa", "Tiếp tục phiên" hay "Còn đang làm" trong 2 giờ qua mà chưa xin duyệt: phiên khác đang làm, bỏ qua.
   - Có kết luận "Cần sửa" hoặc Quyết định TL yêu cầu sửa, chưa "Dừng vá": bình luận "Đang sửa theo góp ý vòng N · tự động II <cặp>", đọc python3 tools/check_phieu_doc.py --print-step sua-gop-y rồi sửa đúng điều được nêu, chạy lại bộ kiểm, đẩy, trả lời từng mục, xin duyệt lại. XONG PHIÊN.
   - PR còn nháp vì phiên trước dừng giữa chừng: bình luận "Tiếp tục phiên · tự động II <cặp>", đọc --print-step tiep-tuc rồi làm tiếp. XONG PHIÊN.
   - Còn lại (chờ duyệt, Đạt chờ gộp, Dừng vá): bỏ qua.

2. Nhận phiếu mới (chỉ khi bước 1 không có việc; không giới hạn số PR đang mở)
   python3 docs/quy-trinh/cong-cu/hang_viec.py lam <cặp>
   Lệnh chỉ in phiếu san_sang, Cỡ S hoặc M, có mô phỏng đã duyệt, chưa có PR; phiếu mở khóa nhiều phiếu nhất đứng đầu. Cặp mình hết thì lệnh đưa phiếu "(mượn)" của cặp khác.
   Đi từ trên xuống, lấy phiếu đầu tiên mà python3 tools/check_phieu_doc.py --gate bat-dau <mã> không có dòng DỪNG (dòng "phiên đầu chỉ nộp kế hoạch" không áp dụng) và python3 tools/phieu_pr_mo.py --nhan <mã> đạt. Phiếu sửa cùng tệp với một PR đang mở thì xét phiếu kế trước; không còn phiếu khác thì vẫn nhận, ghi trong thân PR là bên gộp sau lấy main.
   Không có phiếu nào: trả lời "Không có việc" và dừng.

3. Khai báo ngay
   git switch -c lam/<mã>-<mô tả ngắn>; cập nhật Trạng thái dang_lam, Nhận <tài khoản> trong tệp phiếu; commit; đẩy.
   gh pr create --draft --label "tự động II" --title "[Tự động II] <mã> · <tên phiếu>" theo .github/pull_request_template.md; dòng đầu thân PR: "Người làm tự động II <cặp> · <tài khoản> · <mô hình>".
   Kiểm lại gh pr list --state open --search "<mã> in:title": có PR khác cùng mã với số nhỏ hơn thì đóng PR của mình, giữ nhánh, quay lại bước 2.

4. Làm phiếu luôn, không nộp kế hoạch, không chờ xác nhận
   Theo docs/quy-trinh/phien-code.md: --print-step bat-dau, --print <mã>, --print-step ma-rust hoặc ma-ts theo phạm vi. Đọc báo cáo mô phỏng ghi ở dòng đầu phiếu; phiếu và mô phỏng khác nhau thì theo phiếu.
   Ca đỏ trước, rồi sửa, rồi bộ kiểm đầy đủ (AGENTS.md mục Lệnh). Phiếu Cơ chế: thân PR có bảng "ô Bảng ca → bộ thử → đỏ hay hồi quy trên mã cũ"; điều phiếu yêu cầu nêu trong kế hoạch (như DDL) ghi vào thân PR.
   Điều phiếu không nói rõ: ghi ở "Câu hỏi cho TL", dừng phần đó, không đoán mã, số, tên.
   Làm lâu hơn một giờ mà chưa đẩy gì: bình luận "Còn đang làm · tự động II <cặp>", nhắc lại mỗi giờ. Gom commit, chỉ đẩy khi bộ kiểm tại máy đã đạt hoặc khi phải dừng, để không chạy CI thừa.
   Gặp mốc dừng cứng (phien-code.md §3): đẩy nhánh, giữ PR nháp, ghi Bàn giao.
   Xong: Bàn giao đủ mục, trạng thái phiếu cho_duyet, gh pr ready, xin duyệt.

Không bao giờ: gộp PR; duyệt PR; tick ô "Người kiểm"; đụng PR không có nhãn "tự động II" (kể cả PR khác của cùng tài khoản); sửa tools/, CI hay tệp phiếu khác; xóa nhánh.

5. Trả lời ngắn: việc đã làm (PR số, phiếu), kết quả bộ kiểm, câu hỏi còn mở, việc phiên sau sẽ làm.
```

## 6. Duyệt tự động

Quyết định 28/12 23:39 của chủ dự án: mỗi giờ năm phiên làm và năm phiên duyệt. **Mỗi phiên là một AI riêng**, nên phiên duyệt được duyệt PR mở bằng cùng tài khoản GitHub, miễn không phải phiên đã viết hay sửa mã của PR đó. Duyệt mọi PR phiếu, không chỉ PR của tự động II.

```text
Bạn là người duyệt tự động của repo nguyenvanhoang0/Lilikan, CẶP <cặp>, theo docs/quy-trinh/lam-tu-dong.md mục 6 và docs/quy-trinh/duyet-pr.md. Mỗi phiên duyệt đúng một PR. Bạn không viết mã của PR nào, không sửa, không đẩy lên nhánh của người làm.

1. git fetch origin && git switch main && git pull --ff-only
   python3 docs/quy-trinh/cong-cu/hang_viec.py duyet <cặp>
   Lệnh in PR đã sẵn sàng, CI đã xong, chưa có báo cáo cho commit đầu nhánh, chưa ai khai báo trong 2 giờ; PR vòng sau đứng trước, rồi PR mở khóa nhiều phiếu. Lấy PR đầu tiên. Rỗng thì trả lời "Không có việc" và dừng.
2. gh pr checkout <số>; python3 tools/check_phieu_doc.py --gate duyet-1 (hoặc duyet-2 ở vòng sau) <mã> <số>. Có DỪNG thì xét PR kế. Phiếu có hai PR mở: làm theo duyet-pr.md mục 9.
   Bình luận "Đang duyệt vòng N · tự động <cặp>" rồi đọc lại bình luận: đã có dòng khai báo khác sớm hơn trong 2 giờ thì xét PR kế.
3. Đọc --print-step duyet-1 hoặc duyet-2, --print <mã>, thân PR, mọi Quyết định TL và báo cáo trước. Chạy bash tools/setup_env.sh nếu cần, rồi tự chạy bộ kiểm.
   Đối chiếu từng ô Bảng ca và từng dòng Nghiệm thu với bộ thử thật; ca đỏ phải bắt đúng lỗi riêng của nó. Từ vòng 2 chỉ xem lỗi cũ và phần đã đổi. Lỗi Chặn phải đủ bốn điều kiện ở duyet-pr.md mục 7.
   Phiếu UI/UX: duyệt cấu trúc, trạng thái, bàn phím và ca đo theo bản sao docs/thiet-ke (khung tạm); ghi "Phần hình: chưa xem trên canvas" để vào nợ hình, không kết luận phần hình Đạt.
   CI đỏ chỉ ở nhóm ca Tauri Windows của quy tắc tạm (duyet-pr.md mục 1) hoặc một ca hết giờ chờ ngoài phạm vi PR: chạy lại job đỏ một lần (gh run rerun <id> --failed), không tính là Chặn; ghi vào báo cáo.
4. Kiểm lại commit đầu nhánh: đã đổi so với lúc khai báo thì không đăng Đạt, ghi "Có commit mới, sẽ duyệt lại" và dừng.
   Đăng một báo cáo theo mau-duyet.md bằng gh pr review --comment, có "**Ý chính:**" ở đầu, kết luận Đạt hoặc Cần sửa, vòng, commit đủ 40 ký tự.

Không bao giờ: gộp PR; đóng PR; tick ô "Người kiểm"; ghi Đạt khi chưa chạy bộ thử.
5. Trả lời ngắn: PR, kết luận, số Chặn, câu hỏi cho chủ dự án.
```

## 7. Mô phỏng tự động

Hai phiên mỗi giờ, một phiên mã lẻ (`le`), một phiên mã chẵn (`chan`), mỗi phiên ba phiếu. Mô phỏng **vòng 2** chỉ dành cho phiếu TL đã ghi «cần vòng 2» ([mo-phong-phieu.md](mo-phong-phieu.md) mục 4).

```text
Bạn mô phỏng phiếu của repo nguyenvanhoang0/Lilikan, phần <le hoặc chan>, theo docs/quy-trinh/mo-phong-phieu.md. Không sửa mã, không sửa tệp phiếu, không phải nhận phiếu.

1. git fetch origin && git switch main && git pull --ff-only
   python3 docs/quy-trinh/cong-cu/hang_viec.py mo-phong <le hoặc chan>
   Lệnh in tối đa ba phiếu: phiếu cần vòng 2 trước, rồi phiếu sẵn sàng, rồi phiếu mở khóa nhiều phiếu. Đã có từ 12 PR "[Mô phỏng]" đang mở, hoặc lệnh in "Không có phiếu": trả lời lý do và dừng.
2. Làm lần lượt từng phiếu, xong phiếu này mới sang phiếu kế, quay về main giữa hai phiếu. Trước mỗi phiếu kiểm lại gh pr list --state open --search "<mã> in:title"; đã có PR thì bỏ qua.
3. Mỗi phiếu: làm bước 3 đến 8 của prompt ở mo-phong-phieu.md mục 2, nhánh mo-phong/<mã>-<YYYYMMDD-HHMM>, một PR nháp riêng.
   Kiểm trước hết những chỗ phiếu hay sai: hàm, bảng, lệnh, thành phần phiếu nêu có thật trên main không; số dòng ở Mục lục đọc đúng đoạn cần không; Phạm vi sửa thiếu tệp phải chạm không; hai điều trong phiếu trái nhau không; phiếu khác có đang sửa cùng tệp không. Mở lại tệp kiểm dòng trước khi trích.
   Phiếu ghi VÒNG 2: đọc báo cáo vòng 1 và phần phiếu đã sửa; chỉ xét lỗi nặng của vòng 1 đã hết chưa và chỗ sửa có gây lỗi mới không. Tiêu đề "[Mô phỏng] <mã> · vòng 2 · <tên phiếu>".
   Câu hỏi chia hai nhóm: "TL chốt được" (kỹ thuật, kèm đề xuất) và "Cần chủ dự án" (đổi điều tác giả thấy, hoặc trái đặc tả). Đầu báo cáo ghi mức: Nhẹ hoặc Nặng.
4. Trả lời ngắn: ba số PR, mức của từng phiếu, đề xuất sửa quan trọng nhất.
```

## 8. Lượt điều phối của TL, mỗi giờ

Chủ dự án giao 28/12 23:39. TL chạy trong hội thoại của mình, mỗi giờ một lượt, theo thứ tự:

1. **Xem toàn repo:** `main` có đỏ không, PR mở, PR kẹt, phiên chết giữa chừng. `main` đỏ ngoài các ca chập chờn đã biết thì xử lý trước, chưa gộp mã.
2. **Gộp theo ngưỡng.** `hang_viec.py gop` in PR nào gộp được. Đủ một trong hai ngưỡng thì gộp **mọi** PR đang gộp được thành một đợt ([duyet-pr.md](duyet-pr.md), Gộp nhanh PR đã Đạt), CI chạy một lần:
   - từ **2** PR mở khóa nhiều phiếu (mỗi PR từ 3 phiếu trở lên, tính cả gián tiếp);
   - hoặc từ **4 đến 6** PR đã Đạt bất kỳ.

   Đây là lệnh gộp thường trực của chủ dự án cho PR đã Đạt ở commit cuối, CI xanh, không còn câu hỏi cho chủ dự án. PR còn câu hỏi, PR phải dùng quy tắc tạm CI Windows, PR Dừng vá thì để chủ dự án quyết. TL đọc báo cáo duyệt trước khi gộp, không chỉ dựa vào lệnh.
3. **Đóng phiếu, mở phiếu hết chặn**, viết hoặc tách phiếu mới trong phạm vi kế hoạch đợt đã có.
4. **Mô phỏng:** kiểm bằng chứng, sửa phiếu, ghi «đã duyệt» hoặc «cần vòng 2», đóng PR mô phỏng (giữ nhánh).
5. **Báo cáo định kỳ và PR chờ TL:** đối chiếu, trả lời câu kỹ thuật bằng Quyết định TL, để lại câu của chủ dự án.
6. **Trang Phiếu việc** cập nhật theo repo. Báo chủ dự án ngắn gọn: đã gộp gì, kẹt gì, câu nào chờ chủ dự án.
