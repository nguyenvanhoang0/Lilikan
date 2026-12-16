# Lilikan · ERD quan hệ giữa bảng và trường

**Mô hình logic · Bản ngày 20/11/2026**

**Trạng thái · Tạm hoãn.** Chỉ dùng để tra quan hệ logic; tên bảng, cột theo DDL ở `docs/phat-trien/sqlite/` (thân ERD còn tên cũ như `publication_targets`). Các quan hệ logic theo Quyển, vai trò neo của phần cảnh và thứ tự chọn đích Viết tiếp đã được đối chiếu với tài liệu hiện hành. Dùng sơ đồ để tham chiếu khi rà mô hình và khóa. [Kết quả xử lý tồn đọng](../phat-trien/Lilikan-Ket-qua-xu-ly-ton-dong-2026-11-20.md)

> **Cập nhật 03/12/2026.** DDL v0 thêm `vault_capabilities` (N1) và `route_merges` (N4), mở rộng `route_flags`, `route_edges`; xem [Thiết kế SQLite §11](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md#v0). ERD không cập nhật chi tiết nữa.
>
> **Cập nhật 02/12/2026.** DDL ở [`docs/phat-trien/sqlite/`](../phat-trien/sqlite/README.md) là nguồn chính cho tên bảng, cột, khóa và chủ sở hữu; ERD này giữ để tra quan hệ logic. Đổi tên chính: bảng mô-đun mang tiền tố mô-đun (xem [Thiết kế SQLite §8](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md)); `publication_*`→`pub_*` (M9); `translation_*`, `alignment_*`→`tr_*` (M10); `wiki_fact_intervals`, `wiki_claims`, `wiki_knowledge`, `wiki_reveals`→`moc_*` (M7) và `prop_*` (M6); `share_packages`, `share_items`, `share_item_assets`, `feedback_items` bỏ, thay bằng `chapter_notes` (N1, ghi chú tại Chương: gửi đọc thử, góp ý).

ERD mô tả định danh, khóa và quan hệ logic theo [thiết kế lưu trữ 17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md). Ký hiệu **†** đánh dấu tên hoặc biểu diễn đề xuất. Kiểu vật lý, chính sách `ON DELETE`, khóa SQL cụ thể và migration được thiết kế theo từng mô-đun khi chốt DDL.

| Nếu cần theo dõi | Xem mục |
| --- | --- |
| Truyện → nhánh → chương → bản văn, tài liệu độc lập và mục Dùng chung | **1–2** |
| Bản chính, Viết tiếp, mốc cố định, ảnh và neo | **3–5** |
| Ý tưởng, Wiki, Timeline, hiệu lực và tiết lộ | **6–8** |
| Bản dịch, xuất chương, góp ý, tiến độ và đăng | **9–10** |
| Phiên cá nhân, tác vụ, FTS, chẩn đoán và gói phục hồi | **11–14** |

### Đường nối chính của dữ liệu nghiệp vụ

```mermaid
flowchart TB
    C["Truyện và ngữ cảnh"]
    D["Vị trí chương và Doc"]
    R["Phiên bản và revision"]
    N["Neo theo revision"]
    M["Ý tưởng, Wiki và Timeline"]
    X["Rà, chia sẻ và đăng"]
    C -->|"xếp chương"| D
    C -->|"phạm vi và nhánh"| M
    D -->|"lấy mốc nội dung"| R
    R -->|"định vị theo mốc"| N
    M -->|"gắn căn cứ"| N
    R -->|"giữ mốc đã chốt"| X
    M -->|"cung cấp dữ kiện đã duyệt"| X
```

### Cách đọc

- `PK` là khóa chính. `FK` là khóa ngoại trong cùng SQLite. `UQ` trong bảng và `UK` trong sơ đồ là khóa duy nhất. Một bộ trong ngoặc là **khóa ghép**. Sơ đồ hiện các trường chính để đọc nhanh, bảng bên dưới ghi đủ bộ khóa dùng để nối.
- `1`, `0..1` và `0..N` tương ứng với một, tùy chọn và nhiều. Đường liền chỉ khóa cha tham gia khóa chính của con. Đường chấm trong **ERD** chỉ quan hệ có khóa nhận diện riêng. Các mũi tên đối chiếu qua kho hoặc qua tệp được ghi ở sơ đồ luồng và bảng ánh xạ.
- `UUID` ánh xạ sang BLOB 16 byte và UUID chuẩn khi trao đổi. `HASH` là SHA-256, dùng dạng hex ở tên tệp và manifest. `INT` là số nguyên. Thời điểm `*_utc_ms` dùng UTC mili giây. Kiểu `JSON` là giá trị có codec và phiên bản. `?` trong bảng chỉ giá trị tùy chọn.
- **FK bắt buộc** áp cho dữ liệu cần mở được theo hợp đồng. **ID yếu** dùng khi nguồn có thể ngoài gói, đã dọn hoặc lịch sử chỉ cần nhận diện. **Kiểm nghiệp vụ** xác minh cùng truyện/nhánh, quyền dùng, loại đối tượng hoặc phiên bản đã chụp. Các điều kiện này đi cùng giao dịch ghi và bộ nhập.

### Các kho và tập tệp

| Nơi giữ | Bản ghi và đường nối |
| --- | --- |
| `workspace.sqlite3` | Nguồn chính cho định danh, Doc, nghiệp vụ mô-đun, trạng thái theo máy và biên nhận vận hành. FK nối các bảng được cài trong cùng kho. |
| `index.sqlite3` | `search_sources` ↔ `search_postings` qua rowid. Đối chiếu nguồn theo ID, ngữ cảnh và dấu nguồn. |
| `diagnostics.sqlite3` | `diag_runs` ↔ `diag_samples` theo ID phiên đo. Hợp đồng mẫu chỉ dùng mã và số đã lọc. |
| Kho tệp ảnh và gói phục hồi | Nối qua SHA-256, `content_key`, ID bản ghi và manifest đã kiểm. |

## 1. Thư viện, truyện, ngữ cảnh và thứ tự chương

```mermaid
erDiagram
    direction TB
    scopes ||--o| stories : "định danh truyện"
    scopes ||..|{ contexts : "có ngữ cảnh"
    contexts |o..o{ contexts : "sinh nhánh"
    stories ||..o{ chapters : "sở hữu chương"
    stories ||..o{ volumes : "sở hữu quyển"
    chapters ||--o{ chapter_placements : "có vị trí"
    contexts ||--o{ chapter_placements : "xếp trong nhánh"
    volumes |o..o{ chapter_placements : "chứa chương"
    scopes {
        UUID scope_id PK
        TEXT scope_kind
    }
    stories {
        UUID story_id PK, FK
        TEXT title
    }
    contexts {
        UUID context_id PK
        UUID scope_id FK
        UUID parent_context_id FK
        TEXT context_kind
    }
    chapters {
        UUID chapter_id PK
        UUID story_id FK
        TEXT title
    }
    volumes {
        UUID volume_id PK
        UUID story_id FK
        TEXT title
    }
    chapter_placements {
        UUID context_id PK, FK
        UUID chapter_id PK, FK
        UUID volume_id FK "tùy chọn"
        TEXT sort_key
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `scopes` | PK `scope_id`, `scope_kind` | Một hàng loại Thư viện trong mỗi kho. Mỗi truyện có một hàng loại truyện. |
| `stories` | PK `story_id`, `title`, `description?`, `cover_asset_id?` | `story_id → scopes.scope_id`, cùng một UUID. `cover_asset_id → assets.asset_id`. |
| `contexts` | PK `context_id`, `scope_id`, `parent_context_id?`, `context_kind`, `name?` | `scope_id → scopes`. `parent_context_id → contexts`, kiểm cùng phạm vi và cây nhánh hợp lệ. Một ngữ cảnh gốc cho Thư viện, một nhánh chính cho mỗi truyện. |
| `volumes` | PK `volume_id`, `story_id`, `title` | `story_id → stories`. |
| `chapters` | PK `chapter_id`, `story_id`, `title` | `story_id → stories`. |
| `chapter_placements` | PK `(context_id, chapter_id)`, `volume_id?`, `sort_key` | Ba khóa tới `contexts`, `chapters`, `volumes`. Ngữ cảnh, chương và quyển nếu có phải thuộc cùng truyện. Chương ngoài quyển có `volume_id = NULL`. Khi trùng thứ tự, dùng `chapter_id` để phân giải ổn định. |

Quan hệ nhánh mở rộng lấy `contexts.parent_context_id` để biết nhánh cha. Điểm rẽ cần giữ **tập mốc kế thừa** bên cạnh vị trí kể.

| Bảng đề xuất khi có rẽ nhánh | Khóa và trường chính | Đích nối |
| --- | --- | --- |
| `branch_forks†` | PK `context_id`, bộ `fork_anchor_id?`, `fork_binding_no?` | `context_id → contexts` của nhánh con. Neo nếu có dùng lần gắn đã chốt ở nhánh cha. |
| `branch_fork_heads†` | PK `(context_id, doc_id, revision_id)` | `context_id → branch_forks`, `(doc_id, revision_id) → doc_revisions`. Tập mốc cha được chọn tại thời điểm rẽ. |

Lưu các mốc này trong giao dịch rẽ để mở được nhánh con khi đầu nhánh cha đã đổi. Các đầu hiệu lực ở nhánh con tiếp tục theo mục 3.2.

## 2. Định danh dùng chung, Doc thuộc chương và cấu hình

### 2.1. Một bản gốc có thể được nhiều phạm vi sử dụng

```mermaid
erDiagram
    direction TB
    scopes ||..o{ objects : "sở hữu bản gốc"
    scopes ||--o{ scope_shared_refs : "được tham chiếu"
    objects ||--o{ scope_shared_refs : "là bản gốc"
    objects ||..o{ provenance : "nhận dấu nguồn"
    objects ||--o| docs : "định danh Doc"
    docs ||--o{ doc_placements : "đặt trực tiếp theo nhánh"
    docs ||--o{ chapter_docs : "cấu thành chương"
    chapter_placements ||--o{ chapter_docs : "gom Doc"
    objects {
        UUID object_id PK
        TEXT kind
        UUID owner_scope_id FK
        TEXT presence_code
    }
    scope_shared_refs {
        UUID using_scope_id PK, FK
        UUID object_id PK, FK
        TEXT object_kind FK
    }
    provenance {
        UUID provenance_id PK
        UUID dest_object_id FK
        UUID source_object_id "ID nguồn"
        TEXT source_kind
    }
    docs {
        UUID doc_id PK, FK
        TEXT doc_kind
        TEXT language_tag
    }
    doc_placements {
        UUID context_id PK, FK
        UUID doc_id PK, FK
        UUID scope_id FK
        UUID volume_id FK "tùy chọn"
        TEXT sort_key
    }
    chapter_docs {
        UUID context_id PK, FK
        UUID chapter_id PK, FK
        UUID doc_id PK, FK
        TEXT role_code
        INT position
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `objects` | PK `object_id`, UQ `(object_id, kind)`, `owner_scope_id`, `presence_code` | `owner_scope_id → scopes`. Lưu đích đa kiểu và dấu nhận diện cho đích ngoài gói/đã dọn. Vòng đời nội dung, tình trạng ẩn và quyền đọc có nguồn riêng. |
| `scope_shared_refs` | PK `(using_scope_id, object_id)`, `object_kind` | `using_scope_id → scopes`. `(object_id, object_kind) → objects(object_id, kind)`. Kiểm điều kiện Dùng chung và quyền của phạm vi sử dụng. Chiều dùng đi từ phạm vi tiêu thụ tới bản gốc. |
| `provenance` | PK `provenance_id`, `dest_object_id`, `source_object_id?`, `source_kind?`, `source_revision_id?`, `operation_kind` | Đích → `objects`. Nguồn dùng ID có loại, có thể nằm ở kho khác. Nếu nghiệp vụ cam kết mở được một mốc nguồn, bản ghi sở hữu cam kết đó giữ FK tới revision theo mục 3. |
| `docs` | PK `doc_id`, `title`, `doc_kind`, `language_tag`, `lifecycle_code` | Đề xuất `doc_id → objects.object_id`. Chủ sở hữu lấy từ `objects.owner_scope_id`. Vị trí tổ chức đọc từ quan hệ theo ngữ cảnh. |
| `doc_placements` | PK `(context_id, doc_id)`, `scope_id`, `volume_id?`, `sort_key` | FK tới ngữ cảnh, Doc, phạm vi và Quyển nếu có. Thư viện dùng ngữ cảnh Thư viện. Với Truyện, ngữ cảnh và Quyển phải thuộc cùng Truyện, chủ sở hữu Doc phải phù hợp. |
| `chapter_docs` | PK `(context_id, chapter_id, doc_id)`, UQ `(context_id, doc_id)` cho Doc cấu thành, `role_code`, `position` | `(context_id, chapter_id) → chapter_placements`, `doc_id → docs`. Kiểm phạm vi, nhánh, quyền và vai trò. Bản gốc và từng bản dịch là các Doc khác ID. |

`doc_placements` và quan hệ cấu thành `chapter_docs` loại trừ nhau cho cùng `(context_id, doc_id)`. Lõi kiểm bất biến trong giao dịch và khi nhập. **Tạo chương từ bản thảo** thay vị trí trực tiếp bằng vị trí Chương và quan hệ cấu thành trong cùng giao dịch, giữ Doc và revision. Dữ liệu cũ có nhiều vị trí cạnh tranh vào ca rà chuyển đổi. Tag, trích dẫn và danh sách phụ có thể trỏ cùng Doc ở nhiều nơi.

**Quy ước đăng ký đề xuất.** Doc, ý tưởng và hồ sơ Wiki dùng cùng ID với hàng `objects` và lấy chủ sở hữu từ đó. Chương, cảnh và các loại đã có chủ sở hữu theo cha đăng ký khi được dùng làm đích đa kiểu. Phạm vi của hàng đăng ký theo cha. Mỗi lần nối bằng `(object_id, kind)` còn kiểm đối tượng, ngữ cảnh và quyền sử dụng. Ví dụ, truyện A và B có hai dòng `scope_shared_refs` tới cùng ID hồ sơ. Bản sao độc lập có ID mới và dòng `provenance`.

### 2.2. Thiết lập theo phạm vi và mặc định đã nhận

| Bảng | Khóa và trường chính | Đích và cách dùng |
| --- | --- | --- |
| Mặc định Truyện đã nhận | Khóa logic theo Truyện và mã thiết lập, giá trị và phiên bản mặc định | Chụp khi tạo Truyện. Áp lại mặc định Thư viện qua thao tác xem trước và xác nhận. Gói Truyện giữ bộ giá trị đã nhận. |
| `module_preferences` | Khóa logic `(đích cấu hình, module_id)`, `level` | Đích là phạm vi Thư viện/Truyện hoặc Quyển thuộc Truyện tương ứng. Thiếu giá trị riêng nghĩa là kế thừa. Lựa chọn được cố định có bản ghi riêng. |
| `feature_overrides` | Khóa logic `(đích cấu hình, feature_id)`, `enabled` | Dùng cùng đích cấu hình. App ánh xạ tính năng tới mô-đun và áp mức, quyền, mốc và nguồn của thao tác. |
| Policy và ngoại lệ có căn cứ | Mã và phiên bản quy tắc, đích thiết lập hoặc đối tượng, ngữ cảnh, dấu căn cứ và lý do | Policy theo phía được cấu hình. Ngoại lệ chỉ còn hiệu lực khi phạm vi và căn cứ khớp. Hợp đồng DDL được cụ thể hóa theo đợt. |

Ở cấp Truyện, lấy mặc định đã nhận rồi áp lựa chọn của Truyện. Ở cấp Quyển, áp lựa chọn của Quyển theo từng khóa lên giá trị hiệu lực của Truyện. Doc/Chương dùng cấu hình tại vị trí tổ chức trong nhánh. Gói Quyển mang giá trị cha cần cho phục hồi. Bố cục, Viết tiếp, hiển thị và theo dõi cá nhân ở máy. [17 §4.1 và §7](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) · [18 §7.3](../hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md)

Mức mô-đun điều khiển nhận lệnh, phép tra và việc nền. Các bảng nghiệp vụ đã cài và FK của chúng tiếp tục giữ đối tượng và lịch sử đầy đủ. Đóng gói dùng phạm vi sở hữu và danh mục bản ghi của mô-đun.

Với bảng nối hai mô-đun, đợt cài schema khai báo các bảng đích bắt buộc. Ví dụ `wiki_adoptions` đi cùng luồng tiếp nhận Ý tưởng vào Wiki. Quan hệ nhận diện đa kiểu đi qua `objects` khi mô-đun cần hoạt động trước khi có bảng chi tiết của đích.

### 2.3. Lịch sử cấu trúc và trích dẫn

Lệnh dời lưu mã chống lặp, nhánh, đối tượng, vị trí trước–sau, mục lân cận và ngữ cảnh. Dời nhóm trong cùng Truyện/nhánh ghi vị trí, lịch sử, dấu nguồn và biên nhận một lần. Hoàn tác kiểm xung đột. Revision chỉ cần ghim khi thao tác ảnh hưởng nội dung văn bản. Liên kết trích dẫn giữ đích, loại và ngữ cảnh. Trích vùng văn bản giữ revision và lần gắn neo, còn tham chiếu toàn Doc có thể mở bản chính hiện hành. [17 §2.3 và §5.5](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)

## 3. Doc, phiên bản, revision và ba đường mở

### 3.1. Một phiên bản có nhiều mốc ghi bền

```mermaid
erDiagram
    direction TB
    docs ||..o{ doc_versions : "có phiên bản"
    doc_versions ||..o{ doc_revisions : "có mốc lưu"
    content_blobs ||..o{ doc_revisions : "chứa nội dung"
    doc_revisions |o..o{ doc_versions : "làm mốc nguồn"
    doc_revisions ||..o{ doc_checkpoints : "được đánh dấu"
    docs {
        UUID doc_id PK
    }
    doc_versions {
        UUID version_id PK
        UUID doc_id FK
        INT version_no
        UUID source_revision_id FK "tùy chọn"
    }
    doc_revisions {
        UUID revision_id PK
        UUID doc_id FK
        UUID version_id FK
        TEXT content_key FK
        UUID parent_revision_id "dấu lịch sử"
    }
    content_blobs {
        TEXT content_key PK
        INT schema_version
        HASH sha256
        BLOB payload
    }
    doc_checkpoints {
        UUID checkpoint_id PK
        UUID revision_id FK
        TEXT checkpoint_kind
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `doc_versions` | PK `version_id`, UQ `(doc_id, version_id)`, UQ `(doc_id, version_no)`, `label`, `source_revision_id?` | `doc_id → docs`. `(doc_id, source_revision_id) → doc_revisions(doc_id, revision_id)` khi cần giữ nguồn tạo phiên bản. |
| `doc_revisions` | PK `revision_id`, UQ `(doc_id, revision_id)`, UQ `(doc_id, version_id, revision_id)`, `content_key`, `saved_utc_ms`, `parent_revision_id?` | `(doc_id, version_id) → doc_versions(doc_id, version_id)`. `content_key → content_blobs`. Mốc bất biến, dấu cha kỹ thuật có thể giữ dưới dạng ID yếu. |
| `content_blobs` | PK `content_key`, `schema_version`, `sha256`, `codec`, `raw_bytes`, `stored_bytes`, `payload` | Khóa nhận diện từ schema và hash của JSON UTF-8 ổn định trước nén. Nhiều revision có thể dùng một blob. |
| `doc_checkpoints` | PK `checkpoint_id`, `revision_id`, `checkpoint_kind`, `reason?`, `created_utc_ms` | `revision_id → doc_revisions`. Lý do giữ theo mốc tác giả ghim hoặc mốc phiên còn hiệu lực. Khi bản ghi nghiệp vụ đã giữ FK tới revision, dùng chính FK đó làm căn cứ giữ. |

### 3.2. Bản chính chọn tip theo ngữ cảnh

```mermaid
erDiagram
    direction TB
    contexts ||--o{ doc_version_tips : "có tip riêng"
    contexts ||--o{ doc_heads : "có đầu riêng"
    doc_versions ||--o{ doc_version_tips : "được chọn mốc"
    docs ||--o{ doc_heads : "có đầu Doc"
    doc_revisions ||..o{ doc_version_tips : "là mốc tip"
    doc_version_tips |o..o| doc_heads : "được chọn làm chính"
    doc_revisions |o..o{ doc_heads : "là mốc đang viết"
    doc_version_tips {
        UUID context_id PK, FK
        UUID doc_id PK, FK
        UUID version_id PK, FK
        UUID revision_id FK
    }
    doc_heads {
        UUID context_id PK, FK
        UUID doc_id PK, FK
        UUID main_version_id FK "tùy chọn"
        UUID working_revision_id FK "tùy chọn"
    }
```

| Bảng và bộ trường phía con | Khóa đích | Kiểm toàn vẹn |
| --- | --- | --- |
| `doc_version_tips` | PK `(context_id, doc_id, version_id)`, FK tới `contexts(context_id)` và `doc_versions(doc_id, version_id)` | Một tip cho mỗi phiên bản trong một ngữ cảnh. Khóa tới phiên bản cũng có thể được bảo đảm qua FK revision bên dưới. |
| `doc_version_tips(doc_id, version_id, revision_id)` | `doc_revisions(doc_id, version_id, revision_id)` | Tip mang đúng Doc và phiên bản, kể cả khi revision được kế thừa từ điểm rẽ. |
| `doc_heads` | PK `(context_id, doc_id)`, FK tới `contexts(context_id)` và `docs(doc_id)` | Một đầu Doc ở mỗi ngữ cảnh có sử dụng Doc. |
| `doc_heads(context_id, doc_id, main_version_id)` | `doc_version_tips(context_id, doc_id, version_id)` | Cùng ngữ cảnh và cùng Doc. Khi chưa chọn, lối mở thường dùng quy tắc phiên bản mặc định của thiết kế. |
| `doc_heads(doc_id, working_revision_id)` | `doc_revisions(doc_id, revision_id)` | Cùng Doc. Lõi còn kiểm revision có hiệu lực trong ngữ cảnh, gồm mốc kế thừa hợp lệ. |

| Lối mở | Đường qua trường |
| --- | --- |
| **Mở thường và tìm mặc định** | `doc_heads.main_version_id → doc_version_tips.revision_id → doc_revisions.content_key → content_blobs`. |
| **Viết tiếp** | Đọc `local_resume_points` của máy hiện tại theo [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#dich-mo-tai-lieu). Đích hợp lệ mở đúng revision. Mất đích trong Doc dùng lối mở thường. Mất neo vị trí chỉ đổi vị trí trên bản đã chọn. `doc_heads.working_revision_id` bảo toàn đầu làm việc của dự án để mở qua phiên bản. |
| **Bản đã rà, gửi, đăng hoặc ghim** | FK từ bản ghi đã xác nhận → `doc_revisions.revision_id` được giữ. Ví dụ cùng một Doc có thể mở thường ở v3, viết tiếp v5, mở bản đã gửi v3.2. |

## 4. Tài nguyên và byte ảnh

```mermaid
erDiagram
    direction TB
    scopes ||..o{ assets : "sở hữu tài nguyên"
    asset_objects ||..o{ assets : "có cùng byte"
    assets ||--o{ content_assets : "xuất hiện trong blob"
    content_blobs ||--o{ content_assets : "tham chiếu ảnh"
    assets |o..o{ stories : "làm bìa"
    assets {
        UUID asset_id PK
        UUID owner_scope_id FK
        HASH asset_sha256 FK
        TEXT display_name
        TEXT mime_type
    }
    asset_objects {
        HASH sha256 PK
        INT byte_size
    }
    content_assets {
        TEXT content_key PK, FK
        UUID asset_id PK, FK
    }
```

| Bảng | Khóa và trường chính | Đích nối |
| --- | --- | --- |
| `asset_objects` | PK `sha256`, `byte_size` | Byte ở đường dẫn tương đối suy từ hash. Kiểm độ dài và hash file. |
| `assets` | PK `asset_id`, `owner_scope_id`, `asset_sha256`, `display_name`, `mime_type` | `owner_scope_id → scopes`, `asset_sha256 → asset_objects.sha256`. Thay byte tạo asset ID mới. |
| `content_assets` | PK `(content_key, asset_id)` | Hai FK tới `content_blobs` và `assets`. Vị trí ảnh, mô tả và kích cỡ trình bày theo node trong cây Doc. |
| Đích ảnh riêng của nghiệp vụ | Ví dụ `stories.cover_asset_id`, `wiki_profiles.cover_asset_id?` và `share_item_assets†` | Chủ sở hữu ghi tham chiếu về `assets.asset_id`. Tập giữ còn gồm ảnh của gói đã gửi và mốc cũ. |

`content_assets` lập khi ghi blob. Ví dụ 12 revision trỏ cùng blob có ba ảnh thì blob có ba dòng nối ảnh. Một ảnh cùng byte có thể được dùng qua nhiều asset ID và chỉ có một file hash.

## 5. Neo, lần gắn và căn cứ

```mermaid
erDiagram
    direction TB
    docs ||..o{ text_anchors : "có neo"
    contexts ||..o{ text_anchors : "đặt trong nhánh"
    text_anchors ||--o{ anchor_revisions : "có lần gắn"
    doc_revisions ||..o{ anchor_revisions : "cố định trên mốc"
    anchor_revisions |o..o{ relation_evidence : "làm căn cứ"
    objects ||..o{ relation_evidence : "liên kết được xác nhận"
    text_anchors {
        UUID anchor_id PK
        UUID doc_id FK
        UUID context_id FK
        INT current_binding_no FK
    }
    anchor_revisions {
        UUID anchor_id PK, FK
        INT binding_no PK
        UUID revision_id FK
        UUID start_paragraph_id
        INT start_offset
        UUID end_paragraph_id
        INT end_offset
    }
    relation_evidence {
        UUID evidence_id PK
        UUID link_object_id FK
        TEXT link_kind FK
        UUID anchor_id FK
        INT binding_no FK
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `text_anchors†` | PK `anchor_id`, `doc_id`, `context_id`, `current_binding_no?`, `anchor_role` | Hai FK tới Doc và ngữ cảnh. `(anchor_id, current_binding_no) → anchor_revisions(anchor_id, binding_no)`. Neo làm việc chọn lần gắn còn hợp lệ. |
| `anchor_revisions†` | PK `(anchor_id, binding_no)`, `revision_id`, `start_paragraph_id`, `start_offset`, `end_paragraph_id`, `end_offset`, `boundary_excerpt?`, `attachment_code` | Neo → `text_anchors`. Revision → `doc_revisions`, kiểm cùng Doc. ID đoạn tra trong cây của revision. Offset là Unicode scalar, đầu gồm và cuối loại trừ. |
| `relation_evidence†` | PK `evidence_id`, `context_id`, `link_object_id`, `link_kind`, `anchor_id?`, `binding_no?`, `basis_role`, căn cứ khác theo loại | `(link_object_id, link_kind) → objects` của loại liên kết đã được đăng ký. Nếu có neo, bộ `(anchor_id, binding_no) → anchor_revisions`. Phạm vi được kiểm theo bản ghi liên kết. |

Neo dùng làm căn cứ lịch sử trỏ bộ `(anchor_id, binding_no)` chính xác. Mỗi lần gắn có cả hai biên trong Doc/revision đó. Gắn lại tạo lần gắn mới. Giữ mốc cũ theo tập tham chiếu còn bảo vệ. Với phần cảnh, gán độc lập cho vai trò Dàn ý và Bản văn theo §7.1. Khi mất căn cứ an toàn, Timeline giữ việc cần gắn lại cùng vai trò và lần gắn gốc.

## 6. Ý tưởng và Wiki Cơ bản

### 6.1. Ý tưởng dùng theo đích, Wiki ghi lượt tiếp nhận

```mermaid
erDiagram
    direction TB
    objects ||--o| ideas : "định danh ý"
    ideas ||..o{ idea_uses : "được dùng nhiều nơi"
    objects ||..o{ idea_uses : "là đích sử dụng"
    idea_uses ||..o{ idea_use_milestones : "có mốc gieo hoặc thu"
    ideas ||..o{ wiki_adoptions : "làm nguồn tiếp nhận"
    wiki_profiles ||..o{ wiki_adoptions : "nhận phần đã duyệt"
    ideas {
        UUID idea_id PK, FK
        UUID body_doc_id FK
        TEXT lifecycle_code
    }
    idea_uses {
        UUID use_id PK
        UUID idea_id FK
        UUID context_id FK
        UUID target_object_id FK
        TEXT target_kind FK
        TEXT use_code
    }
    idea_use_milestones {
        UUID milestone_id PK
        UUID use_id FK
        TEXT milestone_kind
    }
    wiki_adoptions {
        UUID adoption_id PK
        UUID idea_id FK
        UUID profile_id FK
        UUID context_id FK
        UUID operation_id UK
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `ideas` | PK `idea_id`, `title`, `body_doc_id?`, `lifecycle_code` | `idea_id → objects` loại Ý tưởng. `body_doc_id → docs` khi nội dung dài. Tạo được trước khi có đích sử dụng. |
| `idea_uses` | PK `use_id`, `idea_id`, `context_id`, `target_object_id`, `target_kind`, `use_code`, `anchor_id?`, `binding_no?` | `idea_id → ideas`, `context_id → contexts`, `(target_object_id, target_kind) → objects`. Neo nếu có dùng bộ khóa mục 5. Hai vị trí có thể là hai lượt. Thử lại cùng thao tác dùng lại kết quả đã ghi. |
| `idea_use_milestones` | PK `milestone_id`, `use_id`, `milestone_kind`, `anchor_id?`, `binding_no?`, `recorded_utc_ms` | `use_id → idea_uses`, neo tới lần gắn nếu đã có. Kiểu mốc cho biết gieo hay thu hoạch. |
| `wiki_adoptions` | PK `adoption_id`, `idea_id`, `profile_id`, `context_id`, UQ `operation_id`, `source_revision_id?` | FK tới ý, hồ sơ, ngữ cảnh và revision nguồn khi đã duyệt từ một mốc cụ thể. Dấu thao tác chống lặp áp theo một kết quả tiếp nhận. Chủ sở hữu Wiki ghi phần nội dung đã duyệt trong cùng giao dịch. |

Nhãn đã dùng và đã vào Wiki tính từ `idea_uses` và `wiki_adoptions`. Cùng một ý có thể đã dùng ở nhánh này và mới dự định dùng ở nhánh khác. Tag và ghi chú thuộc mô-đun sở hữu, dùng danh mục định danh chung khi cần chia sẻ.

### 6.2. Hồ sơ đa loại, bí danh và quan hệ

```mermaid
erDiagram
    direction TB
    objects ||--o| wiki_profiles : "định danh hồ sơ"
    objects ||..o{ wiki_relations : "đầu nguồn và đích"
    wiki_profiles ||--|{ wiki_profile_types : "mang nhiều loại"
    wiki_profiles ||..o{ wiki_names : "có tên và bí danh"
    wiki_profiles ||..o{ wiki_attributes : "có thuộc tính"
    wiki_profiles {
        UUID profile_id PK, FK
        UUID body_doc_id FK
        UUID cover_asset_id FK
        TEXT lifecycle_code
    }
    wiki_profile_types {
        UUID profile_id PK, FK
        TEXT type_code PK
    }
    wiki_names {
        UUID name_id PK
        UUID profile_id FK
        TEXT language_tag
        TEXT name_text
    }
    wiki_attributes {
        UUID attribute_id PK
        UUID profile_id FK
        TEXT attribute_code
        JSON value
    }
    wiki_relations {
        UUID context_id PK, FK
        UUID relation_id PK
        UUID source_object_id FK
        TEXT source_kind FK
        UUID target_object_id FK
        TEXT target_kind FK
        TEXT relation_code
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `wiki_profiles` | PK `profile_id`, `title`, `body_doc_id?`, `cover_asset_id?`, `lifecycle_code` | `profile_id → objects` loại Hồ sơ. Doc và ảnh dùng FK chuyên biệt. |
| `wiki_profile_types` | PK `(profile_id, type_code)` | `profile_id → wiki_profiles`. Tạo hồ sơ và loại đầu trong một giao dịch. Một vật phẩm có ý thức giữ nhiều loại trên cùng ID. |
| `wiki_names` | PK `name_id`, `profile_id`, `language_tag`, `name_text`, `name_role`, `review_code` | `profile_id → wiki_profiles`. Tên ưu tiên và tên đã duyệt do Wiki quyết định theo ngôn ngữ và ngữ cảnh. |
| `wiki_attributes` | PK `attribute_id`, `profile_id`, `attribute_code`, `value` | `profile_id → wiki_profiles`. Kiểu giá trị, đơn vị và điều kiện nhiều giá trị được xác định theo từ điển thuộc tính. |
| `wiki_relations` | PK `(context_id, relation_id)`, bộ nguồn `(source_object_id, source_kind)`, bộ đích `(target_object_id, target_kind)`, `relation_code` | Hai FK có loại tới `objects(object_id, kind)`, một FK tới `contexts`. Kiểm hướng, loại hai đầu và phạm vi dùng. Chống lặp theo ngữ cảnh, loại quan hệ, hai đầu và điều kiện phân biệt được định nghĩa cho loại đó. Các căn cứ của liên kết đã đăng ký dùng mục 5. |

### 6.3. Vị trí Ý tưởng và Wiki theo Quyển

| Quan hệ logic | Khóa, trường và điều kiện |
|---|---|
| `idea_placements†` | Tùy chọn theo PK `(context_id, idea_id)`, `volume_id`. FK tới ngữ cảnh, ý tưởng và Quyển. |
| `wiki_profile_placements†` | Tùy chọn theo PK `(context_id, profile_id)`, `volume_id`. FK tới ngữ cảnh, hồ sơ và Quyển. |

Một vị trí theo đối tượng và nhánh. Ngữ cảnh, Quyển và `objects.owner_scope_id` của mục phải cùng Truyện. Mục gốc giữ ID, phạm vi sở hữu và dữ liệu ở bảng mô-đun. Khi thiếu vị trí Quyển, duyệt ở phạm vi gốc theo quyền. Đọc mục của Truyện cha qua phạm vi hoặc quan hệ hợp lệ. Đọc mục Dùng chung cấp Thư viện qua `scope_shared_refs`. Tạo và duyệt vị trí được trước khi có Chapter. Các trường và tên quan hệ là biểu diễn logic. [17 §2.4](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#vi-tri-cong-cu-theo-quyen)

## 7. Timeline và các trục của truyện

### 7.1. Được kể · Arc, cảnh, phần cảnh và neo

```mermaid
erDiagram
    direction TB
    contexts ||--o{ scenes : "có cảnh theo nhánh"
    contexts ||--o{ arcs : "có Arc theo nhánh"
    scenes ||..o{ scene_parts : "có phần cảnh"
    scenes |o..o{ arc_members : "thuộc Arc theo cảnh"
    chapter_placements |o..o{ arc_members : "thuộc Arc theo chương"
    arcs ||..o{ arc_members : "có thành viên"
    scene_parts ||..o{ timeline_anchor_issues : "phát sinh việc gắn lại"
    scenes {
        UUID context_id PK, FK
        UUID scene_id PK
        UUID volume_id FK "vị trí lập kế hoạch tùy chọn"
        TEXT title
    }
    scene_parts {
        UUID context_id PK, FK
        UUID scene_part_id PK
        UUID scene_id FK
        TEXT part_order
        UUID outline_anchor_id FK "tùy chọn"
        INT outline_binding_no FK "tùy chọn"
        UUID prose_anchor_id FK "tùy chọn"
        INT prose_binding_no FK "tùy chọn"
    }
    arcs {
        UUID context_id PK, FK
        UUID arc_id PK
        TEXT title
    }
    arc_members {
        UUID member_id PK
        UUID context_id FK
        UUID arc_id FK
        UUID scene_id FK
        UUID chapter_id FK
    }
    timeline_anchor_issues {
        UUID issue_id PK
        UUID context_id FK
        UUID scene_part_id FK
        TEXT anchor_role
        UUID original_anchor_id FK
        INT original_binding_no FK
        TEXT issue_code
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `scenes` | PK `(context_id, scene_id)`, `title`, `summary?`, `planning_code`, `volume_id?` | `context_id → contexts`. Quyển nếu có là vị trí lập kế hoạch trong cùng Truyện. Cảnh có thể có 0 Chapter hoặc Doc và được kế thừa ID qua nhánh. |
| `scene_parts` | PK `(context_id, scene_part_id)`, UQ `(context_id, scene_id, scene_part_id)`, `scene_id`, `part_order`, hai cặp tùy chọn `(outline_anchor_id, outline_binding_no)` và `(prose_anchor_id, prose_binding_no)` | FK ghép tới cảnh và tới `anchor_revisions(anchor_id, binding_no)` theo từng vai trò. Có đủ hoặc thiếu toàn bộ cặp. Trong một vai trò, hai biên cùng Doc/revision và ngữ cảnh hợp lệ. Giữa hai vai trò, Doc/revision có thể khác. |
| `arcs` | PK `(context_id, arc_id)`, `title`, mốc mở/khép tùy chọn | `context_id → contexts`. |
| `arc_members` | PK `member_id`, `context_id`, `arc_id`, `scene_id?`, `chapter_id?`, thứ tự trong Arc nếu dùng | FK ghép tới `arcs`. Mỗi thành viên chọn đúng một đích, tới `scenes(context_id, scene_id)` hoặc `chapter_placements(context_id, chapter_id)`. Chặn lặp theo Arc và đích. |
| `timeline_anchor_issues` | PK `issue_id`, `context_id`, `scene_part_id`, `anchor_role`, `original_anchor_id`, `original_binding_no`, `issue_code`, kết quả xử lý tùy chọn | FK ghép tới phần cảnh và lần gắn gốc. Tái kiểm cùng việc còn mở dùng lại bản ghi theo phần, vai trò và lần gắn. Giữ mốc lịch sử theo §5. |

Một phần có thể chưa có neo, chỉ có Dàn ý, chỉ có Bản văn hoặc có cả hai. Gắn Bản văn giữ nguồn Dàn ý. Vị trí kể đi qua Doc của neo Bản văn và quan hệ hiện hành của Doc. Cảnh nhiều phần có thể trải qua nhiều Chương hoặc Quyển. Phạm vi lập kế hoạch của cảnh vẫn đọc từ `scenes.volume_id`. [17 §6.1](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#neo-va-phan-canh)

### 7.2. Xảy ra · Sự kiện, dòng, mốc và lần đặt

```mermaid
erDiagram
    direction TB
    contexts ||--o{ timelines : "có dòng"
    contexts ||--o{ events : "có sự kiện"
    timelines ||--o{ world_points : "có mốc"
    events ||..o{ event_placements : "được đặt"
    timelines ||..o{ event_placements : "đặt trên dòng"
    world_points |o..o{ event_placements : "làm biên đầu hoặc cuối"
    timelines {
        UUID context_id PK, FK
        UUID timeline_id PK
        TEXT timeline_kind
    }
    events {
        UUID context_id PK, FK
        UUID event_id PK
        TEXT title
    }
    world_points {
        UUID context_id PK, FK
        UUID timeline_id PK, FK
        UUID point_id PK
        TEXT coordinate_kind
    }
    event_placements {
        UUID placement_id PK
        UUID context_id FK
        UUID event_id FK
        UUID timeline_id FK
        UUID start_point_id FK
        UUID end_point_id FK
        TEXT placement_code
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `timelines` | PK `(context_id, timeline_id)`, `timeline_kind`, `name`, quy ước dòng nếu có | `context_id → contexts`. |
| `events` | PK `(context_id, event_id)`, `title`, `summary?` | `context_id → contexts`. Sự kiện có thể được ghi trước khi đặt mốc. |
| `world_points` | PK `(context_id, timeline_id, point_id)`, `coordinate_kind`, `coordinate_value?` | `(context_id, timeline_id) → timelines`. Kiểu và giá trị định vị theo quy ước dòng hoặc lịch. |
| `event_placements` | PK `placement_id`, `context_id`, `event_id`, `timeline_id`, `start_point_id?`, `end_point_id?`, `placement_code`, mốc chốt tùy chọn | FK ghép tới Event và Timeline. Mỗi mốc đầu/cuối nếu có nối `world_points(context_id, timeline_id, point_id)`. Có thể giữ các lần thử. Lối tra thường chọn lần chốt hiệu lực của sự kiện trên dòng đang tra. |
| `event_constraints†` | PK `constraint_id`, `context_id`, `left_event_id`, `right_event_id`, `constraint_code`, căn cứ tùy chọn | Hai FK ghép cùng ngữ cảnh tới `events`. Biểu diễn trước, sau hoặc đồng thời. Quan hệ nhân quả có loại nghiệp vụ riêng. |

### 7.3. Căn cứ phân biệt có mặt, được nhắc, tham gia và POV

```mermaid
erDiagram
    direction TB
    objects ||..o{ timeline_mentions : "là đối tượng được ghi"
    scenes |o..o{ timeline_mentions : "ghi theo cảnh"
    chapter_placements |o..o{ timeline_mentions : "ghi theo chương"
    events ||..o{ event_participants : "có vai trò tham gia"
    objects ||..o{ event_participants : "là người tham gia"
    scenes ||..o{ tellings : "có lần kể"
    events ||..o{ tellings : "được kể lại"
    timeline_mentions {
        UUID mention_id PK
        UUID context_id FK
        UUID subject_object_id FK
        TEXT subject_kind FK
        TEXT mention_code
        UUID scene_id FK
        UUID chapter_id FK
    }
    event_participants {
        UUID participant_id PK
        UUID context_id FK
        UUID event_id FK
        UUID subject_object_id FK
        TEXT subject_kind FK
        TEXT role_code
    }
    tellings {
        UUID telling_id PK
        UUID context_id FK
        UUID scene_id FK
        UUID event_id FK
        UUID pov_object_id FK
        TEXT pov_kind FK
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `timeline_mentions` | PK `mention_id`, `context_id`, `subject_object_id`, `subject_kind`, `mention_code`, `chapter_id?`, `scene_id?`, `scene_part_id?`, neo tùy chọn | Chủ thể qua `objects`. Đích đúng một cấp chương hoặc cảnh qua khóa ghép của ngữ cảnh. Phần cảnh nếu có phải thuộc đúng cảnh. `mention_code` phân biệt có mặt với được nhắc. |
| `event_participants†` | PK `participant_id`, `context_id`, `event_id`, `subject_object_id`, `subject_kind`, `role_code` | FK ghép tới Event và `objects`. Sự tham gia thuộc trục sự kiện. |
| `tellings†` | PK `telling_id`, `context_id`, `scene_id`, `scene_part_id?`, `event_id`, `pov_object_id?`, `pov_kind?` | FK ghép tới Event, Scene và phần cảnh khi có. POV chọn đích được phép qua `objects(object_id, kind)`. Một sự kiện có thể có nhiều lượt kể hoặc POV. |

Cảnh và sự kiện dùng được khi chưa có Hồ sơ Wiki. Chủ thể có dữ liệu được nối khi có căn cứ và đủ quyền. Kết quả tại chương chỉ quy về cảnh hoặc phần được gắn. Dữ kiện ở cấp cảnh kéo qua hai chương có thể ghi ở cấp cảnh hoặc chỉ rõ phần để biết chương nào thực sự có đoạn.

## 8. Wiki Nâng cao · Hiệu lực, tri thức và tiết lộ

### 8.1. Khoảng hiệu lực theo dòng thế giới

```mermaid
erDiagram
    direction TB
    wiki_profiles ||..o{ wiki_fact_intervals : "có giá trị theo thời gian"
    wiki_relations ||..o{ wiki_relation_intervals : "có đợt hiệu lực"
    timelines ||--o{ world_points : "xác định trục mốc"
    world_points |o..o{ wiki_fact_intervals : "làm biên độc lập"
    world_points |o..o{ wiki_relation_intervals : "làm biên độc lập"
    events |o..o{ wiki_fact_intervals : "đổi giá trị"
    events |o..o{ wiki_relation_intervals : "đổi hiệu lực"
    wiki_fact_intervals {
        UUID fact_id PK
        UUID profile_id FK
        UUID context_id FK
        UUID timeline_id FK
        TEXT attribute_code
        JSON value
        TEXT start_mode
        TEXT end_mode
    }
    wiki_relation_intervals {
        UUID interval_id PK
        UUID context_id FK
        UUID relation_id FK
        UUID timeline_id FK
        TEXT start_mode
        TEXT end_mode
    }
```

| Bảng hoặc nhóm trường | Khóa và ánh xạ | Quy tắc |
| --- | --- | --- |
| `wiki_fact_intervals` | PK `fact_id`, `profile_id → wiki_profiles`, `(context_id, timeline_id) → timelines`, `attribute_code`, `value` | Giữ giá trị theo khoảng có dữ kiện. So mã thuộc tính với từ điển của Wiki. |
| `wiki_relation_intervals` | PK `interval_id`, `(context_id, relation_id) → wiki_relations`, `(context_id, timeline_id) → timelines` | Kế thừa hai đầu và loại từ quan hệ. Một quan hệ có thể có nhiều khoảng. |
| Biên của hai bảng | Mỗi phía có `*_mode`, `*_point_id?`, `*_event_id?`, `*_event_edge?` | Chọn mốc cố định qua `world_points(context_id, timeline_id, point_id)`, hoặc sự kiện cùng ngữ cảnh qua `events(context_id, event_id)` và biên của lần đặt đã chốt trên dòng đó. Dạng chưa biết và dạng tiếp diễn có mã riêng. |

Khoảng xác định dùng **[bắt đầu, kết thúc)**. Biên theo sự kiện đọc lần chốt hiện hành, biên cố định tiếp tục dùng mốc đã chọn. Các giá trị loại trừ chồng khoảng tạo cảnh báo có căn cứ. Tra chương bất kỳ tính từ dữ kiện và giới hạn tương ứng, vì vậy khối lượng lưu theo số khoảng có dữ kiện.

### 8.2. Được biết · Mệnh đề, niềm tin và phần đã lộ

```mermaid
erDiagram
    direction TB
    wiki_profiles ||..o{ wiki_claims : "là chủ thể mệnh đề"
    wiki_profiles ||..o{ wiki_knowledge : "biết hoặc tin"
    wiki_claims ||..o{ wiki_knowledge : "có góc nhìn"
    wiki_claims ||..o{ wiki_reveals : "có phần tiết lộ"
    scenes |o..o{ wiki_reveals : "có mốc cấp cảnh"
    anchor_revisions |o..o{ wiki_reveals : "có mốc chính xác"
    wiki_claims {
        UUID context_id PK, FK
        UUID claim_id PK
        UUID subject_profile_id FK
        TEXT claim_kind
        TEXT truth_code
        TEXT canon_code
    }
    wiki_knowledge {
        UUID knowledge_id PK
        UUID context_id FK
        UUID claim_id FK
        UUID knower_profile_id FK
        TEXT belief_code
    }
    wiki_reveals {
        UUID reveal_id PK
        UUID context_id FK
        UUID claim_id FK
        UUID scene_id FK
        UUID anchor_id FK
        INT binding_no FK
        TEXT audience_code
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `wiki_claims` | PK `(context_id, claim_id)`, `subject_profile_id`, `claim_kind`, `truth_code`, `canon_code`, `statement` | FK tới hồ sơ và ngữ cảnh. Bản chất hoặc vỏ bọc có thể tồn tại trước mốc tiết lộ. |
| `wiki_knowledge` | PK `knowledge_id`, `context_id`, `claim_id`, `knower_profile_id`, `belief_code`, căn cứ và mốc tùy chọn | FK ghép tới `wiki_claims`. Ai biết/tin đọc từ `wiki_profiles`. Mốc thế giới nếu có phải mang đúng dòng, mốc văn bản dùng lần gắn neo. |
| `wiki_reveals` | PK `reveal_id`, `context_id`, `claim_id`, `scene_id?`, `scene_part_id?`, `anchor_id?`, `binding_no?`, người nhận hoặc `audience_code`, phần nội dung lộ | FK ghép tới Mệnh đề và đích cảnh/phần cảnh khi có. Neo tới lần gắn đã xác nhận. Người nhận là đối tượng nội bộ hoặc nhóm theo hợp đồng người nhận. |

Neo xác nhận ở đoạn hoặc phần cảnh được ưu tiên. Mốc cấp cảnh chỉ có hiệu lực ở biên cuối xác định được. Xếp theo thứ tự của nhánh đang xem. Đường xuất kiểm mốc và quyền trước khi đưa tên, bí danh, trích đoạn hay tổng số vào gói.

## 9. Bản dịch, xuất chương, chia sẻ và góp ý

### 9.1. Nguồn dịch và cặp mốc đã rà

```mermaid
erDiagram
    direction TB
    doc_versions ||..o{ translation_sources : "là phiên bản dịch"
    doc_revisions |o..o{ translation_sources : "là mốc nguồn"
    translation_sources ||..o{ alignment_groups : "có nhóm ánh xạ"
    alignment_groups ||--o{ alignment_members : "có các thành viên"
    translation_sources ||..o{ translation_reviews : "có lượt rà"
    doc_revisions ||..o{ translation_reviews : "giữ hai mốc đã rà"
    translation_sources {
        UUID source_binding_id PK
        UUID context_id FK
        UUID translated_version_id FK
        UUID source_revision_id FK
        JSON external_source_ref
    }
    alignment_groups {
        UUID group_id PK
        UUID source_binding_id FK
    }
    alignment_members {
        UUID group_id PK, FK
        INT member_no PK
        TEXT side_code
        UUID anchor_id FK
        INT binding_no FK
    }
    translation_reviews {
        UUID review_id PK
        UUID source_binding_id FK
        UUID source_revision_id FK
        UUID translated_revision_id FK
        INT reviewed_utc_ms
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `translation_sources` | PK `source_binding_id`, `context_id`, `translated_version_id`, `source_revision_id?`, `external_source_ref?`, căn cứ xác nhận | FK tới ngữ cảnh, phiên bản dịch và revision nguồn nếu có trong kho. Doc/phiên bản nguồn suy từ revision. Gói chọn phần có thể ghi bộ ID nguồn có loại ở `external_source_ref` khi hợp đồng cho phép. Một nguồn hiệu lực theo phiên bản dịch và ngữ cảnh. Lượt rà cũ giữ liên kết cũ khi chọn nguồn mới. |
| `alignment_groups` | PK `group_id`, `source_binding_id`, phương án tách/gộp nếu có | `source_binding_id → translation_sources`. |
| `alignment_members` | PK `(group_id, member_no)`, `side_code`, bộ neo hoặc ngữ cảnh/cảnh | FK tới nhóm, tới lần gắn neo hoặc cảnh đã chọn. Kiểm đích thuộc phía nguồn/dịch tương ứng. |
| `translation_reviews` | PK `review_id`, `source_binding_id`, `source_revision_id`, `translated_revision_id`, `reviewed_utc_ms`, phạm vi rà | Hai FK riêng tới `doc_revisions.revision_id` và FK tới nguồn dịch. Kiểm đúng cặp Docs, phiên bản đích và phạm vi. So mốc hiện hành với cặp đã rà để tính **Cần rà**. |

### 9.2. Bản xuất theo đúng mốc và góp ý trả về

```mermaid
erDiagram
    direction TB
    contexts ||..o{ share_packages : "xác định phạm vi chia sẻ"
    share_packages ||--|{ share_items : "chứa mục đã duyệt"
    doc_revisions |o..o{ share_items : "cung cấp bản văn cố định"
    share_packages |o..o{ feedback_items : "nhận góp ý"
    doc_revisions ||..o{ feedback_items : "là bản được góp ý"
    doc_revisions |o..o{ feedback_items : "là bản đã xử lý"
    share_packages {
        UUID package_id PK
        UUID context_id FK
        TEXT format_code
        TEXT purpose_code
        JSON recipient_rule
        JSON reveal_limit
    }
    share_items {
        UUID package_id PK, FK
        INT item_no PK
        TEXT item_kind
        UUID revision_id FK
        JSON approved_snapshot
    }
    feedback_items {
        UUID feedback_id PK
        UUID package_id FK
        UUID received_revision_id FK
        UUID resolved_revision_id FK
        TEXT resolution_code
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `share_packages` | PK `package_id`, `context_id`, `format_code`, `purpose_code`, `recipient_rule`, `reveal_limit`, `exported_utc_ms?` | `context_id → contexts`. Phạm vi và người nhận được xác định lúc duyệt. Gói đã xuất có tập mục cố định. |
| `share_items` | PK `(package_id, item_no)`, `item_kind`, `revision_id?`, `approved_snapshot?` và codec, vùng được duyệt nếu có | `package_id → share_packages`. Mục bản văn giữ FK tới revision. Mục ngữ cảnh giữ ảnh chụp đã duyệt. Thứ tự xuất lấy từ tập mục lúc chốt. |
| `share_item_assets†` | PK `(package_id, item_no, asset_id)` | FK ghép tới `share_items`, FK tới `assets`. Dùng khi ảnh thuộc phần ngữ cảnh đã duyệt và cần mở lại. Ảnh từ cây Doc theo `content_assets`. |
| `feedback_items` | PK `feedback_id`, `package_id?`, `received_revision_id`, `resolved_revision_id?`, neo nhận nếu có, `resolution_code` | Ba FK theo gói và hai revision. Khi có gói, kiểm mốc nhận thuộc tập mục đã xuất. Lượt xử lý giữ ID mốc đã áp dụng và vị trí theo căn cứ. |

**Đường xuất theo chương.** Chọn `chapter_placements` theo ngữ cảnh và thứ tự. Lấy `chapter_docs` theo ngôn ngữ/vai trò rồi chốt danh sách `revision_id`. Tác vụ xuất đọc revision, blob và ảnh đã giữ. Markdown và các bộ chuyển DOCX/PDF/HTML/EPUB theo phạm vi phát hành dùng cùng nguồn. `op_jobs.format_code` theo dõi định dạng tác vụ, `share_items` giữ mốc đã chia sẻ khi có bản ghi nghiệp vụ.

## 10. Tiến độ, đích đăng và lần đăng

```mermaid
erDiagram
    direction TB
    stories ||..o{ publication_targets : "có nơi đăng"
    chapters ||..o{ work_progress : "có xác nhận tiến độ"
    chapters ||..o{ publication_records : "được đăng"
    publication_targets |o..o{ work_progress : "dùng khi sẵn sàng đăng"
    publication_targets ||..o{ publication_records : "nhận lần đăng"
    doc_revisions ||..o{ work_progress : "là mốc xác nhận"
    publication_records ||--o{ publication_record_revisions : "ghim nội dung theo thứ tự"
    doc_revisions ||..o{ publication_record_revisions : "là mốc đã đăng"
    work_progress {
        UUID progress_id PK
        UUID context_id FK
        UUID chapter_id FK
        UUID target_id FK
        UUID revision_id FK
        TEXT language_tag
        TEXT stage_code
    }
    publication_targets {
        UUID target_id PK
        UUID story_id FK
        TEXT name
    }
    publication_records {
        UUID publication_id PK
        UUID context_id FK
        UUID chapter_id FK
        UUID target_id FK
        TEXT language_tag
        INT published_utc_ms
    }
    publication_record_revisions {
        UUID publication_id PK, FK
        INT position PK
        UUID doc_id FK
        UUID revision_id FK
    }
```

| Bảng | Khóa và trường chính | Đích nối và điều kiện |
| --- | --- | --- |
| `work_progress` | PK `progress_id`, `context_id`, `chapter_id`, `language_tag`, `stage_code`, `target_id?`, `revision_id`, `confirmed_utc_ms`, `revoked_utc_ms?` | FK tới ngữ cảnh, chương và revision. Sẵn sàng đăng có đích. Khi ghi, kiểm mốc thuộc Doc của chương/nhánh và khớp ngôn ngữ. |
| `publication_targets` | PK `target_id`, `story_id`, `name`, loại hoặc mã nền tảng nếu có | `story_id → stories`. |
| `publication_records` | PK `publication_id`, `context_id`, `chapter_id`, `target_id`, `language_tag`, `published_utc_ms`, `published_link?` | FK tới ngữ cảnh, Chương và đích. Đích cùng Truyện. Lần đăng đã xác nhận có thể chờ gắn bản trong lịch sử Chương. |
| `publication_record_revisions†` | PK logic `(publication_id, position)`, `doc_id`, `revision_id` | Mỗi dòng ghim một revision của Doc trong tập đã công bố theo thứ tự. Version xác định qua revision. Lõi kiểm Doc, nhánh, Chương và ngôn ngữ tại lúc xác nhận. Chốt tập revision hoàn chỉnh trong cùng giao dịch. |

Cùng chương, nhánh, ngôn ngữ và nơi đăng có thể có nhiều lần đăng. Nhãn **Đã đăng** của bản chỉ tính từ mốc đã gắn ở đúng đích. Khi chưa gắn tập revision, hiện **Có lần đăng đã xác nhận · Chưa gắn bản** ở lịch sử Chương. **Có bản cập nhật chờ đăng** đọc từ xác nhận Sẵn sàng đăng mới hơn ở đúng đích. Đổi Quyển hoặc vị trí kể giữ mốc và thứ tự của tập revision đã công bố. Tiến độ đã xác nhận và mốc được ghim có thể mở lại sau khi thứ tự hiện hành đổi.

## 11. Viết tiếp, khung và Hành trình viết cục bộ

### 11.1. Vị trí làm việc trên máy

| Bảng đề xuất | Khóa và trường chính | Đích và cách dùng |
| --- | --- | --- |
| `local_resume_points†` | PK `(workspace_key, resume_kind, resume_key)`, `context_id`, `doc_id`, `version_id?`, `revision_id?`, vị trí/neo con trỏ và cuộn | Điểm theo Doc hoặc không gian. Kiểm đúng đích nội dung của điểm cục bộ rồi mới kiểm tọa độ. Thiếu đích hợp lệ áp đường dự phòng của [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#dich-mo-tai-lieu). |
| `local_panes†` | PK `(workspace_key, pane_id)`, vai trò khung, đích, vị trí đọc, bố cục, lựa chọn khóa | Đích Doc/revision là ID cục bộ được đối chiếu theo khung. Quyền ghi được lõi cấp trong phiên. |
| `local_pane_history†` | PK `(workspace_key, pane_id, entry_no)`, đích, vị trí trở lại, mốc mở | FK ghép tới `local_panes`. Lịch sử dùng ID yếu tới Doc, phiên bản hoặc revision. |

Khi xác nhận đổi bản chính, lõi cập nhật điểm Doc và điểm không gian nếu đang trỏ đúng Doc/nhánh. Sau khi nhập gói trên máy mới, thiếu điểm cục bộ thì Viết tiếp trong Doc dùng lối mở thường. Bản làm việc từ gói có thể mở từ danh sách phiên bản. Viết tiếp cấp không gian cần có Doc hoặc khung chính hợp lệ, nếu thiếu thì mở Thư viện.

### 11.2. Phiên sử dụng, phiên viết, khoảng và số đếm

```mermaid
erDiagram
    direction TB
    local_activity_sessions |o..o{ local_activity_sessions : "phiên viết thuộc phiên sử dụng"
    local_activity_sessions ||--o{ local_activity_spans : "có khoảng quan sát"
    local_activity_sessions ||--o{ local_writing_counts : "có số liệu đã gộp"
    local_activity_sessions {
        UUID session_id PK
        UUID usage_session_id FK
        TEXT session_kind
        TEXT source_code
        INT started_utc_ms
        INT ended_utc_ms
        INT rule_version
    }
    local_activity_spans {
        UUID session_id PK, FK
        INT span_no PK
        TEXT activity_code
        INT elapsed_ms
    }
    local_writing_counts {
        UUID session_id PK, FK
        INT batch_seq PK
        INT item_no PK
        TEXT transaction_kind
        INT added_count
        INT removed_count
        INT count_rule_version
    }
```

| Bảng | Khóa và trường chính | Đích và cách dùng |
| --- | --- | --- |
| `local_activity_sessions` | PK `session_id`, `usage_session_id?`, `session_kind`, `source_code`, mốc UTC, ngày/múi giờ gốc, phiên bản quy tắc, lý do kết thúc | FK tự nối khi phiên viết có phiên sử dụng. Phạm vi lúc làm và Doc có thể kèm ID yếu theo lựa chọn của tác giả. |
| `local_activity_spans` | PK `(session_id, span_no)`, hai biên UTC, thời lượng đo được, múi giờ/độ lệch, khu vực và loại hoạt động | FK tới phiên. Dùng để tính hợp thời gian tương tác và chia theo ngày khi đủ biên. |
| `local_writing_counts` | PK đề xuất `(session_id, batch_seq, item_no)`, ngày hoặc lát thời gian, loại giao dịch, số thêm/bỏ, `count_rule_version` | FK tới phiên. Ghi các số đã gộp bằng khóa lô bền qua thử lại. ID Doc/phiên bản có thể giữ ở dạng tham chiếu yếu. |
| `local_daily_totals`‡ | PK `(day, scope_kind, scope_id?)`, phút tích cực, chữ thêm/bỏ, số phiên, `hour_hist` 24 ô, `count_rule_version` | Nhận phần gộp từ `local_activity_spans` khi quá hạn giữ chi tiết (mặc định 12 tháng). Giữ mãi. |
| `local_goals`‡ | PK `goal_id`, cách đo, phạm vi, chỉ tiêu, trạng thái | Mục tiêu theo HTV-05. |
| `local_goal_periods`‡ | PK `(goal_id, period_no)`, biên kỳ, chỉ tiêu hiệu lực, tạm dừng | FK tới `local_goals`. Đổi chỉ tiêu tạo kỳ mới, giữ lịch sử kỳ trước. |
| `local_milestones`‡ | PK `milestone_id`, tên, phạm vi (cá nhân hoặc Truyện), mốc, ẩn | Cột mốc HTV-03. |
| `local_pins`‡ | PK `(pin_kind, target_id)`, thứ tự | Ghim mục tiêu, cột mốc, tóm tắt lên Thư viện (HTV-07). |
| `local_session_notes`‡ | PK `(session_id, note_no)`, nội dung, mốc | FK tới phiên. Ghi chú kết phiên. |
| `local_manual_entries`‡ | PK `entry_id`, ngày, thời lượng, loại việc, phạm vi, ghi chú | Việc ghi tay ngoài Soạn thảo (HTV-02). |
| `local_journal_prefs`‡ | Khóa đơn, giữ chi tiết, chuỗi ngày (bật, cách tính, ngày nghỉ), sao lưu nhật ký | Tùy chọn nhật ký; đi theo tệp nhật ký trong bản sao lưu. |

‡ Bổ sung 02/12 theo [đặc tả 02/12 §9, §11](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#du-lieu). Nhật ký cá nhân (các bảng `local_activity_*`, `local_writing_counts` và các bảng ‡) vào bản sao lưu kho thành tệp riêng khi tác giả bật, không theo gói chia sẻ. Thống kê dùng chức năng nằm ở `usage.sqlite3` theo máy: `usage_feature_daily` PK `(day, feature_key, entry_key)`, `usage_feature_totals` PK `feature_key`, `telemetry_state`, `telemetry_outbox`; không sao lưu.

Số liệu cá nhân được ghi theo lựa chọn ở phạm vi làm việc. Mục tiêu, ghi chú và cột mốc cá nhân thuộc DLK-19. Tiến độ và lần đăng chính thức đọc từ mục 10. Thời kỳ sao lưu đi theo vòng đời làm việc của lõi, với dấu độ phủ ở mục 12.

## 12. Vận hành · Lần thử, độ phủ và công việc cập nhật

```mermaid
erDiagram
    direction TB
    scopes ||--o| scope_heads : "có đầu thay đổi"
    scopes ||..o{ backup_publications : "được sao lưu"
    scopes |o..o{ op_jobs : "là phạm vi tác vụ"
    backup_publications |o..o{ op_jobs : "là thế hệ được kiểm"
    op_jobs ||..o{ op_attempts : "chạy nhiều lần"
    op_jobs ||--o{ op_item_results : "giữ kết quả từng mục"
    scope_heads {
        UUID scope_id PK, FK
        INT commit_seq
    }
    backup_publications {
        UUID generation_id PK
        UUID scope_id FK
        INT snapshot_commit_seq
        HASH manifest_hash
        INT published_utc_ms
    }
    op_jobs {
        UUID job_id PK
        UUID scope_id FK
        UUID checked_generation_id FK
        TEXT job_kind
        TEXT format_code
        TEXT phase_code
        TEXT outcome_code
    }
    op_attempts {
        UUID attempt_id PK
        UUID job_id FK
        INT started_utc_ms
        INT ended_utc_ms
        TEXT outcome_code
    }
    op_item_results {
        UUID job_id PK, FK
        TEXT item_key PK
        TEXT outcome_code
    }
```

| Bảng | Khóa và trường chính | Đích và cách dùng |
| --- | --- | --- |
| `scope_heads` | PK `scope_id`, `commit_seq` | `scope_id → scopes`. Đầu mới nhất của phạm vi. Dời Doc cập nhật dấu của cả nơi đi và nơi đến. |
| `projection_pending` | PK đề xuất `(consumer_kind, dest_kind, dest_id, context_id)`, `target_generation`, `source_stamp`, điều kiện thử lại | Đích định danh có loại, có thể là đích đã xóa cần gỡ khỏi chỉ mục. Cập nhật việc chờ theo thế hệ trong giao dịch nguồn. |
| `op_jobs` | PK `job_id`, `scope_id?`, `checked_generation_id?`, loại, định dạng, mốc yêu cầu, pha, kết quả cuối, số mục và biên nhận khi cần | Phạm vi nội bộ → `scopes`. Tác vụ kiểm gói gắn `checked_generation_id → backup_publications`. Khi nhập kho mới, ID phạm vi nguồn thuộc kê khai gói. |
| `op_attempts` | PK `attempt_id`, `job_id`, các mốc vào hàng đợi/chạy/dùng được/kết thúc nếu có, kết quả, mã lỗi | `job_id → op_jobs`. Lần chạy mới có ID mới. Kết quả thử kiểm đọc hoặc dựng lại gói quy về thế hệ trên tác vụ gốc. |
| `op_item_results` | PK `(job_id, item_key)`, kết quả hiệu lực, định danh đích theo loại khi có | `job_id → op_jobs`. Dùng cho tác vụ từng phần. Ghi cùng giao dịch tạo đích hoặc xác thực biên nhận đầu ra đã công bố. |
| `backup_publications` | PK `generation_id`, `scope_id`, ID kho nguồn, `snapshot_commit_seq`, dấu phụ thuộc chụp, `manifest_hash`, chính sách, mốc công bố | `scope_id → scopes`. So độ phủ với `scope_heads.commit_seq` và dấu các mục Dùng chung. `snapshot_commit_seq` là mốc chụp. |

Thử lại cùng lệnh giữ nguyên `job_id`. Ví dụ nhập 100 chương dừng sau 70 rồi tiếp tục có một tác vụ, hai lần thử và tối đa 100 dòng kết quả theo khóa mục. Kết quả cuối chỉ hoàn tất đầy đủ sau khi đã xác minh mọi phần bắt buộc. Một gói có thể đã công bố, đã kiểm đọc được và chưa thử dựng lại.

## 13. Chỉ mục dựng lại và chẩn đoán

### 13.1. Search nối qua dấu nguồn

```mermaid
flowchart TB
    subgraph W["workspace.sqlite3"]
        HEADS["doc_heads và scope_heads"]
        PENDING["projection_pending"]
        HEADS -->|"đánh dấu thay đổi"| PENDING
    end
    subgraph I["index.sqlite3"]
        SOURCES["search_sources"]
        FTS["search_postings"]
        SOURCES <-->|"rowid nội bộ"| FTS
    end
    HEADS -->|"đọc đầu nguồn"| SOURCES
    PENDING -->|"thế hệ cần bắt kịp"| SOURCES
    SOURCES -.->|"xác minh mốc và quyền khi trả kết quả"| HEADS
```

| Bảng hoặc đầu nguồn | Khóa và trường chính | Cách nối |
| --- | --- | --- |
| `search_sources` | PK `fts_rowid` đề xuất, `source_kind`, `source_id`, `context_id`, `source_revision_id?`, dấu nguồn, thế hệ, đoạn/vùng, phiên bản quy tắc | Đối chiếu loại, ID, revision/ngữ cảnh với kho nguồn. Kiểm quyền trước khi trả đoạn, xếp hạng và tổng. |
| `search_postings` | `rowid`, các trường token có dấu và không dấu | `search_sources.fts_rowid = search_postings.rowid` trong một lượt công bố FTS. Bộ ghi chỉ mục bảo đảm cặp hàng và thế hệ. |
| Cache theo phép tra | Revision, phiên bản bộ phân tích, đơn vị, phạm vi và dấu các nguồn liên quan | Dựng lại theo khóa có căn cứ khi dùng cache. Mốc tiết lộ và quyền nằm trong ngữ cảnh phép tra. |

### 13.2. Chẩn đoán có định danh riêng

| Bảng | Khóa và trường chính | Cách nối |
| --- | --- | --- |
| `diag_runs` | PK `run_id` ngẫu nhiên, loại lần chạy, bản app/nền tảng, mốc sẵn sàng và kết quả quan sát | Một phiên chạy của tiến trình app chính. Hai cửa sổ có thể cùng phiên chạy. |
| `diag_samples` | PK `(sample_kind, sample_id)`, `run_id?`, `event_schema_version`, `metric_rule_version`, số/mốc hợp lệ, kết quả | `run_id → diag_runs` trong `diagnostics.sqlite3` nếu mẫu gắn được với một phiên chạy. Kết quả dùng mã đã lọc và ID mẫu ngẫu nhiên. |

Tham chiếu ID qua các kho ở mục này là phép đối chiếu của app. Ghi nghiệp vụ có thể hoàn tất khi chỉ mục cần dựng lại, chẩn đoán dừng hoặc thiếu mẫu. Nhật ký của tác giả ở mục 11 có quyền ghi/xuất riêng.

## 14. Bộ tệp phục hồi · Bản ghi, blob và file ảnh

```mermaid
flowchart TB
    M["manifest.json"]
    R["records và revision"]
    C["content và cây Doc"]
    A["Bản ghi tài nguyên"]
    B["Byte ảnh theo SHA-256"]
    M -->|"kê khai lô và hash"| R
    M -->|"kê khai lô và hash"| C
    R -->|"content_key"| C
    C -->|"asset_id trong cây"| A
    A -->|"sha256 và độ dài"| B
    M -->|"xác thực mục tệp"| B
```

| Điểm nối | Khóa trao đổi | Kiểm trước khi dựng kho |
| --- | --- | --- |
| Thế hệ đã công bố → manifest | `generation_id` ở vận hành, ID gói, phạm vi, mốc chụp và hash manifest | Đúng thế hệ, định dạng và danh mục bản ghi được công bố. |
| Bản ghi nghiệp vụ → bản ghi liên quan | `kind` + UUID hoặc khóa ghép, phiên bản codec | Loại đúng. Tệp đầy đủ phải chứa các bản ghi bắt buộc, mốc còn cần mở và phụ thuộc Dùng chung thuộc phạm vi. |
| Revision → nội dung | `records/documents/*.jsonl.content_key → content/*.jsonl.content_key` | Ghép đúng nội dung và schema. Nhiều revision có thể đọc một khóa nội dung. |
| Cây nội dung → tài nguyên → file | `asset_id → records/assets/*.jsonl → assets/<prefix>/<sha256>` | Đủ byte, đúng độ dài/hash. Quan hệ bắt buộc được kiểm trước khi công bố gói đầy đủ. |
| Gói chọn phần → đích bên ngoài | Bộ ID có loại trong kê khai đích ngoài phạm vi | Nếu loại cho phép, lưu dấu tham chiếu để đối chiếu khi đích xuất hiện. Các FK bắt buộc của head, revision và ảnh phải thỏa khi dựng. |

Bộ nhập nạp định danh, nội dung và cấu trúc trước, rồi nạp liên kết và kiểm FK. Gói giữ nội dung nghiệp vụ của mô-đun hiện tắt, cấu hình thuộc phạm vi, vị trí Doc và tập revision đã đăng. Gói Quyển có giá trị cha cần để phục hồi. Gói Toàn Thư viện dùng cùng định dạng ở mốc nhất quán cho nhiều Truyện và mục Dùng chung, với đường phục hồi kho mới. Cấu hình trên máy, nhật ký cá nhân, biên nhận vận hành, chỉ mục và chẩn đoán có các đường giữ riêng.

## 15. Các khóa cần kiểm trước khi chốt DDL

| Bất biến | Dữ kiện để đối chiếu |
| --- | --- |
| **Cùng truyện** | Chương, Quyển và ngữ cảnh phải thuộc cùng Truyện khi xếp vị trí. Mỗi Doc có tối đa một vị trí chính trong nhánh qua `doc_placements` hoặc quan hệ cấu thành `chapter_docs`. |
| **Cùng Doc, đúng phiên bản** | Tip dùng FK ghép đủ `(doc_id, version_id, revision_id)`. Bản chính chọn tip của cùng `context_id`. Revision làm việc của nhánh phải khả dụng trong nhánh. |
| **Cùng ngữ cảnh và đúng loại** | Khóa ghép nhánh đi qua cả Event, Scene, quan hệ và mệnh đề khi có trạng thái theo nhánh. Đầu mút đa kiểu kiểm cả `object_id` và `kind`. |
| **Đúng mốc lịch sử** | Gửi, rà, góp ý, đăng, điểm rẽ và căn cứ cố định giữ FK tới revision hoặc lần gắn neo. Dọn tự lưu kiểm tập giữ của toàn kho. |
| **Quan hệ tùy chọn** | Mỗi neo Dàn ý/Bản văn có đủ cặp ID và lần gắn hoặc cả hai vắng mặt. Xếp Quyển yêu cầu cùng Truyện/nhánh. Thành viên Arc có đúng một đích. Biên giới thời gian có trường khớp chế độ. |
| **Một yêu cầu, nhiều lần thử** | Lặp tác vụ tái sử dụng `job_id`. Kiểm khả năng đọc và thử dựng gói gắn đúng thế hệ. Chỉ mục bắt kịp bằng thế hệ nguồn. |
| **Tách phạm vi hợp đồng** | DDL trong từng SQLite, codec gói, cấu trúc cây Doc và quy tắc phép đo có phiên bản riêng. Các kiểu thuộc tính Wiki, nhánh/phức tạp, gói trao đổi và dữ liệu tùy chọn khai báo theo đợt phát hành. |

**Ca đọc sơ đồ.** Một truyện có chương không thuộc quyển. Chương giữ Doc VI và Doc EN. Lượt rà EN giữ cặp mốc cụ thể. Gói gửi đọc thử giữ bản EN đã duyệt và ảnh của mốc đó. Sau khi tác giả sửa tiếp bản EN, `doc_version_tips` đi tới revision mới. Lượt rà và gói vẫn đi tới revision cũ qua FK xác nhận. Sao lưu lấy đủ các mốc và byte ảnh thuộc phạm vi.

### Tài liệu đối chiếu

- Nguồn chính cho tên bảng, ranh giới kho, mốc ghi bền, bộ đo và gói phục hồi. [Lilikan · Thiết kế lưu trữ hợp nhất](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)
- Căn cứ cho bảng neo, căn cứ quan hệ, lần kể, tham gia sự kiện và điểm rẽ đề xuất trong ERD. [17 · Thiết kế lưu trữ SQLite và sao lưu](https://chatgpt.com/library?file_id=libfile_aee3c7eaf9a08191b7df891aea09ebcc&account_id=personal)
- Hành vi mô-đun và phạm vi nguồn dữ liệu. [09 · Đặc tả mô-đun](https://chatgpt.com/library?file_id=libfile_7c0f0320950481919c71ce5b200a3033&account_id=personal) · [10 · Dữ liệu và trạng thái cần lưu](https://chatgpt.com/library?file_id=libfile_82888a48960c81918325020069402e73&account_id=personal)
