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

macro_rules! handle_action {
    ($name:ident, $variant:path, $out:ty, $($a:ident, $b:ty),+) => {
        pub async fn $name(self, $($a: $b),*) -> Result<$out> {
            let (tx, rx) = tokio::sync::oneshot::channel();
            self.sender.send({ $variant { tx, $($a),* }});
            Ok(rx.await??)
        }
    };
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
                pub async fn $name(self, $($a: $b),*) -> Result<$out> {
                    let (tx, rx) = tokio::sync::oneshot::channel();
                    self.sender.send({ActorMessage::$variant { tx, $($a),* }});
                    Ok(rx.await??)
                }
            )*
        }

        fn handle_message(db: &mut MessageDatabase, msg: ActorMessage) {
            match msg {
                $(
                    ActorMessage::$variant { tx, $($a),* } => {
                        tx.send(db.$name($($a),*));
                    }
                ),*
            }
        }
    };
}

handle_actions! {
    [set_user => (), SetUser { user: User, email: Box<str>, password: Box<str> }]
    [get_user => Option<User>, GetUser { id: UserId }]
    [get_user_auth => Option<(UserId, Box<str>)>, GetUserAuth { email: Box<str> }]
    [get_user_token => Option<UserId>, GetUserToken { token: Box<str> }]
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
    pub fn new(receiver: MpscRx<ActorMessage>, db: Connection) -> Self {
        Self { receiver, conn: db }
    }
    fn handle_message(&mut self, msg: ActorMessage) {
        handle_message(self, msg);
    }
    fn set_user(
        &mut self,
        user: User,
        email: Box<str>,
        password: Box<str>,
    ) -> Result<()> {
        let transaction = self.conn.transaction()?;
        transaction
            .prepare_cached(
                "INSERT INTO user_auth (id, email, password) \
                VALUES (?1, ?2, ?3)",
            )?
            .execute((user.id, email, password))?;
        transaction
            .prepare_cached(
                "INSERT INTO users (id, handle, display_name, pfp) \
                VALUES (?1, ?2, ?3, ?4)",
            )?
            .execute((user.id, user.handle, user.display_name, user.pfp))?;
        transaction.commit()?;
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
            .prepare_cached("SELECT id, password FROM users WHERE id = ?1")?
            .query_one((email,), |v| Ok((v.get(0)?, v.get(1)?)))
            .optional()?;
        Ok(user_meta)
    }
    fn get_user_token(&self, token: Box<str>) -> Result<Option<UserId>> {
        let id = self
            .conn
            .prepare_cached("SELECT id FROM tokens WHERE id = ?1")?
            .query_one((token,), |v| Ok(v.get(0)?))
            .optional()?;
        Ok(id)
    }
}

pub fn database_actor(mut actor: MessageDatabase) {
    while let Some(msg) = actor.receiver.blocking_recv() {
        actor.handle_message(msg);
    }
    actor.conn.close();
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
