CREATE TABLE postari (
    id BIGSERIAL PRIMARY KEY,
    title TEXT NOT NULL,
    user_id BIGINT REFERENCES users(id) NOT NULL,
    created_at BIGINT NOT NULL DEFAULT extract(epoch from NOW())::bigint,
    updated_at BIGINT NOT NULL DEFAULT extract(epoch from NOW())::bigint
);
