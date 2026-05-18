# SPEC_FILES

Generic file primitive: blob storage + DB-backed metadata + ACL-gated read + pluggable async post-processing. Catalyst owns the primitive; per-app processors (webp conversion, thumbnails, virus scan, etc.) live in `src/services/custom/file_processors.rs` and are dispatched by mime.

## DB

```sql
CREATE TYPE file_visibility AS ENUM ('private', 'public');

CREATE TABLE files (
    id          BIGSERIAL        PRIMARY KEY,
    owner_id    BIGINT           NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    path        TEXT             NOT NULL,
    mime        TEXT             NOT NULL,
    size        BIGINT           NOT NULL,
    visibility  file_visibility  NOT NULL DEFAULT 'private',
    variants    TEXT             NOT NULL DEFAULT '{}',  -- JSON map "<name>" -> "<storage path>"
    created_at  TIMESTAMPTZ      NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ      NOT NULL DEFAULT NOW(),
    deleted_at  TIMESTAMPTZ      NULL
);

CREATE INDEX idx_files_owner_id ON files (owner_id);
CREATE INDEX idx_files_visibility ON files (visibility) WHERE deleted_at IS NULL;
```

`variants` is a JSON-serialized `HashMap<String, String>` stored in TEXT. Keys are processor-defined ("320", "webp", "thumb"); values are storage-relative paths to derived blobs. Catalyst doesn't prescribe a vocabulary.

Other tables reference files via plain FK column: `raffles.thumbnail_id BIGINT REFERENCES files(id)`. No polymorphic join tables.

## Storage layout

```
storage/uploads/<owner_id>/<yyyy>/<mm>/<uuid>.<ext>
```

Per-user partitioning: easy GDPR wipe (`rm -rf storage/uploads/<id>/`), no fat directories. The `Storage` service (`services::vendored::storage`) is sandboxed under `STORAGE_ROOT` (default `./storage`, configurable via `catalyst.toml [storage].root`) and rejects path traversal.

Variant blobs sit alongside originals — processors typically write `<uuid>_320.webp` and return the path map.

## MIME — magic bytes only

```rust
fn sniff_mime(bytes: &[u8]) -> String {
    match infer::get(bytes) {
        Some(t) => t.mime_type().to_string(),
        None => "application/octet-stream".to_string(),
    }
}
```

Client `Content-Type` header is **never trusted**. Server sniffs via the `infer` crate from magic bytes. A `.exe` uploaded as `image/png` resolves as `application/octet-stream` and is stored under `.bin`, not `.png`.

## Visibility model — 2-way (private | public)

| Visibility | Who can read |
|---|---|
| `Private` | Owner OR admin |
| `Public` | Anyone (incl. anonymous) |

Role-gated visibility ("moderators only") **is not built in**. If you need it, gate at the **resource layer** (e.g. flipping the file to public when a raffle is published; the raffle itself controls who sees draft listings).

Soft-deleted files (`deleted_at IS NOT NULL`) return 404 to every requester, including the owner.

## Processor pipeline

```rust
// structs/vendored/services/file_processor.rs
#[async_trait]
pub trait FileProcessor: Send + Sync + 'static {
    fn applies(&self, sniffed_mime: &str) -> bool;
    fn canonical_mime(&self) -> &'static str;
    fn canonical_ext(&self) -> &'static str;
    async fn process(&self, ctx: &ProcessCtx<'_>) -> Result<ProcessOutput, MeltDown>;
}

pub struct ProcessCtx<'a> {
    pub storage: &'a Storage,
    pub bytes: Vec<u8>,
    pub file: &'a File,
    pub canonical_path: &'a str,
}

pub struct ProcessOutput {
    pub canonical_size: i64,
    pub variants: HashMap<String, String>,
}

#[derive(Default, Clone)]
pub struct FileProcessorRegistry {
    pub(crate) inner: Vec<Arc<dyn FileProcessor>>,
}
```

A processor that **applies** to a sniffed mime takes ownership of the canonical blob: it writes post-processed bytes to `canonical_path` and reports `canonical_size`. The original bytes are NEVER persisted to disk — they pass through memory and drop after `process()` returns. That's what lets an `image/jpeg` upload land as `image/webp` at lossy q=80.

At most one processor matches any given mime (first match wins). For mimes with no processor (PDFs, zips, etc.), the routine writes the original bytes synchronously, no replacement.

App-side registration:

```rust
// services/custom/file_processors.rs
use std::sync::Arc;
use crate::structs::vendored::services::file_processor::FileProcessorRegistry;

pub fn register_all(registry: &mut FileProcessorRegistry) {
    registry.register(Arc::new(crate::services::custom::image::ImageProcessor));
    // registry.register(Arc::new(crate::services::custom::pdf::PdfThumbnailer));
}
```

Bootstrap calls `register_all` once, then `services::vendored::file_processor::install(registry)` puts the populated registry behind a `OnceLock`. Runtime lookup via `services::vendored::file_processor::registry()`.

### Optimistic insert + async canonical write

`routines::files::upload` returns the `File` row immediately:

| matched | path uses | mime is | size is | bytes written sync |
|---|---|---|---|---|
| yes | `processor.canonical_ext()` | `processor.canonical_mime()` | `0` (placeholder) | NO — processor will write |
| no | `ext_for_mime(sniffed)` | sniffed | `bytes.len()` | YES — original written at `path` |

When a processor matches:
1. Compute deterministic `canonical_path` using `processor.canonical_ext()`.
2. Insert row with `mime = processor.canonical_mime()`, `size = 0`, `variants = "{}"`. **No disk write yet.**
3. Return row to client.
4. `tokio::spawn`: pass `bytes`, `processor`, `canonical_path` to a worker that calls `p.process(&ProcessCtx { ... })`. Inside, processor writes canonical blob (+ any variants) via `ctx.storage.put(...)`, returns `ProcessOutput { canonical_size, variants }`.
5. Worker calls `models::files::finalize_processing(conn, file_id, canonical_size, variants_json)` — atomically updates `size + variants + updated_at`.

**Read race:** clients that GET `/api/files/:id` between insert and canonical write hit 404 from storage (row exists, blob doesn't). Window ~50–200ms for a phone-photo. FE handles with retry-with-backoff or "processing" placeholder. After `finalize_processing`, `size != 0` is the definitive "processing complete" signal.

**Process restart caveat:** in-flight `tokio::spawn` tasks die. Upgrade path: `processing_status` column + a fuse that polls for `pending` and re-dispatches. Additive.

## ACL gate

Every read goes through `/api/files` — there is **no** static `ServeDir` for `storage/uploads/`. Don't reintroduce it.

```rust
// routines/files/access.rs
pub fn is_visible_to(file: &File, ctx: &Ctx) -> bool {
    match file.visibility {
        FileVisibility::Public  => true,
        FileVisibility::Private => is_owner_or_admin(file, ctx),
    }
}

pub fn is_owner_or_admin(file: &File, ctx: &Ctx) -> bool {
    ctx.is_admin() || ctx.session_user_id().map(|uid| uid == file.owner_id).unwrap_or(false)
}
```

Visibility check happens inside the routine, NOT inside middleware — a request can hit `/api/files/42` anonymously and get a public blob; private blob returns `MeltDown::insufficient_permissions()` (HTTP 403).

## Routes (`/api/files`)

| Method | Path | Auth | Returns |
|---|---|---|---|
| `POST` | `/api/files` | required | `FilePublic` JSON |
| `GET` | `/api/files/:id` | gated by row | blob bytes + headers |
| `GET` | `/api/files/:id/:variant` | gated by row | variant blob bytes |
| `PATCH` | `/api/files/:id` | owner/admin | `FilePublic` (after visibility flip `{ "visibility": "public" }`) |
| `DELETE` | `/api/files/:id` | owner/admin | `204 No Content` (soft delete + blob remove) |

`POST` is multipart. The handler reads the first field named `file` for bytes and `file_name` for the optional filename hint. Other fields skipped. Body limit set globally by `DefaultBodyLimit` in `routes::http::router` (currently 16 MB).

`GET` responses set:
- `Content-Type` from `file.mime` (server-sniffed at upload, immutable)
- `Cache-Control: public, max-age=31536000, immutable` for public files
- `Cache-Control: private, no-store` for private files

Variants serve with parent's mime by default — processors producing a different mime (webp variant of a png original) may stash per-variant mime as a separate variants key.

## Layer layout

```
src/database/migrations/<timestamp>_files/              SQL up + down
storage/blast/state/resources/files.ron                 primer (gen_level: Model, emit_rest_api: false)

src/structs/vendored/files.rs                            UploadInput, ServeOutput, ServeVariantOutput, SetVisibilityInput, FileUpdateBody
src/structs/vendored/services/file_processor.rs          FileProcessor trait, ProcessCtx, Registry struct
src/structs/vendored/file_rows.rs                        File, FileInsertable, FilePatch, FilePublic, FileAdmin
src/structs/vendored/enums/file_visibility.rs            FileVisibility enum (Private | Public)

src/services/vendored/storage.rs                         Storage put/get/delete + install + storage()
src/services/vendored/file_processor.rs                  Registry methods + install + registry()
src/services/vendored/uploads.rs                         allowed_ext + save_to_uploads helpers
src/services/custom/file_processors.rs                   register_all stub — apps override

src/models/files/                                        find_by_id_active / set_visibility / set_variants / soft_delete / finalize_processing
src/models/files_crud.rs                                 codegen Diesel CRUD

src/routines/files/access.rs                             is_visible_to / is_owner_or_admin helpers
src/routines/files/upload.rs                             sniff → write blob → insert row → spawn processors
src/routines/files/serve.rs                              ACL gate + read blob
src/routines/files/serve_variant.rs                      ACL gate + parse variants + read blob
src/routines/files/set_visibility.rs                     owner/admin only
src/routines/files/delete.rs                             owner/admin only → soft_delete + blob remove

src/routes/http/files.rs                                 multipart upload + serve handlers + router
                                                          merged into /api in routes::http::router
```

## Bootstrap order

```rust
// services/vendored/bootstrap::ignite (excerpt)
dotenv::dotenv()?;
cata_log::init_tracing();
let cfg = load_config(...)?;
register_provider(Box::new(crate::services::custom::meltdown::AppProvider));
install_storage(&cfg.storage)?;
let mut processors = FileProcessorRegistry::default();
crate::services::custom::file_processors::register_all(&mut processors);
install_file_processors(processors)?;
init_pool(&cfg.database).await?;
run_migrations(MIGRATIONS).await?;
launch_fuses().await?;
```

Storage and processors must install BEFORE any routine touches `/api/files`. Order matters for the `OnceLock`-backed accessors.

## Anti-patterns

- **Trusting client `Content-Type`.** Always sniff via `infer`. `FileInsertable.mime` MUST be set from sniff, not from the multipart field's declared type.
- **Static `nest_service("/uploads", ServeDir::new(...))`.** Banned. Every read goes through `/api/files/:id` for ACL.
- **Per-file role hierarchy.** Don't add `min_role` to the file row. Gate at resource layer.
- **Polymorphic attachments.** Use plain FK column on parent (`raffles.thumbnail_id`). No `file_attachments` join table.
- **Routines calling `database::` directly.** LAYER:13. Go through `models::files`.
- **Blocking the upload response on processing.** Processing is `tokio::spawn`. The upload route returns the row with `size=0`; FE polls / refetches.
- **Persisting the original blob when a processor matches.** Processor owns the canonical write. Routine MUST NOT call `storage.put(&path, &original_bytes)` before dispatching.
- **Multiple processors per mime.** First match wins. Registering a second for `image/jpeg` is a config error.
- **`.unwrap()` on processor failure.** Processors return `Result<ProcessOutput, MeltDown>`. Dispatcher logs and moves on; row stays at `size=0`; FE sees an unprocessed file.

## Future hooks (not built)

- **`processing_status` column** + janitor fuse for crash-recovery. Additive.
- **`min_role` column** for role-gated visibility. Additive — until then, gate at resource layer.
- **Streaming serve** instead of `Vec<u8>::from(blob)`. axum supports `Body::from_stream(...)`. Drop in when files get large.
- **S3 / Garage `BlobStorage` impl.** Trait surface (`put`/`get`/`delete`) already in `services::vendored::storage`; second impl + factory at install time.

## Lifecycle & orphan cleanup (consumer-owned)

The primitive is intentionally lifecycle-agnostic: `POST /api/files` returns a row that nothing references yet. Whether/when an uploaded file is "attached" to a parent resource is the consumer app's responsibility.

Typical consumer adds:

1. **`attached_at TIMESTAMPTZ NULL`** column on `files` (via app-side migration). NULL = orphan; set = attached.
2. **An attach routine** that sets `attached_at` after verifying owner. Called by FE after parent resource creation, or transactionally with parent insert.
3. **A janitor fuse** polling for `attached_at IS NULL AND deleted_at IS NULL AND created_at < (now - TTL)`, soft-deletes those rows, unlinks canonical + variant blobs. TTL is policy.

Framework deliberately does NOT ship `attached_at` because column shape is generic but TTL/cleanup behavior varies per app. Adding it forces every consumer to inherit the policy. Promote when ≥2 consumers ship the same lifecycle.

## Related specs

- `SPEC_PRIMER.md` — `files.ron` shape + gen_level
- `SPEC_MELTDOWN.md` — `FileNotFound`, `FilePermissionDenied`, `FileOperationFailed`, `InsufficientPermissions`
- `SPEC_SERVICES.md` — `Storage` service shape, processor registry
