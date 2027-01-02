# P-C51 · CI: PR chỉ chạy ca giao diện liên quan; ca lặp theo chủ đề và cỡ màn chạy đủ ở đợt gộp

- **Tạo lúc** 2027-01-01 22:37 (UTC+07:00)
- **Ảnh hưởng đến** mọi PR có mã giao diện hay chạm tệp sinh; đợt gộp và `main` không đổi.
- **Bản sửa của** Không có. Chủ dự án đồng ý 1/1 22:35. TL đo ngày 1/1: nhật ký 377 lượt CI đỏ từ 22/12, tệp đã đổi của 208 PR gộp từ 29/12.

- **Làn** C · **Bước** Đợt 3 (dọn CI) · **Cỡ** M · **Hạng** Thường · **Dấu** CI · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** —
- **Gấp** (1/1): CI là chỗ nghẽn của mọi phiếu: lượt của một PR chờ và chạy tới vài giờ.

## Mục lục đọc

**3 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C51`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `tools/ci_scope.sh` | dòng 1–150 | 1–150 | 937 |
| 2 | `.github/workflows/kiem.yml` | dòng 266–337 | 266–337 | 352 |
| 3 | `tools/test_ci_scope.py` | dòng 1–60 | 1–60 | 186 |

## Mục tiêu

PR thêm một lệnh ở lõi chỉ làm đổi kiểu TypeScript sinh ra: job Giao diện xong trong khoảng 10 phút thay vì 45. PR sửa riêng màn Tìm kiếm thì chạy ca Tìm kiếm và nhóm ca chính. Đợt gộp và `main` vẫn chạy đủ mọi ca, hai hệ.

## Nguyên nhân

Job Giao diện chạy hết 3.700 ca Playwright mỗi khi PR chạm `app/` hay hợp đồng, 92 phút máy trên Linux. TL xếp 166 PR có chạy job này (gộp từ 29/12):

| Loại | PR | Nay |
|---|---|---|
| A · chỉ tệp sinh, hợp đồng, bộ thử | 46 | chạy đủ |
| B · chỉ màn và câu chữ của nó | 11 | chạy đủ |
| C · màn và cầu mẫu | 19 | chạy đủ |
| D · chạm phần dùng chung (`src/app`, `ui`, `workspace`, `editor`, `shell`…) | 90 | chạy đủ, và vẫn phải đủ |

Nên phần lợi lớn là loại A; với loại D chỉ bớt được nhờ ca lặp ở Phần 2.

## Bất biến

1. Đợt gộp (`lam/TL-ghep-dot-*`), `main`, chạy tay, nhãn `chạy-đủ` chạy **mọi** ca, như nay.
2. Không xếp được loại, tệp lạ, tệp thử chưa ghi nhóm: chạy. Chỉ bỏ ca khi chắc.
3. Tệp thử mà PR có sửa hay thêm luôn chạy trọn, kể cả ca lặp.
4. Nhật ký nói rõ đã chọn nhóm nào, bỏ bao nhiêu tệp thử, vì sao.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Loại A, tệp sinh chỉ khai kiểu | kiểm tĩnh, `node --test`, nhóm ca chính. Tệp sinh có giá trị lúc chạy (`params.ts`, `codes.ts`…) đổi thì là loại D |
| 2 | Loại B: chỉ `features/search/` và khóa `search.*` ở `vi.json` | nhóm `search`, mọi nhóm của màn dùng lại nó, và nhóm ca chính |
| 3 | `vi.json`: khóa không thuộc màn nào, khóa của `shell`, `ui` | chạy đủ |
| 4 | Loại C: `sample-search.ts`; `sample-commands.ts` | nhóm của tệp mẫu đó; chạy đủ |
| 5 | Loại D | mọi tệp thử, bỏ ca lặp (Phần 2) |
| 6 | Sửa `tokens`, `app/src/lib/ui/`, CSS chung | chạy đủ, cả ca lặp |
| 7 | Tệp thử mới không ghi nhóm | chạy ở mọi PR, kiểm nhẹ nhắc ghi nhóm |
| 8 | Nhóm không có tệp thử nào; thư mục màn không có nhóm | bộ kiểm đỏ, nêu tên |
| 9 | PR chạm cả lõi lẫn màn | lõi như nay; giao diện theo luật trên |
| 10 | Chia hai phần (`--shard`) khi chỉ còn ít tệp | cả hai phần xanh, phần không có ca nào cũng xanh |

## Phần 1 · Chọn nhóm, thử trên lượt cũ trước khi bật

- Mỗi tệp thử ghi nhóm ở dòng đầu: `// nhóm: search`; ghi được nhiều nhóm. Không lập bảng chung, để các PR thêm tệp thử không xung đột.
- `tools/ci_specs.py` nhận danh sách tệp đã đổi, trả danh sách tệp thử. Quan hệ giữa các màn lấy từ `import` trong mã, không chép tay.
- Nhóm ca chính (`chinh`) khoảng 5 phút trên Linux: mở app, viết rồi mở lại, lưu lỗi, tab và khung, Thư viện, kho chỉ đọc.
- **Chạy thử:** áp luật lên các lượt CI đỏ từ 22/12 (job «Giao diện», đọc nhật ký qua API GitHub; lấy tên ca đỏ và tệp PR đã đổi lúc đó). Ghi bảng vào Bàn giao: bao nhiêu lượt đỏ thật vẫn đỏ với luật mới, lượt nào sẽ lọt và vì sao; bao nhiêu phút máy bớt được trên 208 PR ở trên.
- **Đẩy bảng đó lên trước, hỏi TL rồi mới bật.** Trong lúc chờ, CI chỉ in ra sẽ chọn gì và vẫn chạy đủ.

## Phần 2 · Ca lặp theo chủ đề, cỡ màn

- 73 trên 134 tệp thử có vòng lặp theo chủ đề hay bề rộng. Ca ở vòng lặp giữ **một** chủ đề, **một** bề rộng ở PR: chủ đề Sáng, và bề rộng hẹp nhất của vòng đó vì chỗ hẹp hay vỡ hơn. Các ca còn lại mang nhãn `@lap` (trường `tag` của Playwright).
- PR chạy `--grep-invert @lap`; đợt gộp, `main`, ca 6 và Bất biến 3 chạy cả.
- Ca có nghĩa khác nhau theo bề rộng (ví dụ 1.100 px thành một khung) **không** phải ca lặp, không gắn nhãn.
- Bàn giao ghi số ca mang nhãn và số phút bớt được.

## Phạm vi sửa

`.github/workflows/kiem.yml` (job Giao diện), `tools/ci_scope.sh`, `tools/ci_specs.py` và bộ thử của `tools/`; `app/tests/*.spec.js` (dòng nhóm, nhãn `@lap`; không đổi nội dung ca); `docs/quy-trinh/quy-uoc-ma.md` (hai câu về dòng nhóm và nhãn). Không sửa `app/src/`.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4), trừ bước hỏi TL ở Phần 1.
- Nhiều PR đang mở có sửa tệp thử: chỉ thêm đúng một dòng đầu và nhãn, để dễ gộp.
- [P-C45](P-C45-chia-doi-job-loi-rust.md), [P-C42](P-C42-bo-thu-giao-dien-chay-tren-ban-da-goi.md) sửa cùng `kiem.yml`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: máy `ubuntu-latest`, `windows-latest` của GitHub.
- **Ngoài miền:** chọn ca Rust theo mô-đun; bỏ hẳn ca thử.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính, đã bật bộ chọn theo Quyết định TL 2/1 03:33
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca có bộ thử ở `tools/`.
- [x] Bảng chạy thử ở Bàn giao, TL đã trả lời trước khi bật.
- [x] Một lượt đủ sau khi bật có đúng số ca như trước phiếu này.

## Không làm

Xóa ca vì chưa từng đỏ.

## Bàn giao

Đã đọc 3/3. Đọc thêm: phần còn lại của `kiem.yml` và `tools/test_ci_scope.py`, `shell/registry.ts`.

**Trạng thái:** xong cả hai phần, bộ chọn **đã bật** (`ENABLED = True` ở `tools/ci_specs.py`) theo Quyết định TL trên #1922. Vòng 1: sửa cách đọc chú thích và khóa chữ ghép; trên 168 PR đếm lại, số PR mỗi loại không đổi. Sau đó lấy `main` (đợt #1963): ghi nhóm cho 3 tệp thử mới, thêm nhóm cho `studio-story-tabs`, gắn `@lap` cho 1 ca.

**Chạy thử, 147 lượt PR có job Giao diện đỏ từ 22/12:** 131 vẫn đỏ, 16 lọt, cả 16 không do mã của PR:

- 9 lượt xanh khi chạy lại đúng commit đó: C24, M46, A64, M89, M93, M88, A88, E39, B46.
- 6 lượt đỏ ở ca mà nhánh khác cũng đỏ: M60, M52, K08, G37, F79, G35.
- 1 lượt do giờ máy sang năm mới, `main` cũng đỏ: G47.

**Phút máy Playwright trên Linux, 175 PR gộp từ 29/12 có chạm giao diện** (nội suy từ một lượt đủ, 83 phút):

| Loại | PR | Mỗi PR |
|---|---|---|
| Chọn nhóm (A, B, C) | 45 | trung vị 4,6 phút |
| D, bỏ ca lặp | 98 | 79 |
| Chạy đủ cả ca lặp | 32 | 83 |

Tổng 14.490 còn 10.838 phút, bớt 25%. Ca lặp: 171 trên 3.919 ca, khoảng 3,7 phút.

**Số ca:** nhánh 3.919, `main` 3.919, cùng tên ca (`--list`, 142 tệp); loại D chạy 3.748.

**Năm tệp làm nhiều PR thành loại D nhất.** Đếm lại trên 168 PR phiếu gộp từ 29/12 có chạm `app/`, 104 PR loại D; một PR có thể tính ở nhiều tệp:

| Tệp | PR |
|---|---|
| `bridge/sample-commands.ts` | 48 |
| `app/App.svelte` | 37 |
| `bridge/commands.ts` | 35 |
| `app/StudioPage.svelte` | 27 |
| `i18n/vi.json` | 19 |

Chỉ 11 PR là loại D riêng vì năm tệp này; thu hẹp chúng thôi thì bớt được ít.

**Kiểm** (ca đỏ vòng 1: `python3 -m unittest tools.test_ci_specs` với mã cũ đỏ 4 ca): bộ thử `tools/`, mọi `check_*.py`, hợp đồng, DDL, `pnpm` check, lint, format, build, 846 ca Node, `cargo fmt`, `clippy` đạt. Playwright: 1.301 ca của 38 tệp vừa đổi đạt. Cả 3.854 ca và `cargo test`: theo CI của PR, PR không đổi mã Rust.

**Còn mở:** không. Lượt đủ ở `2ef83a98`: 3.854 ca trên cả hai hệ. Tiêu hao: không đo được, 2 phiên.

**Câu hỏi cho TL:** không có.
