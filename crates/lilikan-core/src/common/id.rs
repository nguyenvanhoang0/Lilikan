//! ID theo loại đối tượng. Trong SQLite là BLOB 16 byte; qua IPC là chuỗi UUID chữ thường có gạch.
//! Mỗi loại một newtype để không truyền nhầm ID Truyện vào chỗ cần ID Chương; phía TypeScript là chuỗi có nhãn.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

macro_rules! define_id {
    ($(#[$doc:meta])* $name:ident, $kind:literal) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
        #[serde(transparent)]
        #[ts(export, type = $kind)]
        pub struct $name(pub Uuid);

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl $name {
            /// ID mới (UUID v4).
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }
            /// 16 byte để ghi vào cột BLOB.
            pub fn to_bytes(&self) -> [u8; 16] {
                *self.0.as_bytes()
            }
            /// Đọc từ cột BLOB 16 byte.
            pub fn from_bytes(bytes: [u8; 16]) -> Self {
                Self(Uuid::from_bytes(bytes))
            }
        }
    };
}

define_id!(
    /// Thư viện (`objects.kind = 'library'`).
    LibraryId,
    "string & { readonly __k: 'library' }"
);
define_id!(
    /// Truyện.
    StoryId,
    "string & { readonly __k: 'story' }"
);
define_id!(
    /// Nhánh (ngữ cảnh) của Truyện hoặc Thư viện.
    ContextId,
    "string & { readonly __k: 'context' }"
);
define_id!(
    /// Quyển.
    VolumeId,
    "string & { readonly __k: 'volume' }"
);
define_id!(
    /// Chương.
    ChapterId,
    "string & { readonly __k: 'chapter' }"
);
define_id!(
    /// Doc (bản văn).
    DocId,
    "string & { readonly __k: 'doc' }"
);
define_id!(
    /// ID thao tác của một mutation; gửi lại cùng op_id không tạo bản ghi trùng.
    OpId,
    "string & { readonly __k: 'op' }"
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_round_trip() {
        let id = DocId::new();
        assert_eq!(DocId::from_bytes(id.to_bytes()), id);
    }

    #[test]
    fn serializes_as_lowercase_string() {
        let id = StoryId(Uuid::from_bytes([0xAB; 16]));
        assert_eq!(
            serde_json::to_string(&id).unwrap(),
            "\"abababab-abab-abab-abab-abababababab\""
        );
    }
}
