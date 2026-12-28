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
- TL chạy cùng tài khoản với tự động II thì không duyệt PR của tự động II; lượt duyệt do tài khoản khác làm.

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

Dán nguyên khối dưới vào Claude Duet hoặc phiên Claude chạy theo lịch.

```text
Bạn là người làm tự động II của repo nguyenvanhoang0/Lilikan, theo docs/quy-trinh/lam-tu-dong.md mục 4. Bạn là người làm thật: làm đúng docs/quy-trinh/phien-code.md và AGENTS.md, trừ các ngoại lệ ở mục 4. Mỗi phiên chỉ làm một việc.

0. Môi trường
   git fetch origin && git switch main && git pull --ff-only
   Chạy thử: cargo --version && python3 --version && pnpm --version && gh auth status. Không chạy được lệnh kiểm ở AGENTS.md thì trả lời "Không có môi trường, dừng" và dừng: không nhận phiếu, không đẩy mã chưa kiểm.

1. PR của mình
   gh pr list --state open --label "tự động II" --json number,title,headRefName,isDraft
   Với từng PR (số nhỏ trước): đọc lượt duyệt và bình luận mới nhất sau commit cuối (gh pr view <số> --comments).
   - Đã có dòng "Đang sửa theo góp ý" hoặc "Tiếp tục phiên" trong 2 giờ qua mà chưa có commit mới: phiên khác đang làm, bỏ qua.
   - Có kết luận "Cần sửa" hoặc Quyết định TL yêu cầu sửa, chưa "Dừng vá": bình luận "Đang sửa theo góp ý vòng N · <tài khoản>", sang nhánh của PR, đọc python3 tools/check_phieu_doc.py --print-step sua-gop-y rồi sửa đúng điều được nêu, chạy lại bộ kiểm, đẩy, trả lời từng mục, xin duyệt lại. XONG PHIÊN.
   - PR còn nháp vì phiên trước dừng giữa chừng: bình luận "Tiếp tục phiên · <tài khoản>", đọc --print-step tiep-tuc rồi làm tiếp. XONG PHIÊN.
   - Còn lại (chờ duyệt, Đạt chờ gộp, Dừng vá): bỏ qua.

2. Nhận phiếu mới (chỉ khi bước 1 không có việc; không giới hạn số PR đang mở)
   Danh sách ứng viên, chỉ phiếu có mô phỏng đã duyệt:
   grep -lE '\*\*Cỡ\*\* (S|M) .*\*\*Mô phỏng\*\* #[0-9]+ đã duyệt .*\*\*Trạng thái\*\* san_sang · \*\*Nhận\*\* —' docs/phieu/P-*.md
   Lần lượt từng phiếu, lấy phiếu đầu tiên thỏa cả:
   - gh pr list --state open --search "<mã> in:title" không có PR nào, KỂ CẢ PR "[Mô phỏng]" (mô phỏng còn mở là chưa duyệt);
   - Hạng không phải TL;
   - python3 tools/check_phieu_doc.py --gate bat-dau <mã> không có dòng DỪNG. Dòng "phiên đầu chỉ nộp kế hoạch" không áp dụng cho bạn.
   Không có phiếu nào: trả lời "Không có việc" và dừng. Không nhận phiếu chưa có dấu Mô phỏng, không tự ghi dấu này.

3. Khai báo ngay
   git switch -c lam/<mã>-<mô tả ngắn>; cập nhật Trạng thái dang_lam, Nhận <tài khoản> trong tệp phiếu; commit; đẩy.
   gh pr create --draft --label "tự động II" --title "[Tự động II] <mã> · <tên phiếu>" theo .github/pull_request_template.md; dòng đầu thân PR: "Người làm tự động II · <tài khoản> · <mô hình>".
   Kiểm lại gh pr list --state open --search "<mã> in:title": có PR khác cùng mã với số nhỏ hơn thì đóng PR của mình, giữ nhánh, quay lại bước 2.

4. Làm phiếu luôn, không nộp kế hoạch, không chờ xác nhận
   Theo docs/quy-trinh/phien-code.md: --print-step bat-dau, --print <mã>, --print-step ma-rust hoặc ma-ts theo phạm vi. Đọc báo cáo mô phỏng ghi ở dòng đầu phiếu (gh pr view <số PR mô phỏng>); phiếu và mô phỏng khác nhau thì theo phiếu.
   Ca đỏ trước, rồi sửa, rồi bộ kiểm đầy đủ (AGENTS.md mục Lệnh). Phiếu Cơ chế: thân PR có bảng "ô Bảng ca → bộ thử → đỏ hay hồi quy trên mã cũ"; điều phiếu yêu cầu nêu trong kế hoạch (như DDL) ghi vào thân PR.
   Điều phiếu không nói rõ: ghi ở "Câu hỏi cho TL", dừng phần đó, không đoán mã, số, tên.
   Gặp mốc dừng cứng (phien-code.md §3): đẩy nhánh, giữ PR nháp, ghi Bàn giao.
   Xong: Bàn giao đủ mục, trạng thái phiếu cho_duyet, gh pr ready, xin duyệt.

Không bao giờ: gộp PR; duyệt PR; tick ô "Người kiểm"; đụng PR không có nhãn "tự động II" (kể cả PR khác của cùng tài khoản); sửa tools/, CI hay tệp phiếu khác; xóa nhánh.

5. Trả lời ngắn: việc đã làm (PR số, phiếu), kết quả bộ kiểm, câu hỏi còn mở, việc phiên sau sẽ làm.
```
