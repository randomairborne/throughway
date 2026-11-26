CREATE TABLE users (
    id INTEGER PRIMARY KEY,
    handle TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    pfp BLOB NOT NULL
) STRICT;

CREATE TABLE user_auth (
    id INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    email TEXT NOT NULL UNIQUE,
    password TEXT NOT NULL
) STRICT;

CREATE INDEX auth_by_email ON user_auth(email);

CREATE TABLE tokens (
    user INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at INTEGER NOT NULL,
    secret BLOB NOT NULL
) STRICT;

CREATE INDEX token_expiry ON tokens(created_at);
CREATE INDEX token_lookup ON tokens(secret);

CREATE TABLE spaces (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL
) STRICT;

CREATE TABLE space_memberships (
    space INTEGER NOT NULL,
    user INTEGER NOT NULL,
    UNIQUE (space, user)
) STRICT;

CREATE TABLE channels (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    space INTEGER NOT NULL REFERENCES spaces(id) ON DELETE CASCADE
) STRICT;

CREATE TABLE messages (
    id INTEGER PRIMARY KEY,
    content TEXT NOT NULL,
    author INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    channel INTEGER NOT NULL REFERENCES channels(id) ON DELETE CASCADE
) STRICT;

CREATE TABLE message_attachments (
   attachment BLOB NOT NULL, 
   ordering INTEGER NOT NULL,
   message INTEGER NOT NULL REFERENCES messages(id) ON DELETE CASCADE
) STRICT;
