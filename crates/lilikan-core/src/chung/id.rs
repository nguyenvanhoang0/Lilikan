//! ID theo loại đối tượng. Trong SQLite là BLOB 16 byte; qua IPC là chuỗi UUID chữ thường có gạch.
//! Mỗi loại một newtype để không truyền nhầm ID Truyện vào chỗ cần ID Chương; phía TypeScript là chuỗi có nhãn.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

macro_rules! id_loai {
    ($(#[$doc:meta])* $ten:ident, $kind:literal) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
        #[serde(transparent)]
        #[ts(export, type = $kind)]
        pub struct $ten(pub Uuid);

        impl $ten {
            /// ID mới (UUID v4).
            pub fn moi() -> Self {
                Self(Uuid::new_v4())
            }
            /// 16 byte để ghi vào cột BLOB.
            pub fn byte(&self) -> [u8; 16] {
                *self.0.as_bytes()
            }
            /// Đọc từ cột BLOB 16 byte.
            pub fn tu_byte(b: [u8; 16]) -> Self {
                Self(Uuid::from_bytes(b))
            }
        }
    };
}

id_loai!(
    /// Thư viện (`objects.kind = 'library'`).
    LibraryId,
    "string & { readonly __k: 'library' }"
);
id_loai!(
    /// Truyện.
    StoryId,
    "string & { readonly __k: 'story' }"
);
id_loai!(
    /// Nhánh (ngữ cảnh) của Truyện hoặc Thư viện.
    ContextId,
    "string & { readonly __k: 'context' }"
);
id_loai!(
    /// Quyển.
    VolumeId,
    "string & { readonly __k: 'volume' }"
);
id_loai!(
    /// Chương.
    ChapterId,
    "string & { readonly __k: 'chapter' }"
);
id_loai!(
    /// Doc (bản văn).
    DocId,
    "string & { readonly __k: 'doc' }"
);
id_loai!(
    /// ID thao tác của một mutation; gửi lại cùng op_id không tạo bản ghi trùng.
    OpId,
    "string & { readonly __k: 'op' }"
);

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn byte_qua_lai() {
        let a = DocId::moi();
        assert_eq!(DocId::tu_byte(a.byte()), a);
    }

    #[test]
    fn json_la_chuoi_chu_thuong() {
        let a = StoryId(Uuid::from_bytes([0xAB; 16]));
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            "\"abababab-abab-abab-abab-abababababab\""
        );
    }
}
