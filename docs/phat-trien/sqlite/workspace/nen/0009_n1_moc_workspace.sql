-- Lilikan · workspace.sqlite3 · dãy nen · 0009
-- Chủ: N1 · Kho và dữ liệu
-- Mốc của dữ liệu dùng chung với lượt chụp Workspace (17 §7.3, §7.5 N1).

CREATE TABLE workspace_marks (
  singleton  INTEGER PRIMARY KEY CHECK (singleton = 1),
  commit_seq INTEGER NOT NULL CHECK (commit_seq >= 0)
) STRICT;

INSERT INTO workspace_marks (singleton, commit_seq)
SELECT 1, MAX(
  0,
  COALESCE((SELECT MAX(commit_seq) FROM scope_heads), 0),
  COALESCE((SELECT MAX(snapshot_commit_seq) FROM backup_publications), 0)
);
