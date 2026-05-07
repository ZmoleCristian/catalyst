CREATE TYPE file_visibility AS ENUM ('private', 'public');

CREATE TABLE files (
    id          BIGSERIAL        PRIMARY KEY,
    owner_id    BIGINT           NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    path        TEXT             NOT NULL,
    mime        TEXT             NOT NULL,
    size        BIGINT           NOT NULL,
    visibility  file_visibility  NOT NULL DEFAULT 'private',
    variants    TEXT             NOT NULL DEFAULT '{}',
    created_at  BIGINT           NOT NULL DEFAULT extract(epoch from NOW())::bigint,
    updated_at  BIGINT           NOT NULL DEFAULT extract(epoch from NOW())::bigint,
    deleted_at  BIGINT           NULL
);

CREATE INDEX idx_files_owner_id ON files (owner_id);
CREATE INDEX idx_files_visibility ON files (visibility) WHERE deleted_at IS NULL;
