# SPEC_FILES

Generic file primitive: blob storage + DB-backed metadata + ACL-gated read + pluggable async post-processing. Catalyst owns the primitive; per-app processors (webp conversion, thumbnails, virus scan, etc.) live in `services/custom/file_processors.rs` and are dispatched by mime.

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
    created_at  BIGINT           NOT NULL DEFAULT extract(epoch from NOW())::bigint,
    updated_at  BIGINT           NOT NULL DEFAULT extract(epoch from NOW())::bigint,
    deleted_at  BIGINT           NULL
);

CREATE INDEX idx_files_owner_id ON files (owner_id);
CREATE INDEX idx_files_visibility ON files (visibility) WHERE deleted_at IS NULL;
```

`variants` is a JSON-serialized `HashMap<String, String>` stored in TEXT. Keys are processor-defined ("320", "webp", "thumb", whatever); values are storage-relative paths to derived blobs. Catalyst doesn't prescribe a vocabulary — processors choose names.

Other tables reference files via plain FK column: `raffles.thumbnail_id BIGINT REFERENCES files(id)`. Polymorphic join tables are NOT used.

## Storage layout

On disk:

```
storage/uploads/<owner_id>/<yyyy>/<mm>/<uuid>.<ext>
```

Per-user partitioning: easy GDPR wipe (`rm -rf storage/uploads/<id>/`), no fat directories. The `Storage` service (`services::vendored::storage`) is sandboxed under `STORAGE_ROOT` (default `./storage`, configurable via `[storage].root` in `catalyst.toml`) and rejects path traversal.

Variant blobs sit alongside originals — processors typically write `<uuid>_320.webp` etc. and return the path map.

## MIME — magic bytes only

```rust
fn sniff_mime(bytes: &[u8]) -> String {
    match infer::get(bytes) {
        Some(t) => t.mime_type().to_string(),
        None => "application/octet-stream".to_string(),
    }
}
```

The client `Content-Type` header is **never trusted**. Server sniffs from magic bytes via the `infer` crate. A `.exe` uploaded as `image/png` resolves as `application/octet-stream` (or `application/vnd.microsoft.portable-executable`) and is stored under `.bin`/`.exe`, not `.png`.

## Visibility model — 2-way (private | public)

| Visibility | Who can read |
|------------|--------------|
| `Private`  | Owner OR admin |
| `Public`   | Anyone (incl. anonymous) |

Role-gated visibility (e.g. "moderators only") **is not built in**. If you need it, gate at the **resource layer** (e.g. `flows::raffles::publish` flips the file to public; the raffle itself controls who sees draft listings). Per-file role tiers force a role hierarchy and paint you into a corner the moment roles need to be orthogonal — additive `min_role` column is the future escape hatch, not the v1 baseline.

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

A processor that **applies** to a sniffed mime takes ownership of the canonical blob: it writes the post-processed bytes to `canonical_path` and reports back `canonical_size`. The original bytes are NEVER persisted to disk — they pass through memory and are dropped after `process()` returns. This is what lets an `image/jpeg` upload land on disk as `image/webp` at lossy q=80.

At most one processor matches any given mime (first match wins). For mimes with no processor (PDFs, zips, etc.), the routine writes the original bytes synchronously, no replacement happens.

App-side registration (catalyst ships a no-op stub apps replace):

```rust
// services/custom/file_processors.rs (per-app)
use std::sync::Arc;
use crate::structs::vendored::services::file_processor::FileProcessorRegistry;

pub fn register_all(registry: &mut FileProcessorRegistry) {
    registry.register(Arc::new(crate::services::custom::image::ImageProcessor));
    // registry.register(Arc::new(crate::services::custom::pdf::PdfThumbnailer));
    // ...
}
```

Bootstrap calls `register_all` once, then `services::vendored::file_processor::install(registry)` puts the populated registry behind a `OnceLock`. Runtime lookup via `services::vendored::file_processor::registry()`.

### Optimistic insert + async canonical write

`flows::vendored::files::upload::run` returns the `File` row immediately. The DB shape on insert depends on whether a processor matches:

| matched | path uses | mime is | size is | bytes written sync |
|---------|-----------|---------|---------|--------------------|
| yes | `processor.canonical_ext()` | `processor.canonical_mime()` | `0` (placeholder, set by `finalize_processing` after async work) | NO — processor will write at `canonical_path` |
| no | `ext_for_mime(sniffed)` | sniffed | `bytes.len()` | YES — original written at `path` |

When a processor matches, the routine:
1. Computes the deterministic `canonical_path` using `processor.canonical_ext()` (e.g. `uploads/<owner>/<yyyy>/<mm>/<uuid>.webp`)
2. Inserts the row with `mime = processor.canonical_mime()`, `size = 0`, `variants = "{}"`. **No disk write yet.**
3. Returns the row to the client.
4. Spawns `tokio::spawn`: passes `bytes`, `processor`, `canonical_path` to a worker that calls `p.process(&ProcessCtx { storage, bytes, file, canonical_path })`. Inside `process()` the processor writes the canonical blob (and any variants) to disk via `ctx.storage.put(...)`, then returns `ProcessOutput { canonical_size, variants }`.
5. Worker calls `models::vendored::files::files::finalize_processing(conn, file_id, canonical_size, variants_json)` — atomically updates `size + variants + updated_at`.

**Read race**: clients that GET `/api/files/:id` between the insert and the canonical write will hit a 404 from the storage layer (row exists, blob doesn't). The window is ~50–200ms for a phone-photo-sized image. FE handles with retry-with-backoff or an explicit "processing" placeholder. After `finalize_processing`, `size != 0` is the definitive "processing complete" signal.

**Process restart caveat**: in-flight `tokio::spawn` tasks die. For the not-yet-deployed product this is acceptable. Upgrade path: a `processing_status` column + a fuse that polls for `pending` files and re-dispatches. Additive change.

## ACL gate

Every read goes through the gated `/api/files` route — there is **no** static `ServeDir` for `storage/uploads/`. The `transport::serve` build did `nest_service("/uploads", ServeDir::new(...))` historically; it has been removed. Don't reintroduce it.

```rust
// routines/vendored/files/access.rs
pub fn is_visible_to(file: &File, ctx: &Ctx) -> bool {
    match file.visibility {
        FileVisibility::Public  => true,
        FileVisibility::Private => is_owner_or_admin(file, ctx),
    }
}

pub fn is_owner_or_admin(file: &File, ctx: &Ctx) -> bool {
    ctx.is_admin() || ctx.current_user_matches(file.owner_id)
}
```

Visibility check happens inside the routine, NOT inside middleware — a request can hit `/api/files/42` anonymously and get a public blob; private blob returns `MeltDown::insufficient_permissions()` (HTTP 403).

## Routes (`/api/files`)

| Method | Path                          | Auth         | Returns               |
|--------|-------------------------------|--------------|-----------------------|
| `POST` | `/api/files`                  | required     | `FilePublic` JSON     |
| `GET`  | `/api/files/:id`              | gated by row | blob bytes + headers  |
| `GET`  | `/api/files/:id/:variant`     | gated by row | variant blob bytes    |
| `PATCH`| `/api/files/:id`              | owner/admin  | `FilePublic` (after visibility flip — `{ "visibility": "public" }`) |
| `DELETE`| `/api/files/:id`             | owner/admin  | `204 No Content` (soft delete + blob remove) |

`POST` is multipart. The handler reads the first field named `file` for bytes and `file_name` for the optional filename hint. Other fields are skipped. Body limit is set globally by `DefaultBodyLimit` in `transport::serve` (currently `16 MB`).

`GET` responses set:
- `Content-Type` from `file.mime` (server-sniffed at upload time, immutable thereafter)
- `Cache-Control: public, max-age=31536000, immutable` for public files
- `Cache-Control: private, no-store` for private files

Variants serve with the parent file's mime by default — processors that produce a different mime (e.g. webp variant of a png original) may stash the per-variant mime as a separate row in the variants map (`{"webp": "...", "webp.mime": "image/webp"}`) and adjust the handler later. v1 keeps the parent's mime.

## Layer layout

```
src/database/migrations/2026-05-07-000001_files/        SQL (up + down)
storage/blast/state/resources/files.ron                 primer (gen_level: Model, emit_rest_api: false)

src/structs/vendored/files.rs                            UploadInput, ServeOutput, ServeVariantOutput,
                                                          SetVisibilityInput, FileUpdateBody
src/structs/vendored/services/file_processor.rs          FileProcessor trait, ProcessCtx, Registry struct
src/structs/generated/files.rs                           File, FileInsertable, FilePatch, FilePublic, FileAdmin
src/structs/generated/enums/file_visibility.rs           FileVisibility (Private | Public)

src/services/vendored/storage.rs                         Storage put/get/delete + install + storage()
src/services/vendored/file_processor.rs                  Registry methods + install + registry()
src/services/custom/file_processors.rs                   register_all stub — apps override

src/models/generated/files.rs                            get / create / FileQuery (codegen)
src/models/vendored/files/files.rs                       find_by_id_active / set_visibility /
                                                          set_variants / soft_delete

src/routines/vendored/files/access.rs                    is_visible_to / is_owner_or_admin helpers
src/routines/vendored/files/upload.rs                    sniff → write blob → insert row → spawn processors
src/routines/vendored/files/serve.rs                     ACL gate + read blob
src/routines/vendored/files/serve_variant.rs             ACL gate + parse variants + read blob
src/routines/vendored/files/set_visibility.rs            owner/admin only → models::set_visibility
src/routines/vendored/files/delete.rs                    owner/admin only → soft_delete + blob remove

src/flows/vendored/files/{upload,serve,serve_variant,set_visibility,delete}.rs
                                                          Crank::none() wrappers around routines

src/transport/http/vendored/files.rs                      multipart upload + serve handlers + router
                                                          merged into /api in transport::http::router::router
```

## Bootstrap order

```rust
// src/bootstrap.rs::ignite (excerpt)
run_migrations()?;
init_pool().await?;
install_storage()?;            // services::vendored::storage::install(&cfg().storage)
install_file_processors()?;    // build registry, call services::custom::file_processors::register_all,
                                //   then services::vendored::file_processor::install(registry)
launch_fuses().await?;
```

Storage and processors must install BEFORE any flow touches `/api/files`. Order matters for the `OnceLock`-backed accessors (`storage()`, `registry()`) which panic on uninstalled access.

## Anti-patterns

- **Trusting client `Content-Type`.** Always sniff. The `FileInsertable.mime` field MUST be set from `infer`, not from the multipart field's declared type.
- **Static `nest_service("/uploads", ServeDir::new(...))`.** Removed. Any read goes through `/api/files/:id` for ACL.
- **Per-file role hierarchy.** Don't add `min_role` to the file row. If you need role-gated visibility, gate at the resource layer (raffle status flips file visibility).
- **Polymorphic attachments.** Use a plain FK column on the parent table (`raffles.thumbnail_id`). Don't write a `file_attachments` join table.
- **Calling `models::vendored::files::*` from a flow.** Layer rule: flows call routines; only routines call models.
- **Blocking the upload response on processing.** Processing is `tokio::spawn`. The upload route returns the row with `size=0` placeholder; FE polls / refetches once it expects encoding to be done.
- **Persisting the original blob when a processor matches.** A processor that matches owns the canonical write. The routine MUST NOT call `storage.put(&path, &original_bytes)` before dispatching the processor — that defeats the canonical-replace pattern (e.g. lossy webp).
- **Multiple processors per mime.** First match wins. Registering a second processor for `image/jpeg` is a configuration error — the second never runs.
- **Synchronous `.unwrap()` on processor failure.** Processors return `Result<ProcessOutput, MeltDown>`. The dispatcher logs and moves on; the row stays at `size=0` and the FE sees an unprocessed file.

## Future hooks (not built)

- **`processing_status: pending|processing|done|failed` column** + a fuse that polls for `pending` and re-dispatches. Survives process restart. Additive — drop in when needed.
- **`min_role` column** for role-gated visibility. Additive — until then, gate at resource layer.
- **Streaming serve** instead of `Vec<u8>::from(blob)`. axum supports `Body::from_stream(...)` over a tokio `File`. Drop in when files get large.
- **S3 / Garage `BlobStorage` impl.** Trait surface (`put`/`get`/`delete`) is already in `services::vendored::storage`; second impl + factory at install time.

## Lifecycle & orphan cleanup (consumer-owned)

The framework primitive is intentionally lifecycle-agnostic: `POST /api/files` returns a row that nothing references yet. Whether/when an uploaded file is "attached" to a parent resource (e.g. `raffles.thumbnail_id`), and what to do with files that are never attached, is the consumer app's responsibility.

A typical consumer adds:

1. **`attached_at BIGINT NULL`** column on `files` (via app-side migration). NULL = orphan, set = attached to a parent row.
2. **An attach flow** (e.g. `flows::custom::file_attach`) that sets `attached_at` after verifying owner. Called by FE after the parent resource is created (`POST /api/files/:id/attach`), or transactionally with the parent insert.
3. **A janitor fuse** that polls for `attached_at IS NULL AND deleted_at IS NULL AND created_at < (now - TTL)`, soft-deletes those rows, unlinks canonical + variant blobs. TTL is policy (e.g. 24h for forms, 7d for drafts). The fuse cadence is also policy.

The framework deliberately does NOT ship `attached_at` because:
- the column shape is generic but the *policy* (TTL, cleanup behavior) varies per app
- adding it forces every consumer to inherit the policy — apps that prefer hard delete or no cleanup get bitten

If a second consumer ships the same lifecycle, promote at that point.

## Related specs

- `SPEC_PRIMER.md` — `files.ron` shape + gen_level
- `SPEC_FLOWS.md` — Crank wrappers around routines
- `SPEC_MELTDOWN.md` — `FileNotFound`, `FilePermissionDenied`, `FileOperationFailed`, `InsufficientPermissions` HTTP mapping
- `SPEC_SERVICES.md` — `Storage` service shape
