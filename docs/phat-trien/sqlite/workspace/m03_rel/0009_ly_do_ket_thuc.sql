-- Lilikan · workspace.sqlite3 · m03_rel · 0009
-- P-G83. Vì sao khoảng kết thúc: `death` là một người qua đời, trống là chấm dứt. Mã ở danh_muc_ma.toml
-- [m03.relation] end_reason, tập còn tăng nên không CHECK IN. Khoảng còn tiếp thì chưa có lý do.
-- Khoảng cũ để trống, giữ nguyên nghĩa.
ALTER TABLE rel_spans ADD COLUMN end_reason TEXT
  CHECK (end_reason IS NULL OR (end_reason <> '' AND end_mode <> 'ongoing'));
