//! Hợp đồng IPC của Lịch, giờ của cảnh, Sự kiện và mốc gốc. Giữ nguyên lỗi của M5; mọi lệnh đọc
//! chạy trong giao dịch chỉ đọc nên dùng được ở kho chỉ đọc.
use super::{
    BasicEdit, EndReason, Leap, Level, Mark, MarkJson, Naming, Spec, Template, UtcMs, invalid,
};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, OpId, StoryId},
    },
    contracts::timeline::v1::TimelineProvider,
    foundation::n1_vault::storage::{DbFile, Vault},
};
use rusqlite::Transaction;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

mod calendars;
mod convert;
mod events;
mod origins;
mod scene_times;
pub use calendars::*;
pub use convert::*;
pub use events::*;
pub use origins::*;
pub use scene_times::*;

/// Mốc gửi qua IPC, kiểm trước khi gọi lõi. Số phút hay số của một bậc vượt 2^53 − 1 (MHT-01)
/// trả `input.invalid`, `out_of_range` tại `field`; sai dạng trả `invalid`.
fn checked_mark(mark: &MarkJson, field: &str) -> Result<Mark, AppError> {
    if let Some([Value::String(form), _, Value::Object(position)]) =
        mark.0.as_array().map(Vec::as_slice)
        && form == "at"
    {
        for value in position.values() {
            convert::whole(value, field)?;
        }
    }
    mark.parse(field)
}

/// Như `checked_mark`, trống thì giữ trống.
fn optional_mark(mark: Option<&MarkJson>, field: &str) -> Result<Option<Mark>, AppError> {
    mark.map(|mark| checked_mark(mark, field)).transpose()
}

/// Công thức của một bậc.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CalLevelSpec {
    /// Đơn vị gốc.
    One {
        /// Đơn vị của dòng thời gian.
        unit: String,
    },
    /// Chia đều, có thể kèm luật nhuận.
    Even {
        /// Bậc dưới được gom.
        from: String,
        /// Số đơn vị của bậc dưới, tối đa 6 chữ số thập phân.
        n: f64,
        /// Luật nhuận `[chu kỳ, dư, cộng thêm]`.
        leap: Vec<[i64; 3]>,
        /// Độ lệch pha.
        phase: i64,
    },
    /// Bảng độ dài từng ô.
    Table {
        /// Bậc dưới được gom.
        from: String,
        /// Bậc chứa trọn bảng.
        within: String,
        /// Độ dài từng ô; `"*"` là ô nhận phần còn lại.
        #[ts(type = "Array<number | \"*\">")]
        lengths: Vec<Value>,
        /// Ô nhận phần dư, đếm từ 0.
        remainder: Option<usize>,
    },
    /// Chia nhỏ đơn vị gốc.
    Sub {
        /// Số phần.
        divide: i64,
        /// Tác giả nhập được bậc này.
        input: bool,
    },
}

/// Một bậc của lịch.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalLevel {
    /// ID bậc trong lịch.
    pub level_id: String,
    /// Tên bậc.
    pub name: String,
    /// Bậc cha.
    pub parent_level_id: Option<String>,
    /// Số đầu khi đếm.
    pub count_from: i64,
    /// Độ dài thiên văn để so.
    pub astro_length: Option<f64>,
    /// Thứ tự, bậc nhỏ đứng trước.
    pub sort: i64,
    /// Công thức.
    pub spec: CalLevelSpec,
}

/// Một bộ tên gọi của lịch.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalNaming {
    /// ID bộ tên trong lịch.
    pub naming_id: String,
    /// Tên bộ.
    pub name: String,
    /// Bậc được gọi tên.
    pub level_id: String,
    /// Danh sách tên.
    #[ts(type = "Array<string>")]
    pub list1: Value,
    /// Danh sách ghép thêm, ví dụ địa chi.
    #[ts(type = "Array<string> | null")]
    pub list2: Option<Value>,
    /// Đếm từ gốc lịch hay trong bậc cha.
    pub count_scope: String,
    /// Ô có tên nhuận đứng sau.
    pub leap_after: Option<i64>,
}

/// Mọi phần thuộc mẫu của lịch, đủ để đặt lại sau khi dựng lại từ mẫu khác.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalParts {
    /// Mã mẫu.
    pub template_code: String,
    /// Số phút thế giới của một đơn vị gốc.
    pub world_min_per_unit: f64,
    /// Mẫu hiển thị theo khóa.
    pub display: Value,
    /// Các bậc, bậc nhỏ đứng trước.
    pub levels: Vec<CalLevel>,
    /// Các bộ tên gọi.
    pub namings: Vec<CalNaming>,
}

impl From<Spec> for CalLevelSpec {
    fn from(spec: Spec) -> Self {
        match spec {
            Spec::One { unit } => Self::One { unit },
            Spec::Even {
                from,
                n,
                leap,
                phase,
            } => Self::Even {
                from,
                n,
                leap,
                phase,
            },
            Spec::Table {
                from,
                within,
                lengths,
                remainder,
            } => Self::Table {
                from,
                within,
                lengths,
                remainder,
            },
            Spec::Sub { divide, input } => Self::Sub { divide, input },
        }
    }
}

impl From<CalLevelSpec> for Spec {
    fn from(spec: CalLevelSpec) -> Self {
        match spec {
            CalLevelSpec::One { unit } => Self::One { unit },
            CalLevelSpec::Even {
                from,
                n,
                leap,
                phase,
            } => Self::Even {
                from,
                n,
                leap,
                phase,
            },
            CalLevelSpec::Table {
                from,
                within,
                lengths,
                remainder,
            } => Self::Table {
                from,
                within,
                lengths,
                remainder,
            },
            CalLevelSpec::Sub { divide, input } => Self::Sub { divide, input },
        }
    }
}

impl CalParts {
    /// Tên gọi xếp theo ID như lúc đọc kho, để bản chụp so được với mẫu.
    fn new(template_code: String, mut data: Template) -> Self {
        data.names.sort_by(|a, b| a.id.cmp(&b.id));
        let mut levels: Vec<_> = data
            .levels
            .into_iter()
            .map(|(level_id, level)| CalLevel {
                level_id,
                name: level.name,
                parent_level_id: level.parent,
                count_from: level.count,
                astro_length: level.astro,
                sort: level.sort,
                spec: level.spec.into(),
            })
            .collect();
        levels.sort_by_key(|level| level.sort);
        Self {
            template_code,
            world_min_per_unit: data.rate,
            display: data.display,
            levels,
            namings: data
                .names
                .into_iter()
                .map(|naming| CalNaming {
                    naming_id: naming.id,
                    name: naming.name,
                    level_id: naming.level,
                    list1: naming.list1,
                    list2: naming.list2,
                    count_scope: naming.scope,
                    leap_after: naming.leap_after,
                })
                .collect(),
        }
    }

    /// Dạng của lõi kèm mã mẫu. Trùng ID bậc hay ID bộ tên trả `input.invalid`.
    fn into_template(self) -> Result<(String, Template), AppError> {
        let count = self.levels.len();
        let levels: std::collections::BTreeMap<_, _> = self
            .levels
            .into_iter()
            .map(|level| {
                let id = level.level_id;
                let level = Level {
                    name: level.name,
                    parent: level.parent_level_id,
                    count: level.count_from,
                    astro: level.astro_length,
                    sort: level.sort,
                    spec: level.spec.into(),
                };
                (id, level)
            })
            .collect();
        let names: std::collections::BTreeSet<_> = self
            .namings
            .iter()
            .map(|naming| &naming.naming_id)
            .collect();
        if levels.len() != count || names.len() != self.namings.len() {
            return Err(invalid("previous", "invalid"));
        }
        let names = self
            .namings
            .into_iter()
            .map(|naming| Naming {
                id: naming.naming_id,
                name: naming.name,
                level: naming.level_id,
                list1: naming.list1,
                list2: naming.list2,
                scope: naming.count_scope,
                leap_after: naming.leap_after,
            })
            .collect();
        let data = Template {
            rate: self.world_min_per_unit,
            levels,
            names,
            display: self.display,
        };
        Ok((self.template_code, data))
    }
}
