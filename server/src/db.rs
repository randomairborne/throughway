use rusqlite::{
    Connection, OptionalExtension, ToSql,
    types::{
        FromSql, FromSqlResult, ToSqlOutput, Value as SqlValue,
        ValueRef as SqlValueRef,
    },
};
use tokio::sync::{
    mpsc::{Receiver as MpscRx, Sender as MpscTx},
    oneshot::Sender as OneshotTx,
};

use crate::{
    Error,
    model::{ChannelId, ImageHash, MessageId, SpaceId, User, UserId},
};

type Result<T> = std::result::Result<T, Error>;

pub struct MessageDbHandle {
    sender: MpscTx<ActorMessage>,
}

// This macro generates an enum of actor messages, with the enums defined
// in the final "argument" gaining the secret tx field. It also generates
// the async function to send that actor message and wait for a response.
macro_rules! handle_actions {
    ($([$name:ident => $out:ty, $variant:ident { $($a:ident: $b:ty),+ } ])*) => {
        pub enum ActorMessage {
            $( $variant { tx: OneshotTx<Result<$out>>, $($a: $b),* } ),*
        }

        impl MessageDbHandle {
            $(
                pub async fn $name(&self, $($a: $b),*) -> Result<$out> {
                    let (tx, rx) = tokio::sync::oneshot::channel();
                    self.sender
                        .send({ActorMessage::$variant { tx, $($a),* }})
                        .await
                        .map_err(|_| Error::DatabaseHungUp)?;
                    Ok(rx.await??)
                }
            )*
        }

        fn handle_message(db: &mut MessageDatabase, msg: ActorMessage) {
            match msg {
                $(
                    ActorMessage::$variant { tx, $($a),* } => {
                        // Send failure means the other side was
                        // canceled and no longer needs a response
                        let _ = tx.send(db.$name($($a),*));
                    }
                ),*
            }
        }
    };
}

handle_actions! {
    [create_user => User, CreateUser {
        handle: Box<str>,
        email: Box<str>,
        password: Box<str>
    }]
    [create_user_token => (), CreateUserToken { id: UserId, token: Box<[u8]> }]
    [get_user => Option<User>, GetUser { id: UserId }]
    [get_user_auth => Option<(UserId, Box<str>)>, GetUserAuth { email: Box<str> }]
    [get_user_token => Option<UserId>, GetUserToken { token: Box<[u8]> }]
    [update_user => User, UpdateUser {
        id: UserId,
        handle: Box<str>,
        display_name: Box<str>,
        pfp: Option<ImageHash>
    }]
}

impl MessageDbHandle {
    pub fn new(sender: MpscTx<ActorMessage>) -> Self {
        Self { sender }
    }
}

pub struct MessageDatabase {
    receiver: MpscRx<ActorMessage>,
    conn: Connection,
}

impl MessageDatabase {
    const PRAGMAS: [(&str, &str); 7] = [
        ("journal_mode", "WAL"),
        ("synchronous", "NORMAL"),
        ("cache_size", "-65535"),
        ("mmap_size", "268435456"),
        ("temp_store", "MEMORY"),
        ("busy_timeout", "0"),
        ("foreign_keys", "ON"),
    ];
    pub fn new(receiver: MpscRx<ActorMessage>, db: Connection) -> Self {
        for (pragma, pragma_value) in Self::PRAGMAS {
            db.pragma_update(None, pragma, pragma_value)
                .expect("Hardcoded pragmas should be valid");
        }
        Self { receiver, conn: db }
    }
    fn handle_message(&mut self, msg: ActorMessage) {
        handle_message(self, msg);
    }
    fn create_user(
        &mut self,
        handle: Box<str>,
        email: Box<str>,
        password: Box<str>,
    ) -> Result<User> {
        let transaction = self.conn.transaction()?;
        let id: UserId = transaction
            .prepare_cached(
                "INSERT INTO users (handle, display_name) \
                VALUES (?1, ?1)
                RETURNING id",
            )?
            .query_one((&handle,), |a| a.get(0))?;
        transaction
            .prepare_cached(
                "INSERT INTO user_auth (id, email, password) \
                VALUES (?1, ?2, ?3)",
            )?
            .execute((id, email, password))?;
        transaction.commit()?;
        Ok(User {
            id,
            display_name: handle.clone(),
            handle,
            pfp: None,
        })
    }
    fn create_user_token(&self, id: UserId, token: Box<[u8]>) -> Result<()> {
        self.conn
            .prepare_cached(
                "INSERT INTO tokens(user, created_at, secret) \
                VALUES (?1, unixepoch(), ?2)",
            )?
            .execute((id, token))?;
        Ok(())
    }
    fn get_user(&self, user: UserId) -> Result<Option<User>> {
        let user = self
            .conn
            .prepare_cached(
                "SELECT handle, display_name, pfp FROM users WHERE id = ?1",
            )?
            .query_one((user.0,), |v| {
                Ok(User {
                    id: user,
                    handle: v.get(0)?,
                    display_name: v.get(1)?,
                    pfp: v.get(2)?,
                })
            })
            .optional()?;
        Ok(user)
    }
    fn get_user_auth(
        &self,
        email: Box<str>,
    ) -> Result<Option<(UserId, Box<str>)>> {
        let user_meta = self
            .conn
            .prepare_cached(
                "SELECT id, password FROM user_auth WHERE email = ?1",
            )?
            .query_one((email,), |v| Ok((v.get(0)?, v.get(1)?)))
            .optional()?;
        Ok(user_meta)
    }
    fn get_user_token(&self, token: Box<[u8]>) -> Result<Option<UserId>> {
        let id = self
            .conn
            .prepare_cached("SELECT user FROM tokens WHERE secret = ?1")?
            .query_one((token,), |v| Ok(v.get(0)?))
            .optional()?;
        Ok(id)
    }
    fn update_user(
        &self,
        id: UserId,
        handle: Box<str>,
        display_name: Box<str>,
        pfp: Option<ImageHash>,
    ) -> Result<User> {
        let (handle, display_name, pfp) = self
            .conn
            .prepare_cached(
                "UPDATE users \
                SET handle = ?2, display_name = ?3, pfp = ?4 \
                WHERE id = ?1 \
                RETURNING handle, display_name, pfp",
            )?
            .query_one((id, handle, display_name, pfp), |v| {
                Ok((v.get(0)?, v.get(1)?, v.get(2)?))
            })?;
        Ok(User {
            id,
            handle,
            display_name,
            pfp,
        })
    }
}

pub fn database_actor(mut actor: MessageDatabase) {
    while let Some(msg) = actor.receiver.blocking_recv() {
        actor.handle_message(msg);
    }
    // if we can't close... well, we're already shutting down
    let _ = actor.conn.close();
}

// Utilities

impl ToSql for UserId {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Owned(SqlValue::Integer(self.0)))
    }
}

impl FromSql for UserId {
    fn column_result(value: SqlValueRef<'_>) -> FromSqlResult<Self> {
        i64::column_result(value).map(Self)
    }
}

impl ToSql for SpaceId {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Owned(SqlValue::Integer(self.0)))
    }
}

impl FromSql for SpaceId {
    fn column_result(value: SqlValueRef<'_>) -> FromSqlResult<Self> {
        i64::column_result(value).map(Self)
    }
}

impl ToSql for ChannelId {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Owned(SqlValue::Integer(self.0)))
    }
}

impl FromSql for ChannelId {
    fn column_result(value: SqlValueRef<'_>) -> FromSqlResult<Self> {
        i64::column_result(value).map(Self)
    }
}

impl ToSql for MessageId {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Owned(SqlValue::Integer(self.0)))
    }
}

impl FromSql for MessageId {
    fn column_result(value: SqlValueRef<'_>) -> FromSqlResult<Self> {
        i64::column_result(value).map(Self)
    }
}

impl ToSql for ImageHash {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Borrowed(SqlValueRef::Blob(self.0.as_bytes())))
    }
}

impl FromSql for ImageHash {
    fn column_result(value: SqlValueRef<'_>) -> FromSqlResult<Self> {
        <[u8; 32]>::column_result(value)
            .map(|v| Self(blake3::Hash::from_bytes(v)))
    }
}
