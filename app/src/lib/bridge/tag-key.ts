// Khóa so tên tag như lõi (`common/tag_name.rs`): bỏ khoảng trắng thừa, không phân biệt hoa thường, còn phân biệt
// dấu, vì «Bến Gió» và «Bến Giò» là hai tag. Màn Wiki và cầu mẫu dùng chung (phiếu P-F17).
export const tagKey = (name: string): string =>
  name.normalize("NFC").trim().replace(/\s+/g, " ").toLowerCase();
