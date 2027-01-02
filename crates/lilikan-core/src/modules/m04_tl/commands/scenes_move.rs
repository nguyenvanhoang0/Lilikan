//! Hợp đồng IPC của lượt dời nhiều cảnh (phiếu P-F82, Phần 2).
use super::{
    AppError, ContextId, Deserialize, OpId, SceneChangeHook, Serialize, TS, TlScenePosition, UtcMs,
    Uuid, Vault,
};
use crate::modules::m04_tl::{SceneMove, move_scenes_with_hooks};

/// Một bước của lượt dời: cảnh và nơi đứng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneMoveStep {
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Nơi đứng. Cảnh đứng kế cũng nằm trong lượt thì lõi lấy cảnh kế tiếp ngoài lượt.
    pub position: TlScenePosition,
}

/// Yêu cầu dời nhiều cảnh trong một lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlScenesMoveReq {
    /// ID lượt ghi. Gửi lại cùng ID trả kết quả cũ.
    pub op_id: OpId,
    /// Ngữ cảnh chứa các cảnh.
    pub context_id: ContextId,
    /// Các bước theo thứ tự đứng, tối đa `[timeline].canh_doi_moi_luot`.
    pub moves: Vec<TlSceneMoveStep>,
}

/// Kết quả dời nhiều cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlScenesMoveRes {
    /// Nơi đứng cũ của mọi cảnh trong lượt: gửi lại đúng danh sách này là Hoàn tác.
    pub moves: Vec<TlSceneMoveStep>,
}

/// Dời nhiều cảnh trong một giao dịch và báo `hooks` một lần. Chuyển nguyên lỗi từ ca dùng cảnh.
pub fn tl_scenes_move(
    vault: &Vault,
    req: TlScenesMoveReq,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<TlScenesMoveRes, AppError> {
    let moves: Vec<_> = req
        .moves
        .into_iter()
        .map(|step| SceneMove {
            scene_id: step.scene_id,
            position: step.position.into(),
        })
        .collect();
    let old = move_scenes_with_hooks(vault, req.context_id, req.op_id, &moves, now, hooks)?;
    Ok(TlScenesMoveRes {
        moves: old
            .into_iter()
            .map(|step| TlSceneMoveStep {
                scene_id: step.scene_id,
                position: TlScenePosition {
                    volume_id: step.position.volume_id,
                    before_scene_id: step.position.before_scene_id,
                },
            })
            .collect(),
    })
}
