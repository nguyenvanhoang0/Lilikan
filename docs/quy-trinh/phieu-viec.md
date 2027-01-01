# Lilikan · Quy trình phiếu việc

- **Tạo lúc** 2026-12-03 16:45 (UTC+07:00)
- **Ảnh hưởng đến** [docs/phieu](../phieu/README.md) (mọi phiếu theo mẫu này); [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §7 Phiếu việc tối thiểu (bản này là dạng dùng được của bảng đó). Cập nhật 05/12: mục **Miền hỗ trợ** và câu hỏi cho chủ dự án. Cập nhật 08/12: **Mục lục đọc** thay mục Đọc, kiểm bằng [tools/check_phieu_doc.py](../../tools/check_phieu_doc.py); tối 08/12: dấu **Cơ chế**, **UI/UX**, **Hạng** phiếu, Bàn giao gọn, quyết định của TL có ví dụ số, bảng phiếu sinh tự động.
- **Bản sửa của** Không có.

Một phiếu là một kết quả quan sát được, làm xong trong một đến vài phiên, ra một PR. Phiếu ghi đủ để người nhận không phải đọc thêm ngoài các mục phiếu chỉ tới.

## Mã và vị trí

- Tệp `docs/phieu/P-<làn><số>-<mô-tả>.md`, ví dụ `P-A03-vong-ghi-ban-van.md`. Làn theo [SO_HUU.toml](../../SO_HUU.toml): A, B, C, D, TL. Tiền tố tệp: `P-A`, `P-B`, `P-C`, `P-D` theo làn; `P-M` (mô-đun, làn D); `P-T` (tài liệu, thiết kế, thảo luận, làn TL).
- **Dãy P-E** (chủ dự án 25/12 07:51): mã `P-B` đã dùng tới P-B99, phiếu giao diện và adapter viết sau đó lấy `P-E01`, `P-E02`… Dòng đầu phiếu vẫn ghi **Làn** B, sửa trong thư mục của làn B. Mã B còn trống (P-B46, P-B47, P-B49, P-B50, P-B56) giữ cho các phiếu đã dự kiến.
- **Dãy P-F** (TL 29/12): mã `P-E` hết ở P-E99; phiếu giao diện và adapter viết sau đó lấy `P-F01`, `P-F02`… Dòng đầu phiếu vẫn ghi **Làn** B.
- **Dãy P-G** (TL 29/12): mã `P-A` hết ở P-A99; phiếu lõi viết sau đó lấy `P-G01`, `P-G02`… Dòng đầu phiếu vẫn ghi **Làn** A.
- **Dãy P-W, Làn W** (chủ dự án 28/12 22:39): trang web giới thiệu và tải app. Mã web ở kho riêng `lilikan-`; quy tắc, chia chặng và cách mở PR ở [docs/web](../web/README.md).
- **Dãy P-K** (TL 28/12): mã `P-M` hết ở P-M99 vì công cụ chỉ nhận hai chữ số; phiếu mô-đun viết sau đó lấy `P-K01`, `P-K02`… Dòng đầu phiếu vẫn ghi **Làn** D. **Làn gấp P-U** (chủ dự án 1/1 23:20): việc phải làm trước mọi phiếu khác (tác giả mất chữ, mất dữ liệu, không mở được app, `main` đỏ, CI nghẽn làm mọi phiếu chậm) lấy `P-U01`, `P-U02`…; dòng đầu phiếu vẫn ghi **Làn** thật. Phiếu cũ trở thành gấp thì giữ mã, thêm dòng `- **Gấp** (ngày): lý do` ngay dưới Cần có trước. Mỗi lúc nhiều nhất khoảng năm phiếu gấp **nhận được ngay**.
- Trạng thái và người nhận chỉ ghi ở dòng đầu tệp phiếu; người nhận đổi trong cùng PR làm phiếu. Bảng ở [docs/phieu/README.md](../phieu/README.md) sinh tự động (`check_phieu_doc.py --fix`), PR của phiếu không sửa README. Xem trạng thái: `python3 tools/check_phieu_doc.py --status`.

## Trạng thái

`cho` (chưa đủ phụ thuộc) → `san_sang` (đủ phụ thuộc, có mục **Miền hỗ trợ**; phiếu **Cơ chế** có thêm Bất biến và Bảng ca) → `dang_lam` (ghi tài khoản nhận) → `cho_duyet` (đã mở PR) → `xong` (PR đã gộp **và** mọi ô Nghiệm thu đã tick, hoặc ô còn lại có lý do ghi ngay dưới ô và đã chuyển sang phiếu khác hay Người kiểm có tên; ô Người kiểm chỉ xem hình của phiếu UI/UX khung tạm tính là đã chuyển sang nợ hình, xem [phien-code.md](phien-code.md) §1). Bàn giao cập nhật lúc gộp: bỏ dòng «Còn mở» đã hết, ghi mã gộp. Phiếu bị chặn ghi `bi_chan` kèm lý do và phiếu cần có trước.

## Trang quản lý phiếu

Trường **PR** của phiếu trên trang là số PR **của người làm** (PR nháp hoặc PR mã của phiếu), vì prompt các giai đoạn điền số này vào lời giao cho người duyệt. Không ghi số PR của TL đã tạo hay sửa phiếu (11/12: P-A21 và P-D05 bị ghi #148, PR TL tạo phiếu, nên prompt duyệt kế hoạch trỏ sai PR). Phiếu chưa có PR của người làm thì để trống; nhắc tới PR TL ở cột ghi chú. Khi người làm mở PR nháp, ghi số PR đó và tài khoản nhận cùng lượt cập nhật trang.

## Sửa phiếu đã có người nhận

Quyết định 19/12 của chủ dự án. Người làm khai báo nhận phiếu bằng PR nháp ngay sau bước 0 ([phien-code.md](phien-code.md) §1), nên trước khi sửa một tệp phiếu TL chạy `gh pr list --state open --search "<mã-phiếu> in:title"`:

- **Không có PR mở, hoặc chỉ có PR `[Mô phỏng]`** ([mo-phong-phieu.md](mo-phong-phieu.md)): sửa tệp phiếu trên `main` qua PR TL như thường; với PR mô phỏng thì làm theo mục 4 của tệp đó.
- **Có PR mở** (đang làm hoặc đang duyệt): không sửa tệp phiếu trên `main` (`--fix` đụng tới thì khôi phục). Đăng **Quyết định TL** lên PR đó, nêu từng điểm đổi; người làm ghi vào tệp phiếu trong nhánh và Bàn giao. Đổi lớn tới mức kế hoạch đã duyệt không còn đúng thì ghi rõ «nộp lại kế hoạch» hoặc dừng PR và báo chủ dự án.
- Cập nhật trang quản lý phiếu cùng lượt: tài khoản nhận, số PR, trạng thái `dang_lam` ngay khi PR nháp mở.

**Sửa phiếu song song với người làm** (chủ dự án đồng ý 21/12 10:20, sau khi #514, #520 sửa P-M22, P-M26, P-M27, P-B44 lúc đã có PR #515, #516, #517, #519 mở):

1. **Kiểm bằng công cụ, hai lần.** TL chạy `python3 tools/phieu_pr_mo.py --tl` ngay trước commit và **ngay trước lệnh gộp** PR TL, không dựa vào lần kiểm đầu đợt. Mã thoát 2: bỏ tệp phiếu đó khỏi PR TL (`git checkout origin/main -- <tệp>`) và đăng Quyết định TL lên PR của người làm. Mã thoát 3 (không gọi được GitHub): kiểm tay bằng `gh api repos/<owner>/<repo>/pulls?state=open`, không coi là đạt.
2. **PR TL nhỏ, gộp nhanh.** Phần sửa tệp phiếu đi một PR chỉ có tài liệu, gộp ngay khi kiểm đạt (duyet-pr.md §8, Gộp PR TL). Phần `danh_muc_ma.toml`, `lenh_nen_v0.toml`, `loi.toml`, tệp sinh đi PR riêng, gộp theo điều kiện «PR danh mục của TL» ở duyet-pr.md §8 (mọi job khác xanh, Windows chỉ được đỏ ở nhóm ca chập chờn đã biết, không chạy lại). Mỗi PR chỉ gom phiếu của một nhóm việc.
3. **Vẫn trùng** (PR người làm mở trước khi PR TL gộp): bản phiếu người làm đã nhận là bản làm việc của vòng đó. Khi lấy `main` vào nhánh mà tệp phiếu xung đột, giữ dòng trạng thái, Tiến độ, Bàn giao và Quyết định TL đã ghi của nhánh, phần còn lại lấy theo `main`. TL đăng Quyết định TL xếp **từng điểm mới** vào «làm ngay ở vòng này» hoặc «để phiếu sau» (ghi phiếu nhận). Mặc định «để phiếu sau», trừ lỗi Chặn; PR chưa nộp mã duyệt vòng 1 thì TL có thể xếp «làm ngay» khi kế hoạch đã duyệt vẫn đúng.
4. **Báo cáo định kì và mô phỏng.** Mục trỏ vào phiếu đang có PR mở đi thẳng thành Quyết định TL trên PR đó, không vào PR sửa phiếu trên `main`. Khi tổng hợp, TL ghi phiếu nào đang có PR và kiểm lại ngay trước khi sửa (mục 1).

## Mẫu

```markdown
# P-XNN · <Kết quả quan sát được>

- **Làn** A · **Bước** S1 (15 §4 / Chia nhóm §11) · **Cỡ** S/M · **Hạng** Thẳng/Thường/Cơ chế/Đầu nhóm/TL · **Dấu** Cơ chế (N…), UI/UX (bỏ nếu không có) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** P-…; **Mở khóa** P-…

## Mục lục đọc

**N mục · khoảng X chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-XNN`; không mở cả tệp. Đọc đủ N/N mục trước khi sửa, ghi "Đã đọc N/N" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/….md` | <tiêu đề> › khối <chữ đậm đầu> | (--fix điền) | (--fix điền) |

## Mục tiêu
Một câu: sau phiếu này, ai làm được gì, kiểm bằng cách nào.

## Bất biến
(Chỉ phiếu Cơ chế) Mỗi bất biến một dòng, kèm một ví dụ số: "đầu vào → kết quả".

## Bảng ca
(Chỉ phiếu Cơ chế) Sự kiện × điểm ngắt × thứ tự, mỗi ô một kết quả mong đợi. Mỗi ô thành một bộ thử.

## Phạm vi sửa
Thư mục được sửa. Thư mục không được chạm.

Phiếu thêm migration thì phạm vi luôn gồm hai chỗ đi kèm, không cần ghi riêng (TL 18/12, từ PR #389): mục sinh bằng `python3 docs/phat-trien/sqlite/kiem_tra.py --tao-so` trong `so_chu_so_huu.toml`, và các số kỳ vọng số bảng, số migration của tệp đó trong bộ thử `foundation/n1_vault/storage/tests.rs` (chỉ đổi số). Ghi lý do chạm ngoài làn trong PR.

## Hợp đồng
Lệnh, kiểu, lỗi, sự kiện, bảng được ghi. Có đổi hợp đồng không (mặc định: không).

## Điểm nối
(Phiếu viết từ 14/12, khi có phiếu cần có trước đã gộp.) Mỗi phiếu cần có trước một dòng: tên hàm hoặc kiểu phiếu này gọi, tệp chứa nó, bộ thử đã có để đối chiếu cách dùng. Ví dụ: `P-A23` → `with_file_retry` ở `n1_vault/…`, ca dùng ở `…/tests.rs`. Người làm dùng đúng các điểm này, không mở lại mã phiếu trước ([phien-code.md](phien-code.md) §3).

## Dữ liệu
Migration nào chạy; dữ liệu mẫu dùng; cách phục hồi khi lỗi.

## Miền hỗ trợ
Mặc định: "Chỉ các mã MHT" ([mien-ho-tro.md](mien-ho-tro.md)), chỉ ghi sau khi đã đọc các mục đặc tả mà phiếu dẫn tới. Phiếu chạm thời gian, tệp trên đĩa, ghi đồng thời, phạm vi hoặc ngưỡng số thì ghi ranh giới: đầu vào nào phải xử lý đúng, đầu vào nào chỉ cần từ chối. Điều đặc tả chưa quyết thì ghi dòng **Cần chốt trước `san_sang`**; phiếu còn dòng này chưa chuyển `san_sang`.

## Tiến độ
3–5 bước con có ô đánh dấu, theo thứ tự làm. Hết phiên giữa chừng: tick tới đâu, mở PR nháp, phiên sau tiếp từ ô chưa tick.

## Nghiệm thu
Ca cụ thể, có đầu vào và kết quả mong đợi. Ca chỉ người kiểm được (chạy trên Windows, gõ IME, cảm nhận độ mượt, ảnh chụp) ghi **Người kiểm:** ở đầu; AI không tự tick ca này. Lệnh kiểm phải đạt.

## Không làm
Những việc dễ lan sang mà thuộc phiếu khác.

## Bàn giao
(Người làm điền, tối đa khoảng 400 chữ, chỉ trạng thái hiện tại; lịch sử từng vòng ở bình luận PR)
- Đã đọc: N/N (phần đọc thêm và lý do)
- Đã xong: kết quả quan sát được, commit cuối
- Kiểm: lệnh và kết quả rút gọn; ca Người kiểm còn chờ
- Còn mở: mã việc, phiếu kế
- Tiêu hao: % hạn mức 5 giờ trước → sau, số phiên, ngữ cảnh cao nhất
**Câu hỏi cho chủ dự án:** đặc tả chưa nói, hoặc ca ngoài miền đáng lo (nêu đầu vào và điều đã chọn).
```

## Hạng phiếu

Mỗi phiếu ghi **Hạng** ở dòng đầu. Hạng quyết định người làm tự kiểm tới đâu, vòng 1 duyệt sâu tới đâu và giới hạn số vòng ([duyet-pr.md](duyet-pr.md) §7, Hạng phiếu). Chọn hạng theo **thang rủi ro**, rút từ số vòng của 39 phiếu đợt đầu:

| Đặc điểm | Thường 1–2 vòng | Thường 4 vòng trở lên |
|---|---|---|
| Cỡ, độ khó | S, Dễ | M, Khó |
| Số phần hệ thống phải chạm | 1 | từ 3, hoặc vượt làn |
| Thuộc nhóm ca biên N0–N13 | Không | Có |
| Bất biến và Bảng ca có sẵn khi giao | Có | Không |
| Miền hỗ trợ viết sẵn | Có | Viết dần theo lỗi |
| Lúc giao | Luật đã ổn | Đầu đợt, luật đang đổi |

| Hạng | Khi nào |
|---|---|
| **TL** | Chỉ sửa `docs/`, `tools/`. Ngoại lệ có tên (P-T01, quyết định 11/12): `app/src/lib/i18n/vi.json` (chữ giao diện), `app/src/lib/types/gen/` (chỉ bản sinh lại bởi `cargo test`) và phần bản sao `ERROR_CODES` ở `crates/lilikan-core/src/common/error.rs`. Tệp mã trong ngoại lệ được duyệt ở mức của mã (L3), không ở L2 của Hạng TL |
| **Thẳng** | Cỡ S, chạm một phần, không thuộc nhóm ca biên; tối đa một đặc điểm ở cột phải |
| **Thường** | Cỡ M hoặc chạm hai phần, không thuộc nhóm ca biên; cũng là hạng của phiếu cỡ S chạm một phần mà có từ hai đặc điểm ở cột phải |
| **Cơ chế** | Có dấu Cơ chế (thuộc nhóm ca biên) |
| **Đầu nhóm** | Phiếu Cơ chế đầu tiên của một nhóm ca biên: bảng bất biến của nhóm hình thành cùng phiếu này |

**Bốn đặc điểm trở lên ở cột phải, hoặc chạm từ ba phần: tách phiếu trước khi giao.** Không tách được thì ghi lý do trong phiếu. Ví dụ đợt 2: một phiếu "sao lưu" gom chụp bộ tệp, khôi phục và dựng lại chỉ mục (M, Khó, ba phần, N1) phải tách theo nhóm bất biến, không để thành một P-B05 thứ hai.

`--gate bat-dau` dừng khi phiếu thiếu Hạng, hoặc có dấu Cơ chế mà Hạng không phải Cơ chế hay Đầu nhóm. `check_phieu_doc.py` (CI) chạy cổng này trên **mọi phiếu `san_sang`** và báo lỗi khi cổng dừng (TL 23/12, sau khi bốn phiếu ghi `san_sang` mà không ai nhận được).

## Phiếu Cơ chế

Quyết định 08/12, sau tổng kết đợt đầu: 12 lần Dừng vá và 14 lần tách phiếu gần như đều rơi vào bài toán thời gian, thứ tự và ngắt giữa chừng; phiếu đi một đường thẳng (CRUD, sinh mã, tìm kiếm) thường đạt trong 1–2 vòng. Mỗi vòng duyệt lộ thêm một ca của cùng một bất biến chưa viết ra; khi bất biến và bảng ca có sẵn, phiếu đạt ngay vòng kế (P-B14 đạt bảng 10 ô trong một vòng).

- **Dấu Cơ chế** cho phiếu thuộc một **nhóm ca biên lớn** ([danh sách N0–N13](../phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md)): đầu vào hay cách xen kẽ sự kiện có không gian rất lớn. Gồm N0 thời gian, thứ tự, ngắt, gửi lại; và các nhóm khác như nhiều bản sao dữ liệu, cây và đánh số, Unicode, hệ tệp Windows, lịch trong truyện, nhiều khung, việc nền, nâng phiên bản, nhập xuất, tham chiếu chéo, bật tắt mô-đun, giới hạn tiết lộ, môi trường chạy. Ghi mã nhóm: `**Dấu** Cơ chế (N0, N3)`.
- **Trước phiếu đầu tiên của một nhóm**: bảng bất biến và bảng ca của nhóm ở tài liệu sở hữu hành vi, dòng MHT của nhóm, hạ tầng thử của nhóm. Phiếu dẫn tới bảng của nhóm trong Mục lục đọc rồi chỉ ghi phần riêng của mình.
- **Trước `san_sang`**, người viết phiếu điền:
  - **Bất biến**: mỗi dòng một bất biến, kèm ví dụ số. Thuật ngữ mới (ví dụ "điểm hợp lệ") được định nghĩa ngay trong dòng.
  - **Bảng ca**: sự kiện × điểm ngắt × thứ tự, mỗi ô một kết quả.
  - **Miền hỗ trợ**: ghi cả dòng **Ngoài miền**, để người duyệt biết trước ranh giới.

  `--gate bat-dau` dừng khi thiếu một trong ba mục, hoặc mục còn chữ "(TL điền".
- **Phiếu ổn định ca thử chạm hạn, giao dịch hoặc liên tiến trình là phiếu Cơ chế (N0)** (quyết định 11/12, sau P-B33: ba vòng làm lại vì phép kiểm lấy kết cục cần kiểm làm đáp án). Không giao Hạng Thường hay Thẳng dù mục tiêu chỉ là "hết đỏ chập chờn". Trước `san_sang` TL điền ba thứ ngoài Bất biến và Bảng ca thông thường:
  - **Đáp án độc lập với điều cần kiểm.** Mỗi nhánh kỳ vọng (đúng hạn, hết hạn, chưa kết luận) chọn bằng mốc từ chính cơ chế được kiểm (bộ ghi, đồng hồ điều khiển được), không bằng giá trị mà ca sắp khẳng định (kết cục lưu trong SQLite, mã trả về). Bảng ca có hàng cho bằng chứng mâu thuẫn hoặc thiếu, ví dụ lô trả 500 ms và adapter trả 502 ms nhưng đã lưu kết cục đúng hạn.
  - **Mẫu chưa kết luận không tính đạt.** Ghi cách thay mẫu có giới hạn số lần và việc báo "thiếu bằng chứng" khi hết lượt; không để một mẫu khác bù độ phủ cho mẫu này.
  - **Mục tiêu tách khỏi phép đo.** Chế độ thường chạy ít mẫu để CI không thêm nhiễu; chế độ đo nhiều mẫu chỉ thu phân bố và Người kiểm. Phân bố đo trước khi hiệu chỉnh phép đo (ví dụ trễ pipe) không dùng làm căn cứ chốt cận.
  Khi một quyết định TL cho ca "đo" điều kiện, quyết định đó nêu bằng chứng độc lập dùng để đo.
- **Phiên đầu chỉ nộp kế hoạch** ([phien-code.md](phien-code.md) §2): bất biến đã hiểu, danh sách ca đỏ ứng với bảng ca, chỗ nghi ngờ. Chủ dự án hoặc người duyệt xác nhận rồi mới viết mã. Phiên làm phiếu có mô phỏng đã duyệt không nộp kế hoạch ([lam-tu-dong.md](lam-tu-dong.md) mục 4).
- **Tách theo nhóm bất biến** (sổ kho, kết phiên, quy mốc…), mỗi nhóm một phiếu; không gom nhiều nhóm thành một phiếu có hàng chục phiếu phụ thuộc như P-B05.
- **Bộ thử dùng hạ tầng chung**: đồng hồ và điểm ngắt điều khiển được ([P-A14](../phieu/P-A14-dong-ho-va-diem-ngat-cho-bo-thu-rust.md) cho lõi Rust, [P-B19](../phieu/P-B19-dong-ho-va-giu-lenh-cho-bo-thu-giao-dien.md) cho giao diện); không tự dựng lại trong từng phiếu.

## Codec gói trước lệnh ghi của mô-đun

Quyết định 18/12 (lượt kiểm 20:30, PR #332 B4): mọi đối tượng có `owner_part` của mô-đun làm sao lưu thất bại nếu mô-đun chưa có codec gói (`snapshot.rs` báo «Missing module exchange record»). Vì vậy phiếu lệnh Tauri hay giao diện cho tác giả **tạo dữ liệu** của một mô-đun luôn ghi phiếu codec của mô-đun đó vào Cần có trước: M1 [P-M32](../phieu/P-M32-codec-y-tuong-trong-goi.md), M2 [P-M34](../phieu/P-M34-codec-goi-wiki.md), M4 [P-M35](../phieu/P-M35-codec-goi-timeline.md), M9 [P-M36](../phieu/P-M36-codec-goi-tien-do-dang-ky.md); mô-đun khác viết phiếu codec trước phiếu lệnh. Phiếu lõi của mô-đun không bị chặn.

## Phiếu UI/UX

Phiếu UI/UX do tài khoản Claude mở được canvas gốc nhận; khi đang ở chế độ khung tạm thì tài khoản nào cũng nhận ([phien-code.md](phien-code.md) §1). Để Claude không thành chỗ nghẽn: phần logic, adapter, trạng thái và bộ thử không cần nhìn canvas tách thành phiếu riêng không có dấu UI/UX (tài khoản nào cũng nhận); phiếu UI/UX chỉ giữ phần hiển thị và tương tác. Duyệt phần hình bằng ảnh chụp đặt cạnh bảng canvas, không đọc lại toàn bộ diff logic.

Từ đợt 2 (quyết định 09/12), vì tài khoản Claude có hạn mức:

- **Phiếu UI/UX chỉ làm phần hình.** Dựng màn, trạng thái và tương tác bằng dữ liệu mẫu (`sample-commands.ts`), kèm ảnh chụp. Nối vào lệnh thật, xử lý lỗi thật và bộ thử hành vi là **phiếu nối dây** riêng, không dấu UI/UX, chạy sau. Ví dụ: B26 vẽ màn sao lưu với ba trạng thái mẫu; B28 nối màn đó vào `prj_backup_*` và thêm ca Playwright.
- **Duyệt chia hai phần.** Tài khoản khác duyệt mã, bộ thử, CI theo [duyet-pr.md](duyet-pr.md). Tài khoản Claude chỉ chạy prompt **Duyệt phần hình**: đối chiếu ảnh chụp với canvas, trả danh sách chỗ lệch (tối đa khoảng 200 chữ). PR đạt khi cả hai phần đạt.
- **Phiếu thiết kế trên canvas** (làn TL, Claude 1 nhận; P-T08 đến P-T21 theo nhóm F5) theo [thiet-ke-man.md](thiet-ke-man.md): đọc chung, tái dùng, chỉ số đích, Bảng tương tác và mục Đặc tả màn đủ để AI khác dựng không cần mở canvas. Phiếu thiết kế **không** theo hai quy tắc trên (chỉ làm phần hình bằng ảnh chụp, duyệt hai phần): nó không có mã hay ảnh chụp, PR chỉ chứa tài liệu và mẫu, chủ dự án nói «đạt» ở ô Người kiểm rồi TL gộp ([thiet-ke-man.md](thiet-ke-man.md) §8.4).
- Chữ giao diện mà phiếu không UI/UX cần dùng: TL chép từ canvas vào `vi.json` trong PR chốt phiếu, để phiếu đó không chạm chữ.

## Quyết định của TL

Ít nhất sáu lỗi Chặn của đợt đầu sinh từ câu chữ của TL (thuật ngữ chưa định nghĩa, câu vô tình đưa một ca vào miền, phạm vi sửa sót tệp), mỗi lần tốn trọn một vòng duyệt. Vì vậy mỗi quyết định ghi vào phiếu, đặc tả hay bình luận PR:

- có **ví dụ số**: "đầu vào → kết quả" (ví dụ: "đoạn dài 120, con trỏ 127 chưa lưu → điểm ghi 120");
- **định nghĩa** mọi thuật ngữ mới ngay tại chỗ;
- nói rõ ca đó **trong** hay **ngoài** miền;
- quyết định có **trạng thái ở adapter** (trường nhớ, cờ, bộ đệm): lần theo mọi đường ghi và xóa nó trong mã (kể cả đường trả lỗi và đường `opened` với dữ liệu thiếu) và ghi từng đường vào ví dụ số; rồi đối chiếu **từng dòng Nghiệm thu** với Phạm vi sửa, mỗi tệp và hàm dòng đó buộc phải sửa có trong Phạm vi (#154: hai lỗi Chặn vòng 2 sinh từ chỗ này);
- PR TL chạm bất biến, miền hay phạm vi sửa được duyệt như mã: người duyệt đọc từng câu như một đặc tả và chỉ ra chỗ hiểu được hai cách.

## Mục lục đọc

Đặt ngay dưới dòng đầu phiếu, trước Mục tiêu, để người nhận thấy tổng số mục trước khi làm (quyết định 08/12, sau phân tích phiên làn B: ngữ cảnh vượt ngưỡng 150k khi đó gấp 2,2–2,5 lần, nhiều lượt đọc cả tệp).

- **Chỉ đích danh, không cả tệp.** Mỗi dòng là một phần của một tệp. Cột Mục nhận:
  - `<tiêu đề>`: cả mục, tới tiêu đề kế cùng cấp hoặc cao hơn. Viết đúng chữ của tiêu đề, gồm cả số mục (`5.2. Vòng ghi và quyền sửa`).
  - `<tiêu đề> › khối <chữ đậm đầu>`: đoạn hoặc gạch đầu dòng mở đầu bằng chữ đậm đó.
  - `<tiêu đề> › dòng <mã>`: dòng bảng có ô đó (`HP-01`, `KT-25 · Mốc sẵn sàng và phiên app`).
  - `toàn tệp`: chỉ cho tệp mã hay tệp ngắn mà phiếu sẽ sửa.
  - `dòng a–b`: chỉ cho tệp không có tiêu đề (TOML, mã); phải sửa khi tệp đổi.
- **Đủ mà không thừa.** Mọi phần mà Mục tiêu, Hợp đồng, Miền hỗ trợ, Nghiệm thu nhắc tới đều có dòng; không thêm phần "để biết".
- **Dòng tổng** `**N mục · khoảng X chữ.**` và cột Dòng, Chữ do `python3 tools/check_phieu_doc.py --fix` điền. CI chạy công cụ này: phiếu chưa `xong` thiếu mục lục, hoặc có mục không tìm thấy, là lỗi; cột Dòng, Chữ lệch chỉ cảnh báo vì `--print` luôn tìm lại theo tiêu đề.
- Phiếu `xong` trước 08/12 giữ mục Đọc cũ.

## Quy tắc

- **Nhỏ:** sửa dự kiến dưới khoảng 600 dòng mã (không tính kiểu sinh, dữ liệu mẫu). **Cỡ** S dưới khoảng 250 dòng, M đến 600; ước lớn hơn là L và phải tách trước khi giao, trừ phiếu gộp ở mục dưới. Dấu hiệu cần tách: quá 5 lệnh, hoặc gom hai cơ chế độc lập (ví dụ chạy migration và hàng ghi).
- **Gộp phiếu nhỏ gần nhau** (chủ dự án 29/12 21:23, để giảm số lượt CI): trước khi viết phiếu mới, TL tìm phiếu chưa ai nhận cùng màn hoặc cùng thư mục; có thì thêm một **Phần** vào phiếu đó. Lõi và màn của cùng một việc nhỏ đi chung một phiếu. Phiếu gộp tới khoảng 1.200 dòng mã, Cỡ L, không phải tách.
  - **Không gộp:** phiếu đã có PR; phiếu đã duyệt mô phỏng với phần chưa mô phỏng, trừ khi mô phỏng lại; việc gấp với việc dài; hai cơ chế ở hai phần nền khác nhau.
  - Người làm xong từng Phần theo thứ tự, mỗi Phần một commit, chạy kiểm nhanh tại chỗ, **đẩy lên một lần** khi cả phiếu xong. Một Phần bị chặn thì nêu ở PR, TL tách Phần đó ra; các Phần khác vẫn gộp.
  - Mã của phiếu đã nhập vào phiếu khác không dùng lại; bảng ở [sơ đồ phiếu](../phat-trien/Lilikan-So-do-phieu-dot-3-4-5-2026-12-28.md).
- **Tách mà vẫn song song:** phiếu đầu đặt API hoặc quy ước (chữ ký hàm, thư mục, cách gom) trong mục Hợp đồng; phiếu sau giữ nguyên để các phiếu khác không phải chờ.
- **Một làn:** phiếu chạm hai làn tách thành hai phiếu nối nhau, hoặc ghi rõ phần của làn kia là gọi API có sẵn.
- **Không đổi hợp đồng ngầm:** cần đổi DDL, danh mục, lệnh, lỗi, hợp đồng đọc thì mở phiếu `TL` riêng hoặc ghi mục **Hợp đồng** là "đổi", liệt kê bên dùng bị ảnh hưởng; người duyệt quyết.
- **Điểm nối trước khi giao:** phiếu có phiếu cần có trước đã gộp thì TL điền mục **Điểm nối** trước khi chuyển `san_sang` (quyết định 14/12). Phiếu đã giao không phải sửa hàng loạt.
- **Thiếu đặc tả:** ghi vào **Câu hỏi cho chủ dự án** ở Bàn giao, chọn cách hẹp và an toàn nhất trong phạm vi, không tự mở rộng tính năng.
- **Ranh giới mới trước:** phiếu chạm ranh giới chưa có dòng MHT thì thêm dòng bằng phiếu `TL` trước khi chuyển `san_sang`.
