# P-F40 · Dải «đang ở Lưu trữ» khi mở lại app có nút tới đúng Chương

- **Tạo lúc** 2026-12-30 05:55 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Lưu trữ.
- **Bản sửa của** Không có. Tách 30/12 từ [P-F20](P-F20-don-thanh-trang-thai-va-dai-mo-lai.md), hàng 2, theo mô phỏng [#1331](https://github.com/nguyenvanhoang0/Lilikan/pull/1331): lõi biết Chương nào đã vào Lưu trữ nhưng không trả ra.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F20](P-F20-don-thanh-trang-thai-va-dai-mo-lai.md); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F40`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 466–499 | 466–499 | 151 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 79–84 | 79–84 | 70 |
| 3 | `app/src/lib/features/resume/ResumeNotice.svelte` | dòng 1–67 | 1–67 | 201 |
| 4 | `app/src/lib/features/resume/resume.ts` | dòng 28–49 | 28–49 | 146 |
| 5 | `app/src/lib/features/archive/VaultArchive.svelte` | dòng 475–495 | 475–495 | 42 |

## Mục tiêu

Chương đang viết hôm qua đã vào Lưu trữ. Mở lại app: dải nói vậy và có «Xem trong Lưu trữ»; bấm thì trang Lưu trữ mở, hàng của đúng Chương đó được tô và cuộn tới. Nay dải không có nút.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; Chương nằm ở trang thứ hai của Lưu trữ | như Mục tiêu, tới đúng trang |
| 2 | Bản thảo vào Lưu trữ; cả Quyển vào Lưu trữ | tô bản thảo; tô Quyển chứa nó |
| 3 | Phiên bản đang viết vào Lưu trữ | không có nút: trang Lưu trữ chưa có hàng cho phiên bản |
| 4 | Mục vừa được khôi phục trước khi bấm | mở Lưu trữ, báo «Mục này đã được lấy lại» |
| 5 | Kho chỉ đọc | vẫn mở xem được |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/resume.rs` và bộ thử; `src-tauri/src/` (lệnh `ed_resume_get`), `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả, phiếu cho phép); `app/src/app/StudioPage.svelte`, `app/src/lib/features/resume/`, `app/src/lib/features/archive/` (cuộn, tới trang), `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh.

## Hợp đồng

- `ed_resume_get` trả thêm mục đã mất: loại và ID **của hàng trong Lưu trữ** (Chương trả ID Chương, không phải ID Doc). `point` giữ như nay.
- Ca «dải không có nút» ở `resume.spec.js` đổi theo ca 1.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** khôi phục ngay từ dải.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hàng cho phiên bản ở Lưu trữ.

## Bàn giao

Điền trước khi mở PR.
