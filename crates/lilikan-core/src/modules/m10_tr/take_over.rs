//! M10 · Thuật ngữ giữ bản riêng lại khi Hoàn tác lượt nhận chỗ nối (phiếu P-K41).
use rusqlite::Transaction;
use uuid::Uuid;

use crate::{
    common::error::AppError,
    contracts::profile_merge::{ProfileTakeOverHook, held_kinds},
};

/// Thuật ngữ chỉ nhận hồ sơ của chính Truyện nên không đưa về bản Dùng chung được, chỉ chặn Hoàn tác.
/// Tính cả thuật ngữ đã từ chối, vì nó vẫn gắn hồ sơ.
pub struct TermTakeOver;

impl ProfileTakeOverHook for TermTakeOver {
    fn holdings(&self, tx: &Transaction<'_>, profile: Uuid) -> Result<Vec<&'static str>, AppError> {
        held_kinds(
            tx,
            profile,
            &[(
                "terms",
                "SELECT 1 FROM tr_terms WHERE profile_id=?1 AND profile_kind='wiki_profile'",
            )],
        )
    }
}
