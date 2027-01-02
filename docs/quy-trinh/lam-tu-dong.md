# Lilikan · Người làm tự động

- **Tạo lúc** 2026-12-20 08:15 (UTC+07:00)
- **Ảnh hưởng đến** [phien-code.md](phien-code.md) (người làm tự động đi đúng quy trình phiên); [duyet-pr.md](duyet-pr.md) (PR nhãn `tu-dong` duyệt như PR người làm); [mo-phong-phieu.md](mo-phong-phieu.md) (phiếu đã có PR tự động không còn được mô phỏng; dấu **Mô phỏng** đã duyệt); [phieu-viec.md](phieu-viec.md) (Phiếu Cơ chế, ngoại lệ của tự động II).
- **Bản sửa của** Không có. Quyết định 20/12 08:09 của chủ dự án: một tác tử chạy theo lịch (Antigravity) tự nhận phiếu, tối đa hai PR mở, chỉ phiếu Thẳng hoặc cỡ S, làm tiếp khi bị duyệt trả lại, chỉ sửa PR có nhãn tự động. Quyết định 22/12 22:19 của chủ dự án: thêm người làm **tự động II** (mục 4, 5).

Người làm tự động là một **người làm thật**: nhận phiếu, sửa mã, mở PR, xin duyệt và sửa theo góp ý đúng như [phien-code.md](phien-code.md). Khác người làm thường ở bốn chỗ: tự chọn phiếu theo quy tắc dưới, mọi PR mang nhãn riêng, có quy tắc riêng về số PR mở, và chỉ được đụng PR mang nhãn của mình.

**Từ 29/12 (chủ dự án): mọi phiếu đều do phiên tự động làm, nên không còn chia tự động I, tự động II.** Một quy trình chung ở mục 4 và 5 cho mọi phiên, mọi tài khoản: PR **không cần nhãn hay tiền tố** `tu-dong`, `tự động II`; phiếu và PR không có ai đang làm thì phiên nào cũng nhận tiếp được, dù ai mở. PR cũ còn nhãn hoặc tiền tố thì giữ nguyên, xử lý như PR thường.

Mục 1 và 2 chỉ giữ cho lịch Antigravity đang chạy bằng prompt cũ; lần dán lại sau thì dùng mục 5.

## 1. Quy tắc cũ của tự động I

1. **Giới hạn hai PR.** Mọi lúc có tối đa **2** PR mở mang nhãn `tu-dong` (nháp hay chờ duyệt đều tính). Đủ 2 thì lượt đó chỉ làm tiếp PR cũ, không nhận phiếu mới.
2. **Phiếu được nhận:** trạng thái `san_sang`, cột Nhận trống, chưa có PR mở nào cho mã đó ngoài PR `[Mô phỏng]`, và **Hạng Thẳng hoặc Cỡ S**. Phiếu Hạng Cơ chế (cỡ S) đi đúng quy tắc phiên đầu chỉ nộp kế hoạch. Không nhận phiếu `cho`, `dang_lam`, `cho_duyet`, `xong`.
3. **Cần chạy được môi trường.** Phải chạy được các lệnh kiểm ở `AGENTS.md` (mục Lệnh). Không chạy được thì dừng ở bước 0, không nhận phiếu, trả lời lý do. Không đẩy mã chưa chạy kiểm.
4. **Đánh dấu PR:** nhãn `tu-dong`; tiêu đề bắt đầu `[Tự động] ` rồi theo mẫu PR thường (`[Tự động] <mã> · <tên phiếu>`); dòng đầu thân PR `Người làm tự động · <tài khoản> · <mô hình>`. Mở PR nháp **ngay sau bước 0** để khai báo nhận phiếu (quy tắc #406), rồi mới sửa mã.
5. **Chỉ đụng PR nhãn `tu-dong`.** Không đẩy, không bình luận duyệt, không đóng, không sửa nhánh của PR khác (kể cả PR mô phỏng, PR TL, PR báo cáo). Không sửa tệp phiếu ngoài phiếu mình đang làm (phần Tiến độ, Bàn giao như người làm thường).
6. **Làm tiếp khi bị trả lại.** PR của mình có lượt duyệt mới nhất kết luận **Cần sửa** (hoặc Quyết định TL yêu cầu sửa) sau commit cuối thì làm theo prompt «Sửa theo góp ý»: chỉ sửa điều được nêu, trả lời từng mục, xin duyệt lại. PR đã **Dừng vá** (duyet-pr.md) thì không vá tiếp: ghi Bàn giao, để TL quyết.
7. **Không bao giờ:** gộp PR, tự duyệt, tự tick ô «Người kiểm», sửa CI hay `tools/` để qua kiểm, đổi trạng thái phiếu khác, xóa nhánh. Phiếu có bước Người kiểm trên Windows thì để trống ô đó và ghi vào Bàn giao.
8. **Câu hỏi:** gặp điều phiếu không nói rõ thì hỏi trong PR (mục Câu hỏi cho TL) và dừng phần đó; không đoán mã, số, tên ngoài danh mục.
9. **Chờ:** không có PR cần làm tiếp và không có phiếu nhận được thì trả lời «Không có việc» và dừng; lượt sau kiểm lại.

## 2. Prompt cũ của tự động I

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
- Phiên TL không duyệt PR phiếu. Lượt duyệt do phiên duyệt riêng (mục 6) hoặc người duyệt khác làm; phiên đã viết hay sửa mã của PR thì không duyệt PR đó.

## 4. Quy tắc chung khi làm phiếu

Quy tắc 3, 7, 8 ở mục 1 vẫn áp dụng. Thêm:

1. **Chia việc theo chữ số cuối của mã phiếu**, không theo làn hay người làm: `0-1`, `2-3`, `4-5`, `6-7`, `8-9`. Phiếu web (Làn W) theo [docs/web](../web/README.md), không nằm ở đây.
2. **PR dở đi trước phiếu mới.** PR bị trả lại, hoặc PR nháp không còn ai làm, thì phiên nào cũng làm tiếp được. Trên nhánh của người khác chỉ thêm commit thường: không đẩy đè, không rebase, không đóng PR.
3. **Đang có người làm** nghĩa là trong 1 giờ qua có commit mới, hoặc có dòng «Đang sửa theo góp ý», «Tiếp tục phiên», «Còn đang làm». Nhiều AI dùng chung tài khoản nên phân biệt bằng **mã phiên**, không bằng tài khoản.
4. **Phiếu mới** phải `san_sang`, Cỡ S hoặc M (Cỡ L cũng được khi phiếu gộp nhiều **Phần**: làm lần lượt, mỗi phần một commit, đẩy một lần; hoặc khi mô phỏng đã duyệt), Hạng khác TL. Hạng Cơ chế, Đầu nhóm phải có dấu `**Mô phỏng** #… đã duyệt` hoặc `**Mô phỏng** miễn`; Hạng Thẳng, Thường không cần, trừ phiếu ghi «cần vòng 2» (chủ dự án 31/12 22:03). Phiếu phải không có dòng **Tạm giữ**, chưa có PR mở nào (kể cả `[Mô phỏng]`), cổng `bat-dau` đạt. Phiếu mở khóa nhiều phiếu nhất đi trước, tính theo **Cần có trước** của các phiếu khác chứ không theo dòng «Mở khóa».
5. **Không nộp kế hoạch.** Phiếu Cơ chế viết mã ngay; thân PR có bảng «ô Bảng ca → bộ thử → đỏ hay hồi quy trên mã cũ», và điều phiếu yêu cầu nêu trong kế hoạch (ví dụ DDL).
6. **Trùng phiếu:** chưa có mã thì PR số lớn hơn nhường; đã có mã thì theo [duyet-pr.md](duyet-pr.md) mục 9.
7. **Chỉ đẩy khi bộ kiểm tại máy đã xanh, hoặc khi phải dừng.** PR nháp chỉ chạy các bước kiểm nhẹ; từ lúc chuyển sang xin duyệt, mỗi lần đẩy mã chạy một lượt CI đầy đủ. Vì vậy **giữ PR nháp tới khi làm xong hẳn**, và bộ kiểm tại máy vẫn phải đủ trước khi chuyển. Giữa chừng báo bằng bình luận «Còn đang làm».
8. **PR nháp luôn là TIẾP**, kể cả khi có Quyết định TL yêu cầu sửa: cổng `sua-gop-y` đòi phiếu `cho_duyet` nên không dùng cho PR nháp.
9. **Nhãn trạng thái** (chủ dự án, 2/1/2027 21:53): phiên nào cũng chạy một lệnh ngay sau khi nhận PR và ngay sau khi xong việc, từ nhánh bất kỳ. Lệnh tự tính nhãn từ bình luận, báo cáo duyệt, CI, và chỉ đổi nhãn của mình; không gắn tay. Lệnh lỗi thì bỏ qua, không dừng việc. Gắn nhãn không làm CI chạy.

   ```sh
   git fetch -q origin main && git show origin/main:docs/quy-trinh/cong-cu/nhan.sh | bash -s -- <số>
   ```

   | Nhãn | Nghĩa |
   |---|---|
   | `đang làm` · `chờ làm tiếp` | PR nháp đang có người làm · không ai đẩy gì hơn một giờ |
   | `chờ duyệt vòng N` · `đang duyệt vòng N` · `đạt vòng N` | N là vòng duyệt đó |
   | `cần sửa vòng N` · `đang sửa vòng N` | góp ý của vòng N; `theo TL` khi chỉ có Quyết định TL |
   | `đợt gộp` · `trong đợt gộp` | PR ghép · PR đã nằm trong một đợt đang mở |
   | `gấp` · `CI đỏ` · `CI chưa xong` · `chờ TL` · `chờ chủ dự án` · `dừng vá` | gắn thêm khi có |
   | `mô phỏng vòng N` · `báo cáo` | không gộp |

**`gh` bị chặn GraphQL (lỗi 403, phiên Claude trên đám mây):** dùng REST, với `R=repos/nguyenvanhoang0/Lilikan`.

- Tìm PR của một phiếu: `gh api "$R/pulls?state=open&per_page=100" -q '.[]|select(.title|test("<mã>"))|[.number,.draft,.title]'`
- Đọc bình luận, báo cáo: `gh api "$R/issues/<số>/comments?per_page=100"`, `gh api "$R/pulls/<số>/reviews?per_page=100"`
- Lấy nhánh của PR: `git fetch origin <nhánh> && git switch <nhánh>`
- Mở PR nháp: `gh api $R/pulls -f title=… -f head=<nhánh> -f base=main -F body=@<tệp> -F draft=true`
- Bình luận: `gh api $R/issues/<số>/comments -F body=@<tệp>`
- Đăng báo cáo duyệt: `gh api $R/pulls/<số>/reviews -f event=COMMENT -F body=@<tệp>`
- Chuyển khỏi nháp: `gh api -X POST $R/pulls/<số>/ccr/ready_for_review`

## 5. Prompt làm phiếu

Thay `<cặp>` rồi dán nguyên khối dưới; năm cặp, mỗi cặp một phiên.

```text
Bạn làm phiếu của repo nguyenvanhoang0/Lilikan, CẶP <cặp> (mã phiếu có chữ số cuối thuộc cặp này). Theo docs/quy-trinh/lam-tu-dong.md mục 4, docs/quy-trinh/phien-code.md và AGENTS.md; mục 4 thắng khi khác nhau. Mỗi phiên làm MỘT việc: làm tiếp một PR, hoặc nhận một phiếu mới. PR hay phiếu của ai cũng được, miễn không có ai đang làm. Không dùng nhãn hay tiền tố tự động.

BƯỚC 0 · CHỌN VIỆC (chưa đọc tài liệu khác, chưa dựng môi trường)
   git fetch origin && git switch main && git pull --ff-only
   PHIEN=$(date -u +%d%H%M)-$RANDOM. gh không dùng được thì trả lời "Không có GitHub, dừng". gh báo GraphQL bị chặn thì dùng các lệnh REST ở mục 4.
   0a. python3 docs/quy-trinh/cong-cu/hang_viec.py tiep <cặp>
       Lệnh in PR cần SỬA hoặc TIẾP mà không có ai đang làm; PR chờ duyệt mà xung đột với main cũng là SỬA, vì GitHub không chạy CI cho nó (PR đã Đạt thì không: TL gỡ lúc gộp đợt, đừng tự lấy main), dòng GẤP đứng trước, rồi PR mở khóa nhiều phiếu. Từ trên xuống: đọc bình luận mới nhất; PR đang chờ TL hay chủ dự án trả lời thì bỏ qua. Sang nhánh của PR, chạy python3 tools/check_phieu_doc.py --gate sua-gop-y <mã> <số> (SỬA) hoặc --gate tiep-tuc <mã> <số> (TIẾP); có DỪNG thì xét PR kế. "Commit của bạn" hiểu là commit cuối của nhánh.
   0b. Không có việc ở 0a: python3 docs/quy-trinh/cong-cu/hang_viec.py lam <cặp>
       Từ trên xuống, lấy phiếu đầu tiên thỏa cả: --gate bat-dau <mã> không có DỪNG (bỏ qua dòng "phiên đầu chỉ nộp kế hoạch"); python3 tools/phieu_pr_mo.py --nhan <mã> thoát 0; git ls-remote origin "refs/heads/lam/<mã>-*" không có nhánh nào có commit trong 1 giờ qua. Phiếu sửa cùng tệp với PR đang mở thì xét phiếu kế trước; không còn phiếu khác thì vẫn nhận và ghi trong thân PR "Chạm #<số> ở <tệp>: bên gộp sau lấy main".
   Không có việc: trả lời "Không có việc" và dừng, không đổi gì trên repo.

BƯỚC 1 · NHẬN NGAY
   Phiếu mới: git switch -c lam/<mã>-<mô-tả-ngắn>; commit đầu chỉ đổi dòng đầu tệp phiếu (dang_lam, Nhận <tài khoản>); đẩy; mở PR nháp tiêu đề "<mã> · <tên phiếu>" theo mẫu, dòng đầu thân PR "Người làm · <tài khoản> · <mô hình> · <PHIEN>". Chờ 60 giây rồi tìm lại PR cùng mã: có PR khác số nhỏ hơn (không tính [Mô phỏng]) thì đóng PR của mình kèm "Trùng #<số>, nhường · <PHIEN>", giữ nhánh, quay lại 0b.
   PR có sẵn: bình luận "Đang sửa theo góp ý vòng N · <tài khoản> · <PHIEN>" hoặc "Tiếp tục phiên · <tài khoản> · <PHIEN>". Chờ 30 giây rồi đọc lại: có dòng cùng loại của mã phiên khác viết trước dòng của bạn (sau commit cuối) thì bỏ PR này, quay lại 0a.
   Giữ được PR rồi thì gắn nhãn: git fetch -q origin main && git show origin/main:docs/quy-trinh/cong-cu/nhan.sh | bash -s -- <số>

BƯỚC 2 · MÔI TRƯỜNG
   Phiếu chỉ sửa docs/ thì bỏ qua. Còn lại: bash tools/setup_env.sh, rồi thử cargo, python3, pnpm --version. Không chạy được bộ kiểm ở AGENTS.md: bình luận "Nhả việc: không có môi trường · <PHIEN>" (phiếu mới thì đóng PR nháp của mình, giữ nhánh) rồi dừng.

BƯỚC 3 · ĐỌC trên nhánh của việc
   python3 tools/check_phieu_doc.py --print-step bat-dau (mới), sua-gop-y (SỬA) hoặc tiep-tuc (TIẾP); --print <mã>; thêm --print-step ma-rust khi sửa crates/ hay src-tauri/, ma-ts khi sửa app/. Đọc báo cáo mô phỏng ghi ở dòng đầu phiếu; khác phiếu thì theo phiếu. SỬA, TIẾP: đọc mọi báo cáo duyệt và Quyết định TL trên PR. Phiếu có hai PR mở: duyet-pr.md mục 9.
   Phiếu UI/UX: khung tạm, dựng từ bản sao docs/thiet-ke/bang/*.dc.html, không dừng vì không mở được canvas; chỗ lệch ghi vào Bàn giao, phần hình ghi vào nợ hình.

BƯỚC 4 · LÀM LUÔN, không nộp kế hoạch
   Chỉ sửa trong Phạm vi sửa. Ca đỏ trước, sửa sau; mỗi ca đỏ vì đúng lỗi của nó trên mã cũ. SỬA chỉ sửa điều được nêu và trả lời từng mục; CI đỏ chỉ vì ca hết giờ chờ ngoài phạm vi thì chạy lại job đỏ một lần trước khi sửa mã.
   Không tự đặt mã, số, tên. Phiếu và đặc tả khác nhau thì theo đặc tả và ghi câu hỏi. Chưa rõ thì chọn cách hẹp nhất, ghi "Câu hỏi cho TL". Không làm gì ở mục "Không làm". Ô "Người kiểm:" để trống.
   Đang sửa: python3 tools/quick_check.py. Chỉ đẩy khi bộ kiểm xanh hoặc phải dừng. Cứ 45 phút chưa đẩy gì thì bình luận "Còn đang làm · <tài khoản> · <PHIEN>".
   Mốc dừng cứng (phien-code.md §3): ngữ cảnh khoảng 400k đến 500k token (mô hình có cửa sổ nhỏ hơn thì khi sắp đầy), cùng một họ lỗi sửa tới lần thứ 3, hoặc sắp hết hạn mức. Khi đó đẩy nhánh, giữ PR nháp, ghi chỗ vướng vào Bàn giao.

BƯỚC 5 · KẾT THÚC
   Chạy đủ bộ kiểm ở AGENTS.md; trả lời bốn câu tự kiểm ở phien-code.md §4; điền Bàn giao (tối đa khoảng 400 chữ); phiếu sang cho_duyet; thân PR theo mẫu; chuyển PR khỏi nháp; bình luận "Xin duyệt · commit <sha>"; rồi chạy lại lệnh gắn nhãn ở BƯỚC 1. Nhả việc hay dừng giữa chừng cũng chạy lệnh đó.

Không bao giờ: gộp PR; duyệt PR; tick ô "Người kiểm"; sửa tools/, CI hay tệp phiếu khác; xóa nhánh; đẩy đè hay rebase nhánh người khác; đóng PR của người khác; đụng phiếu ngoài cặp của bạn, trừ phiếu lệnh in "(mượn)".

BƯỚC 6 · Trả lời ngắn: PR, phiếu, loại việc (SỬA, TIẾP, mới), kết quả bộ kiểm, câu hỏi còn mở, việc đã nhường hoặc nhả.
```

## 6. Duyệt tự động

Quyết định 28/12 23:39 của chủ dự án: mỗi giờ năm phiên làm và năm phiên duyệt. **Mỗi phiên là một AI riêng**, nên phiên duyệt được duyệt PR mở bằng cùng tài khoản GitHub, miễn không phải phiên đã viết hay sửa mã của PR đó. Duyệt mọi PR phiếu.

```text
Bạn là người duyệt tự động của repo nguyenvanhoang0/Lilikan, CẶP <cặp>, theo docs/quy-trinh/lam-tu-dong.md mục 6 và docs/quy-trinh/duyet-pr.md. Mỗi phiên duyệt đúng một PR. Bạn không viết mã của PR nào, không sửa, không đẩy lên nhánh của người làm.

1. git fetch origin && git switch main && git pull --ff-only
   python3 docs/quy-trinh/cong-cu/hang_viec.py duyet <cặp>
   Lệnh in PR đã sẵn sàng, chưa có báo cáo cho commit đầu nhánh, chưa ai khai báo trong 2 giờ: PR CI đã xong trước, hết loại đó mới tới PR ghi "CI ĐANG CHẠY"; trong mỗi loại dòng GẤP đứng trước, rồi PR vòng sau, rồi PR mở khóa nhiều phiếu. Lấy PR đầu tiên. Rỗng thì trả lời "Không có việc" và dừng.
2. Sang nhánh của PR (gh pr checkout <số>); python3 tools/check_phieu_doc.py --gate duyet-1 (hoặc duyet-2 ở vòng sau) <mã> <số>. Có DỪNG thì xét PR kế. Phiếu có hai PR mở: làm theo duyet-pr.md mục 9.
   PHIEN=$(date -u +%d%H%M)-$RANDOM; bình luận "Đang duyệt vòng N · <tài khoản> · <PHIEN>", chờ 30 giây rồi đọc lại bình luận: đã có dòng khai báo khác sớm hơn trong 2 giờ thì xét PR kế.
   Giữ được PR rồi thì gắn nhãn: git fetch -q origin main && git show origin/main:docs/quy-trinh/cong-cu/nhan.sh | bash -s -- <số>
3. Đọc --print-step duyet-1 hoặc duyet-2, --print <mã>, thân PR, mọi Quyết định TL và báo cáo trước. Chạy bash tools/setup_env.sh nếu cần, rồi tự chạy bộ kiểm.
   Đối chiếu từng ô Bảng ca và từng dòng Nghiệm thu với bộ thử thật; ca đỏ phải bắt đúng lỗi riêng của nó. Từ vòng 2 chỉ xem lỗi cũ và phần đã đổi. Lỗi Chặn phải đủ bốn điều kiện ở duyet-pr.md mục 7.
   Phiếu UI/UX: duyệt cấu trúc, trạng thái, bàn phím và ca đo theo bản sao docs/thiet-ke (khung tạm); ghi "Phần hình: chưa xem trên canvas" để vào nợ hình, không kết luận phần hình Đạt.
   CI đỏ chỉ ở ca nhiễu đã biết (duyet-pr.md mục 1) hoặc một ca hết giờ chờ ngoài phạm vi PR: chạy lại job đỏ một lần (gh run rerun <id> --failed), không tính là Chặn; ghi vào báo cáo.
   CI còn chạy thì không chờ: không có lỗi Chặn thì kết luận "Đạt, chờ CI", nêu job chưa xong; có lỗi Chặn đủ bốn điều kiện thì hủy lượt CI của đúng PR, đúng commit đang duyệt (gh run list --commit <sha> rồi gh run cancel <id>) và ghi một dòng vào báo cáo.
4. Kiểm lại commit đầu nhánh: đã đổi so với lúc khai báo thì không đăng Đạt, ghi "Có commit mới, sẽ duyệt lại" và dừng.
   Đăng một báo cáo theo mau-duyet.md bằng gh pr review --comment (GraphQL bị chặn thì theo lệnh REST ở mục 4), có "**Ý chính:**" ở đầu, kết luận Đạt, "Đạt, chờ CI" hoặc Cần sửa, vòng, commit đủ 40 ký tự. Đăng xong chạy lại lệnh gắn nhãn ở bước 2.

Không bao giờ: gộp PR; đóng PR; tick ô "Người kiểm"; ghi Đạt khi chưa chạy bộ thử.
5. Trả lời ngắn: PR, kết luận, số Chặn, câu hỏi cho chủ dự án.
```

## 7. Mô phỏng tự động

Hai phiên mỗi giờ, một phiên mã lẻ (`le`), một phiên mã chẵn (`chan`), mỗi phiên ba phiếu. Chỉ phiếu Cơ chế, Đầu nhóm mới bắt buộc mô phỏng (31/12 22:03). Mô phỏng **vòng 2** chỉ dành cho phiếu TL đã ghi «cần vòng 2» ([mo-phong-phieu.md](mo-phong-phieu.md) mục 4).

```text
Bạn mô phỏng phiếu của repo nguyenvanhoang0/Lilikan, phần <le hoặc chan>, theo docs/quy-trinh/mo-phong-phieu.md. Không sửa mã, không sửa tệp phiếu, không phải nhận phiếu.

1. git fetch origin && git switch main && git pull --ff-only
   python3 docs/quy-trinh/cong-cu/hang_viec.py mo-phong <le hoặc chan>
   Lệnh in tối đa ba phiếu: dòng GẤP trước, rồi phiếu cần vòng 2, rồi phiếu sẵn sàng, rồi phiếu mở khóa nhiều phiếu. Đã có từ 12 PR "[Mô phỏng]" đang mở, hoặc lệnh in "Không có phiếu": trả lời lý do và dừng.
2. Làm lần lượt từng phiếu, xong phiếu này mới sang phiếu kế, quay về main giữa hai phiếu. Trước mỗi phiếu kiểm lại gh pr list --state open --search "<mã> in:title"; đã có PR thì bỏ qua.
3. Mỗi phiếu: làm bước 3 đến 8 của prompt ở mo-phong-phieu.md mục 2, nhánh mo-phong/<mã>-<YYYYMMDD-HHMM>, một PR nháp riêng. Mở PR xong thì gắn nhãn: git fetch -q origin main && git show origin/main:docs/quy-trinh/cong-cu/nhan.sh | bash -s -- <số>
   Kiểm trước hết những chỗ phiếu hay sai: hàm, bảng, lệnh, thành phần phiếu nêu có thật trên main không; số dòng ở Mục lục đọc đúng đoạn cần không; Phạm vi sửa thiếu tệp phải chạm không; hai điều trong phiếu trái nhau không; phiếu khác có đang sửa cùng tệp không. Mở lại tệp kiểm dòng trước khi trích.
   Phiếu ghi VÒNG 2: đọc báo cáo vòng 1 và phần phiếu đã sửa; chỉ xét lỗi nặng của vòng 1 đã hết chưa và chỗ sửa có gây lỗi mới không. Tiêu đề "[Mô phỏng] <mã> · vòng 2 · <tên phiếu>".
   Câu hỏi chia hai nhóm: "TL chốt được" (kỹ thuật, kèm đề xuất) và "Cần chủ dự án" (đổi điều tác giả thấy, hoặc trái đặc tả). Đầu báo cáo ghi mức: Nhẹ hoặc Nặng.
4. Trả lời ngắn: ba số PR, mức của từng phiếu, đề xuất sửa quan trọng nhất.
```

## 8. Lượt điều phối của TL, mỗi giờ

Chủ dự án giao 28/12 23:39. TL chạy trong hội thoại của mình, mỗi giờ một lượt, theo thứ tự:

1. **Xem toàn repo:** `main` có đỏ không, PR mở, PR kẹt, phiên chết giữa chừng. `main` đỏ ngoài các ca chập chờn đã biết thì xử lý trước, chưa gộp mã.
2. **Gộp theo ngưỡng.** `hang_viec.py gop` in PR nào gộp được. Đủ một trong hai ngưỡng thì gộp **mọi** PR đang gộp được thành một đợt ([duyet-pr.md](duyet-pr.md), Gộp nhanh PR đã Đạt), CI chạy một lần, đủ cả Windows:
   - từ **2** PR mở khóa nhiều phiếu (mỗi PR từ 3 phiếu trở lên, tính cả gián tiếp);
   - hoặc từ **4 đến 6** PR đã Đạt bất kỳ.

   Không chờ đủ ngưỡng (chủ dự án, 2/1/2027 19:51): phiếu dành cho CI gộp **riêng** ngay khi Đạt và CI xanh. PR khác đã Đạt, CI xanh, không xung đột với `main` lẫn với đợt đang chờ CI thì gộp luôn ở lượt đó. Còn xung đột thì TL gỡ trong đợt kế.

   **Giữ PR đã Đạt khỏi lỗi thời** (chủ dự án, 2/1/2027 20:19; lượt CI đang chạy thì để chạy hết):
   - Đợt đang chờ CI thì không gộp vào `main` PR mã nào xung đột với đợt đó.
   - Đợt kế dựng **chồng lên** đợt đang chờ, không dựng lại từ `main`. Đợt trước vào `main` nguyên vẹn thì lượt CI của đợt kế vẫn dùng được.
   - PR đã Đạt thì người làm không tự lấy `main`. TL gỡ xung đột trong đợt; chỉ trả về khi phải viết lại mã, và chỉ sau khi đợt đang chờ đã vào `main`, để lấy `main` đúng một lần.
   - Thứ tự CI tự động: P-C56.

   Đây là lệnh gộp thường trực của chủ dự án cho PR đã Đạt ở commit cuối, CI xanh, không còn câu hỏi cho chủ dự án. PR còn câu hỏi, PR còn đỏ ở ca Windows, PR Dừng vá thì để chủ dự án quyết. TL đọc báo cáo duyệt trước khi gộp, không chỉ dựa vào lệnh.
3. **Đóng phiếu, mở phiếu hết chặn**, viết hoặc tách phiếu mới trong phạm vi kế hoạch đợt đã có.
4. **Mô phỏng:** kiểm bằng chứng, sửa phiếu, ghi «đã duyệt» hoặc «cần vòng 2», đóng PR mô phỏng (giữ nhánh).
5. **Báo cáo định kỳ và PR chờ TL** (`hang_viec.py gop` in dòng CHỜ TL ở đầu; kể cả hai sổ `so.md` của [ra-soat-dinh-ky.md](ra-soat-dinh-ky.md)): đối chiếu, trả lời câu kỹ thuật bằng Quyết định TL, để lại câu của chủ dự án. Câu chữ chủ dự án đã chốt ở `so.md` của [ra-soat-chu-viet.md](ra-soat-chu-viet.md): gom vào `vi.json` bằng một PR riêng, nhiều nhất mỗi ngày một lần.
6. **Nhãn:** `hang_viec.py nhan` cho mọi PR đang mở, sau khi gộp và trả lời PR: sửa chỗ phiên trước quên và nhãn CI đã cũ. **Trang Phiếu việc** cập nhật theo repo. Báo chủ dự án ngắn gọn: đã gộp gì, kẹt gì, câu nào chờ chủ dự án.
