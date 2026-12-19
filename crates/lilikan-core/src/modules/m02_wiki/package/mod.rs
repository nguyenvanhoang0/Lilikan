//! M2 giữ hợp đồng gói v1 và giao giao dịch chụp, nạp cho N1.

mod capture;
mod load;
mod records;

use rusqlite::{Connection, Transaction};
use serde_json::Value;

use crate::{
    common::error::AppError,
    foundation::n1_vault::package::{ModuleRecords, PackageCodec, PackageSelection, RestoreCodec},
};

use super::PROFILE_KIND;
use records::{Record, unreadable};

/// Codec gói Wiki v1. Dữ liệu không hợp lệ trả `io.unreadable`; lượt nạp dùng giao dịch của N1.
pub struct WikiPackageCodec;

impl PackageCodec for WikiPackageCodec {
    fn name(&self) -> &str {
        "m02_wiki"
    }

    fn capture(
        &self,
        workspace: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        capture::capture(workspace, selection)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        Record::decode(record).map(|_| ())
    }
}

impl RestoreCodec for WikiPackageCodec {
    fn name(&self) -> &str {
        PackageCodec::name(self)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        PackageCodec::validate(self, record)
    }

    fn load(&self, workspace: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        load::load(workspace, records)
    }

    fn verify(&self, workspace: &Connection, records: &[Value]) -> Result<(), AppError> {
        load::verify(workspace, records)
    }
}

/// Bộ đọc tên thư mục `wiki` của D03. Codec mới chỉ chụp dưới tên `m02_wiki`.
pub struct LegacyWikiCodec;

impl PackageCodec for LegacyWikiCodec {
    fn name(&self) -> &str {
        "wiki"
    }

    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords::default())
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        if record["kind"] != PROFILE_KIND {
            return Err(unreadable("Unexpected record in legacy Wiki package"));
        }
        PackageCodec::validate(&WikiPackageCodec, record)
    }
}

impl RestoreCodec for LegacyWikiCodec {
    fn name(&self) -> &str {
        PackageCodec::name(self)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        PackageCodec::validate(self, record)
    }

    fn load(&self, workspace: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        for record in records {
            RestoreCodec::validate(self, record)?;
        }
        load::load(workspace, records)
    }

    fn verify(&self, workspace: &Connection, records: &[Value]) -> Result<(), AppError> {
        for record in records {
            RestoreCodec::validate(self, record)?;
        }
        load::verify(workspace, records)
    }
}
