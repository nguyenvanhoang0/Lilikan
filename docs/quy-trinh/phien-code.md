# Lilikan · Quy trình một phiên viết mã

- **Tạo lúc** 2026-12-03 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [AGENTS.md](../../AGENTS.md) (dẫn tới đây); [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §8 (bản này là dạng làm được của bảng đó). Cập nhật 05/12: đọc miền hỗ trợ trước khi sửa (mục 2), sửa sau khi duyệt theo nhóm bất biến (mục 6).
- **Bản sửa của** Không có.

Áp dụng cho mọi tài khoản (Claude và AI khác). Mục tiêu: không sửa chồng, không lệch hợp đồng, phiên sau bắt đầu được từ trạng thái đã xác nhận.

## 1. Bắt đầu

```sh
git fetch origin && git switch main && git pull --ff-only
git switch -c lam/<mã-phiếu>-<mô-tả-ngắn>
bash tools/setup_env.sh   # chỉ khi phiếu cần build hoặc chạy bộ thử; phiếu chỉ sửa docs/ thì bỏ qua
```

- **Khai báo nhận phiếu ngay sau bước 0** (quyết định 19/12 của chủ dự án; trước đó người làm chỉ báo khi đẩy mã, TL sửa phiếu mà không biết phiếu đã có người làm, ví dụ #399, #400 nộp kế hoạch theo phiếu cũ). Cổng `--gate bat-dau` đạt thì làm ngay, **trước khi đọc tài liệu, dựng môi trường hay viết mã**:
  1. Kiểm chưa ai nhận: `gh pr list --state open --search "<mã-phiếu> in:title"`. Đã có PR mở và đang có người làm (commit hoặc dòng báo đang làm trong 1 giờ qua) thì dừng; không còn ai làm thì nhận tiếp bằng bước `tiep-tuc`, dù ai mở (29/12, [lam-tu-dong.md](lam-tu-dong.md) mục 4). PR tiêu đề bắt đầu `[Mô phỏng]` không tính là nhận ([mo-phong-phieu.md](mo-phong-phieu.md)): đọc báo cáo trong đó rồi nhận bình thường; TL đóng PR mô phỏng. PR nhãn `tu-dong` (tiêu đề `[Tự động] …`) hoặc `tự động II` (tiêu đề `[Tự động II] …`) là của người làm tự động ([lam-tu-dong.md](lam-tu-dong.md)) và tính là đã nhận. Rồi chạy `python3 tools/phieu_pr_mo.py --nhan <mã-phiếu>`: mã thoát 2 nghĩa là một PR khác (thường là PR TL) đang sửa tệp phiếu này, chờ PR đó gộp rồi mới nhận, để không làm theo bản phiếu cũ (21/12); mã thoát 3 thì kiểm tay danh sách tệp của các PR mở.
  2. Tạo nhánh, commit đầu chỉ đổi tệp phiếu: trạng thái `dang_lam`, tên tài khoản ở trường **Nhận**.
  3. Đẩy nhánh và mở **PR nháp** tiêu đề `<mã-phiếu> · <kết quả>`, thân PR theo mẫu (Tiến độ còn trống). Mở xong tìm lại một lần: có PR khác cùng mã thì làm theo [duyet-pr.md](duyet-pr.md) mục 9. Phiếu Cơ chế dùng chính PR này để nộp kế hoạch (§2).
  4. Từ lúc này mọi thay đổi của TL cho phiếu đi qua bình luận trên PR, không sửa tệp phiếu trên `main` ([phieu-viec.md](phieu-viec.md) Sửa phiếu đã có người nhận).

  **Tiếp tục phiên** (`tiep-tuc`) và **sửa theo góp ý** (`sua-gop-y`): sau bước 0, bình luận một dòng lên PR «Tiếp tục phiên · <tài khoản>» hoặc «Đang sửa theo góp ý vòng N · <tài khoản>» trước khi sửa, để TL và người duyệt biết PR đang có người làm.
- Kiểm phiếu cần có trước đã `xong`. Chưa xong thì dừng, báo `bi_chan`.
- **Kiểm điều kiện trước khi đọc** (08/12): `python3 tools/check_phieu_doc.py --gate bat-dau <mã-phiếu>` (bước khác xem [mục lục theo bước](muc-luc-doc-theo-buoc.md), Bước 0). Có dòng DỪNG thì không đọc tài liệu, không dựng môi trường, chỉ báo lý do.
- **Đọc theo Mục lục đọc của phiếu** (08/12): đọc mục lục của bước (`--print-step bat-dau`) và của phiếu (`python3 tools/check_phieu_doc.py --print <mã-phiếu>`). Lệnh in đúng N mục, mỗi mục là một phần của tệp (mục, khối, dòng bảng), không phải cả tệp. Đọc đủ N/N mục trước khi sửa; không mở cả tệp tài liệu chỉ để tìm. Cần thêm một phần ngoài mục lục thì ghi phần đó và lý do vào Bàn giao. Ghi "Đã đọc N/N" vào Bàn giao.
- **Phiếu UI/UX** (quyết định 08/12): phiếu có dấu **UI/UX** ở dòng đầu, hoặc có Phạm vi sửa chạm màn hình, thành phần, token, chữ giao diện hay tương tác của tác giả (`app/src/app/`, `app/src/lib/ui/`, `app/src/lib/features/`, phần hiển thị của `app/src/lib/editor/`).
  - Không tính là UI/UX (quyết định 09/12): phiếu chỉ đọc khóa chữ TL đã thêm sẵn, hoặc chỉ nối hành vi vào thành phần có sẵn mà không đổi hiển thị. Phiếu ghi rõ dòng "Không phải phiếu UI/UX" ở mục Quyết định của TL; không có dòng đó thì theo quy tắc trên.
  - Khi **không** ở chế độ khung tạm (xem dưới): chỉ nhận khi tài khoản là **Claude mở được canvas gốc** «Lilikan · Thiết kế UI/UX» (https://claude.ai/artifact/HUP2DT6F7em9yheN7BmP42). Không mở được thì dừng, không nhận phiếu, báo chủ dự án. **Đang ở chế độ khung tạm thì quy tắc này không áp dụng**: không mở được canvas không phải lý do dừng ở bước 0.
  - **Canvas là chuẩn** về bố cục, kích thước, chữ, màu, trạng thái và tương tác. Đọc bảng trên canvas (bản hiện hành), không chỉ bản sao `docs/thiet-ke/`; hai bên khác nhau thì theo canvas và ghi chỗ khác vào Bàn giao. Các bảng trong canvas khác nhau thì theo A0 và A1.2 như `docs/thiet-ke/README.md`. Canvas trái đặc tả hiện hành về dữ liệu hay hành vi thì ghi câu hỏi cho chủ dự án, không tự chọn.
  - Ca nghiệm thu bắt buộc: ảnh chụp từng màn và trạng thái đặt cạnh bảng canvas tương ứng, kèm danh sách chỗ lệch còn lại và lý do; lệch không có lý do là chưa xong.
  - **Phiếu thiết kế trên canvas** (dấu «UI/UX (thiết kế trên canvas)», P-T08…P-T21; quyết định 16/12): tài khoản nào cũng nhận và vẽ mẫu, Claude 1 tổng hợp; đọc mục lục bước `thiet-ke` thay `bat-dau`; quy tắc ở [thiet-ke-man.md](thiet-ke-man.md).
  - **Chế độ khung tạm** (quyết định 11/12 của chủ dự án; chỉ còn một tài khoản Claude, hạn mức dành cho gộp PR, phiếu nháp và việc cần canvas). **Mọi** phiếu UI/UX và lượt sửa UI đều nhận được bằng khung tạm, tài khoản không mở được canvas cũng được nhận, dựng từ bản sao `docs/thiet-ke/bang/*.dc.html` (sửa 13/12, chủ dự án: trước đó chỉ phiếu có dòng "Khung tạm" ở mục Quyết định của TL, làm bước 0 dừng nhầm ở phiếu chưa có dòng). Dòng "Khung tạm" ở phiếu vẫn nên có để chỉ đúng bảng bản sao cần dựng, nhưng thiếu dòng không làm phiếu bị chặn: khi đó dùng các bảng phiếu nêu ở phần Thiết kế hoặc Phạm vi; không xác định được bảng nào thì dừng phần hình và hỏi TL, không dừng cả phiếu. Hết hiệu lực khi chủ dự án báo bằng bình luận hoặc PR TL (đổi hằng `KHUNG_TAM` ở `tools/check_phieu_doc.py`); PR đã mở giữ chế độ lúc phiếu mở.
    - Ghi vào Bàn giao phiên bản canvas của bản sao đã dùng ([README thiết kế](../thiet-ke/README.md)). Chỗ bản sao thiếu hoặc khó hiểu: chọn cách hẹp nhất, ghi câu hỏi, không đoán thêm.
    - **Bám cấu trúc thiết kế (11/12, chủ dự án).** AI nhận việc theo khung tạm cố gắng dựng UI có **cấu trúc giống bản sao thiết kế nhất có thể**: cùng cây khối (vùng, thứ tự, lồng nhau, số lượng khối), cùng tên thành phần và nhãn chữ, cùng kích thước, khoảng cách, màu và chữ đọc được từ bản sao (qua token, không số cứng), cùng trạng thái và tương tác. Không bớt khối, không gộp hay tách khối, không đổi thứ tự, không thêm khối ngoài bản sao cho đẹp. Trước khi viết mã, lập bảng khối của bản sao (tên khối, cha, kích thước, token) rồi dựng theo bảng; sau khi dựng, đối chiếu từng hàng với mã. Chỗ không thể giống thì ghi vào Bàn giao dưới tiêu đề **Chỗ lệch bản sao**: khối, bản sao ghi gì, mã làm gì, vì sao.
    - Nghiệm thu cấu trúc, chức năng, token, trạng thái, bàn phím. Không đòi ảnh đặt cạnh canvas; nên đính ảnh chụp vào PR bằng tệp trong repo (tên tiếng Anh), không dùng trang riêng tư.
    - Mỗi chỉ tiêu hình học đo được (kích thước, vị trí, không chồng, không tràn) có một ca Playwright đo. Lỗi hình học người duyệt đã tìm ra thì ca đo chạy đỏ trước khi sửa.
    - Gộp được khi CI xanh ([duyet-pr.md](duyet-pr.md) §1), duyệt mã Đạt và ca đo xanh. Phần hình ghi thành một tệp mới `docs/phat-trien/no-hinh/<mã phiếu>.md` theo [mẫu](../phat-trien/no-hinh/README.md): phiếu, PR, phiên bản canvas của bản sao, chỗ chưa đối chiếu. Không thêm dòng vào sổ cũ (24/12: mỗi phiếu một tệp để các PR không xung đột nhau).
    - **Ô Người kiểm về hình (16/12, chủ dự án).** Ở phiếu UI/UX gộp theo khung tạm, ô **Người kiểm:** chỉ để xem hình trên Windows không chặn `xong`. Khi đóng, TL để ô chưa tick (AI không tick) và ghi ngay dưới ô một dòng «Chuyển sang nợ hình (quyết định 16/12 của chủ dự án)»; dòng nợ hình của PR là nơi theo dõi, chủ dự án hoặc lượt duyệt lô xem sau. Không áp cho ô Người kiểm về hành vi (gõ IME, kéo cửa sổ, hiệu năng, chạy lặp CI), những ô đó vẫn theo [phieu-viec.md](phieu-viec.md) (`xong`).
    - Tài khoản Claude duyệt nợ hình theo lô khi còn hạn mức. Lỗi tìm ra thành phiếu sửa hình, không tính là lỗi Chặn của PR đã gộp, trừ mất hoặc hỏng dữ liệu.

## 2. Trước khi sửa

- Tìm thứ có sẵn để dùng lại: kiểu trong `crates/lilikan-core/src/common`, thành phần trong `app/src/lib/ui`, lệnh trong `hop-dong/lenh_nen_v0.toml`.
- Liệt kê thư mục sẽ chạm; đối chiếu [SO_HUU.toml](../../SO_HUU.toml). Ngoài làn của phiếu thì dừng lại, hỏi người duyệt hoặc tách phiếu.
- Đọc mục **Miền hỗ trợ** của phiếu. Mã phủ đúng miền đó; ca ngoài miền ghi thành câu hỏi ở Bàn giao.
- **Phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch** (08/12, [phieu-viec.md](phieu-viec.md) Phiếu Cơ chế). Mở PR nháp chỉ có một bình luận kế hoạch, không có mã:
  - bất biến của phiếu nói lại bằng lời của mình, mỗi dòng kèm ví dụ số;
  - danh sách ca đỏ, mỗi ca ứng với một ô của Bảng ca, cách làm cho ca đó đỏ trên mã hiện tại;
  - chỗ nghi ngờ hoặc hai cách hiểu.

  Chủ dự án hoặc người duyệt trả lời trên PR rồi mới viết mã. Kế hoạch ngắn, khoảng 300–500 chữ. Ngoại lệ (chủ dự án 22/12, mở rộng 29/12): phiên làm theo [lam-tu-dong.md](lam-tu-dong.md) mục 5 viết mã ngay, không nộp kế hoạch, vì phiếu Cơ chế chỉ nhận khi mô phỏng đã duyệt.

  **Kế hoạch chỉ duyệt một lượt** (quyết định 09/12, sau P-B16 hai lượt duyệt kế hoạch tốn như một vòng duyệt mã). Kết quả chỉ có hai: "Xác nhận kế hoạch", hoặc "Xác nhận kế hoạch kèm điều kiện" với danh sách điều kiện. Không nộp lại kế hoạch, không duyệt kế hoạch lượt hai. Người làm thực hiện điều kiện ngay trong phiên viết mã (ca đỏ trước) và ghi từng điều kiện vào Bàn giao; vòng 1 coi điều kiện chưa làm là lỗi Chặn có căn cứ. Câu hỏi cho chủ dự án trong lượt duyệt: TL trả lời trên PR; chỉ câu trả lời làm đổi bất biến mới cần TL sửa phiếu, người làm vẫn đi tiếp, không duyệt lại kế hoạch.

## 3. Trong phiên

- Làm theo ca dùng, từ hợp đồng vào trong: kiểu và lệnh → ca dùng → lưu trữ → bộ thử. Giao diện nối adapter theo hợp đồng; adapter mẫu và thật trả cùng kiểu.
- Mã, số, tên lấy từ danh mục (`danh_muc_ma.toml`, `tham_so_mac_dinh.toml`, `loi.toml`). Không đặt hằng mới trong mã.
- Theo [quy-uoc-ma.md](quy-uoc-ma.md): định danh tiếng Anh theo bảng từ, chú thích tiếng Việt, chữ giao diện qua `t()`.
- Mỗi hành vi mới có bộ thử gần nó. Mô-đun có ba bộ thử: chạy một mình, phụ thuộc tắt, kết hợp. **Ca giao diện mới chạy lặp 10 lần tại máy trước khi nộp** (chủ dự án chốt 31/12 08:03): `pnpm test <tệp> -g "<tên ca>" --repeat-each=10`. Đỏ một lần là ca chập chờn, sửa ca trước khi nộp; ghi «10/10» vào mục Kiểm. **Phiếu nối màn có ít nhất một ca so cầu mẫu với lõi thật** (31/12): cùng một chuỗi lệnh, bản trả của cầu mẫu và của lõi (qua bộ thử Rust ghi ra tệp mẫu, hoặc IPC thật) phải khớp hình dạng và mã lỗi. Màn chạy đúng trên cầu mẫu không chứng minh nó đúng trên kho thật. **Bộ thử Rust đọc tệp trong `app/`** (tệp mẫu dùng chung) thì thêm đúng một dòng tên tệp đó vào `tools/ci_scope.sh`, phiếu nào cũng được phép; thiếu thì job Hợp đồng đỏ ở `test_app_files_read_by_rust_are_listed` (31/12, ba PR đã gặp). Chạy `python3 -m unittest tools.test_ci_scope` trước khi nộp.
- **PR làm một tệp ngắn đi** khiến Mục lục đọc của phiếu khác trỏ ra ngoài tệp (`check_phieu_doc.py` đỏ): sửa đúng số dòng đó trong phiếu kia, ghi một dòng ở Bàn giao, không chờ TL (2/1).
- Gặp chỗ đặc tả chưa nói: chọn cách hẹp nhất, ghi câu hỏi vào mục Bàn giao của phiếu.
- **Không mở lại mã của phiếu đã gộp** (quyết định 14/12, để giảm ngữ cảnh đọc lặp). Dùng mục **Điểm nối** của phiếu, chữ ký công khai, bộ thử của phần đó và Bàn giao của phiếu trước. Tìm bằng `rg` theo tên hàm và đọc đúng đoạn cần, không mở cả tệp. Chỉ mở thân hàm khi một trong ba điều đúng: tài liệu và Điểm nối không đủ để giải quyết vấn đề; ca đỏ trỏ vào đó; phiếu chính là sửa mã đó. Khi mở thì ghi một dòng vào Bàn giao: tệp và lý do, cùng chỗ với phần đọc ngoài mục lục.
- **Ca đỏ trước, sửa sau.** Mỗi ca của Bảng ca (hay ca tái hiện của người duyệt) chạy đỏ trên mã cũ trước khi sửa, và phải thật sự chạm điểm ngắt hay thứ tự nó nói tới (kiểm bằng đồng hồ, điểm ngắt điều khiển được của [P-A14](../phieu/P-A14-dong-ho-va-diem-ngat-cho-bo-thu-rust.md), [P-B19](../phieu/P-B19-dong-ho-va-giu-lenh-cho-bo-thu-giao-dien.md)). Ca xanh ngay từ đầu không chứng minh gì. Ngoại lệ: ô mà mã cũ đã cho đúng kết quả bắt buộc (ví dụ "đóng êm → `clean` không đổi") là **ca hồi quy**: ghi rõ "hồi quy, xanh trên mã cũ" trong kế hoạch và bộ thử; mỗi bảng ca vẫn phải có ít nhất một ô đỏ thật (quyết định 09/12, duyệt kế hoạch #113).
- **Kiểm nhanh khi đang sửa:** `python3 tools/quick_check.py` chỉ chạy bộ kiểm của vùng đã đổi so với `origin/main`, đầu ra rút gọn. Bộ đầy đủ chạy một lần ở mục 4.

### Mốc dừng cứng

Quyết định 08/12, sau phân tích phiên làn B: phiên làm bốn phiếu liền tốn 133,8M token, bằng 52% số đo; ngữ cảnh cuối phiên lên 330–369k, gấp 2,2–2,5 lần ngưỡng khi đó (150k). Chủ dự án nới ngưỡng lên 400k đến 500k ngày 1/1/2027 14:19: phiếu nay to hơn, dừng ở 150k làm một phiếu phải qua bốn, năm phiên.

- **Một phiên chỉ một phiếu, hoặc một lượt sửa của một PR.** Xong thì kết thúc phiên; việc kế mở phiên mới.
- **Dừng khi gặp một trong ba mốc:** ngữ cảnh khoảng **400k đến 500k** token (con số này thay cho 150k còn ghi trong prompt đã dán từ trước; mô hình có cửa sổ ngữ cảnh nhỏ hơn thì dừng khi sắp đầy); cùng một họ lỗi (cùng bất biến, cùng bộ thử) sửa tới lần thứ 3; sắp chạm hạn mức. Khi dừng: đẩy nhánh, mở hoặc giữ PR nháp, tick Tiến độ, ghi chỗ đang vướng vào Bàn giao. Dừng giữa chừng thì phiếu giữ `dang_lam` và PR giữ nháp; không ghi `cho_duyet` hay «chờ duyệt» vào phiếu hoặc Bàn giao.
- Họ lỗi lần thứ 3 không sửa tiếp trong phiên mới: ghi bất biến nghi bị thiếu vào Câu hỏi cho chủ dự án. Đây là dấu hiệu phiếu thiếu bất biến, không phải thiếu thời gian.

## 4. Trước khi kết thúc

Tự duyệt diff theo [duyet-pr.md](duyet-pr.md) (đủ danh sách, như người duyệt vòng 1) và rà: mã chết, biến thể thành phần trùng, CSS toàn cục, đường gọi cũ, adapter mẫu còn trong luồng thật, cấu hình tạm. Thêm bốn câu tự kiểm, rút từ nguyên nhân các vòng sửa đợt đầu:

- Đã đọc **mọi** quyết định của chủ dự án trên PR và phiếu (theo commit hay bình luận, không lọc theo giờ)?
- Mỗi ca đỏ có thật sự đỏ trên mã cũ, và chạm đúng điểm ngắt hay thứ tự nó nói tới?
- Đã sửa ở gốc (bất biến), hay chỉ vá đúng ca người duyệt nêu?
- Có hành vi đã chốt ở đặc tả mà mục lục đọc dẫn tới mà mã chưa làm?

Tự kiểm tới **độ sâu theo hạng** của phiếu ([duyet-pr.md](duyet-pr.md) §7, Hạng phiếu): Thẳng, Thường tới L2; Cơ chế, Đầu nhóm tới L3 (mỗi ô Bảng ca có bộ thử, cộng ca kề bên).

Rồi chạy bộ kiểm đầy đủ, một lần:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
python3 docs/phat-trien/sqlite/kiem_tra.py
python3 docs/phat-trien/hop-dong/kiem_hop_dong.py
python3 tools/check_boundaries.py   # và mọi tools/check_*.py khác
# khi đã có app/: cd app && pnpm run check && pnpm run lint && pnpm run format:check
git status   # kiểu TS trong app/src/lib/types/gen thay đổi thì commit cùng
```

Tệp sinh (`app/src/lib/types/gen/`, `app/src/lib/bridge/gen/`) đổi theo lệnh, kiểu hay tham số mà phiếu thêm: commit cùng PR, không tính là sửa ngoài phạm vi, không cần ghi lý do (quyết định 09/12, duyệt kế hoạch #119). Không sửa tay các tệp này.

Giao diện có đổi: chụp màn hình trạng thái thường, rỗng, lỗi và cửa sổ hẹp, đính vào PR.

## 5. Bàn giao

- Điền mục Bàn giao của phiếu theo khung trong [phieu-viec.md](phieu-viec.md): tối đa khoảng 400 chữ, chỉ trạng thái hiện tại, có dòng Tiêu hao (% hạn mức 5 giờ trước → sau, số phiên, ngữ cảnh cao nhất). Lịch sử các vòng sửa ghi ở bình luận PR, không chép vào phiếu.
- **Một nguồn:** thân PR dẫn tới Bàn giao, không chép lại. Không sửa `docs/phieu/README.md` (bảng sinh tự động).
- Đổi trạng thái `cho_duyet` ở dòng đầu tệp phiếu, mở PR vào `main` theo mẫu. Một PR một phiếu.
- **Phiếu `cho_duyet` thì PR phải sẵn sàng duyệt, không nháp** (quyết định 14/12, sau PR #221: phiếu ghi chờ duyệt nhưng PR còn nháp nên người duyệt dừng ở cổng `duyet-1`). Phiên Claude Code mở PR nháp theo mặc định: trước khi kết thúc, đổi PR sang sẵn sàng duyệt (`gh api -X POST repos/<owner>/<repo>/pulls/<số>/ccr/ready_for_review`; `gh pr ready` không chạy được ở phiên Claude Code). Phiên đã kết thúc mà PR còn nháp trong khi phiếu `cho_duyet`: TL hoặc chủ dự án chuyển, người duyệt không tự chuyển. CI đầy đủ chỉ chạy từ lúc PR rời trạng thái nháp, không cần đẩy thêm commit.
- **Không commit chỉ để ghi kết quả CI.** Kết quả CI hiện ngay trên PR; cần ghi chú thì viết bình luận PR. Mỗi commit thêm hủy lượt đang chạy và chạy lại từ đầu.
- Không gộp PR của chính mình. Không đẩy thẳng `main`. PR TL và PR chỉ bổ sung tài liệu hoặc quy trình gộp không cần chờ CI xanh ([duyet-pr.md](duyet-pr.md) §8, "Gộp PR TL, tài liệu và quy trình").

## 6. Sửa sau khi duyệt

Áp dụng cho bản sửa **lỗi Chặn**. Mục Nên sửa và Gợi ý sửa bình thường.

Chỉ đọc **báo cáo duyệt mới nhất** cùng các bình luận quyết định của chủ dự án, không đọc lại các vòng cũ (báo cáo mới đã có bảng trạng thái lỗi vòng trước):

```sh
gh pr view <số PR> --json reviews,comments --jq '[.reviews[-1].body] + [.comments[] | select(.author.login=="nguyenvanhoang0") | .body] | .[]'
```

1. **Liệt kê bất biến trước khi sửa.** Với lỗi chạm một cơ chế, ghi các bất biến cơ chế đó phải giữ, ví dụ của P-A01 là năm trạng thái tệp: mới, hợp lệ, lạ, migration lỗi, đang phục hồi. Mỗi bất biến có đúng một bộ thử. Sửa theo nhóm bất biến, không sửa từng ca một.
2. **Ca kề bên.** Bộ thử của mỗi lỗi Chặn phủ cả các ca kề bên trên từng trục của Bảng ca hay của bất biến (lùi một bước, tiến một bước), không chỉ đúng ca được báo. Ví dụ sửa vị trí theo đoạn thì thử cả đoạn rỗng, ký tự surrogate, cuối đoạn. Đợt đầu, A09, B12, B15 đều mất thêm một vòng vì bản sửa chỉ phủ đúng ca được báo.
3. **Ca tái hiện thành bộ thử hồi quy.** Ca "đầu vào X → được Y, đáng lẽ Z" của người duyệt trở thành bộ thử và phải **đỏ** trên mã trước khi sửa (ghi lệnh chạy và kết quả vào Bàn giao), rồi xanh sau khi sửa.
4. **Không tự thêm cơ chế** ([duyet-pr.md](duyet-pr.md) §7, Bản sửa không tự mở rộng).
5. **Phản hồi từng mục.** Mỗi lỗi Chặn có một dòng trả lời: đã sửa ở commit nào, bộ thử nào chứng minh, hoặc phản biện kèm lý do.

## 7. Sửa lỗi sau khi gộp

Áp dụng khi phiếu đã `xong` mà mã của nó có lỗi tái hiện được (bước `sua-loi`). Khác §6: không có báo cáo duyệt của PR đang mở. Quyết định 15/12, theo cách đã làm ở P-M14 và P-B37:

1. **Thuộc phiếu nào.** Thuộc phiếu `xong` đã đưa mã đó vào. Nhánh `lam/<mã-phiếu>-sua-<mô-tả>`, một PR một lỗi, sửa trong phạm vi của phiếu gốc. Lỗi cần Bất biến hay Bảng ca mới, chạm phần ngoài phạm vi, hoặc ước quá cỡ S thì không sửa dưới phiếu gốc: TL mở phiếu mới, ghi phiếu gốc ở Cần có trước.
2. **Trạng thái phiếu gốc.** Giữ `xong`, không đổi ô Nghiệm thu. Người làm thêm một dòng **Sửa sau gộp** vào Bàn giao phiếu gốc, trong cùng PR sửa: lỗi, số PR, ca đỏ đã thêm. Phiếu đóng không còn dòng sửa nào ngoài dòng này.
3. **Duyệt.** PR sửa đi qua duyệt như mọi PR ([duyet-pr.md](duyet-pr.md)), theo Hạng của phiếu gốc; không có đường gộp thẳng. Ca tái hiện phải đỏ trên mã cũ trước khi sửa (§6 mục 3). Cổng `--gate duyet-1|duyet-2|sua-gop-y` nhận phiếu `xong` khi nhánh đang checkout là `lam/<mã-phiếu>-sua-…`; nhánh khác tên thì cổng DỪNG vì phiếu không còn `cho_duyet`. PR sửa không có bước `dong-phieu`, vì phiếu gốc không đổi trạng thái. Chỉ PR chỉ sửa tài liệu của TL mới theo quy tắc gộp tài liệu.

## Khi hai phiếu cần cùng một thay đổi chung

Người làm trước mở phiếu `TL` nhỏ cho thay đổi chung (kiểu, lệnh, thành phần UI chung), gộp trước; phiếu sau rebase lên `main`. Không sửa cùng một tệp hợp đồng ở hai nhánh song song.
