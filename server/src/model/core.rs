use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Hash, PartialEq, Eq, Deserialize, Serialize)]
pub struct UserId(pub i64);
#[derive(Clone, Copy, Hash, PartialEq, Eq, Deserialize, Serialize)]
pub struct SpaceId(pub i64);
#[derive(Clone, Copy, Hash, PartialEq, Eq, Deserialize, Serialize)]
pub struct ChannelId(pub i64);
#[derive(Clone, Copy, Hash, PartialEq, Eq, Deserialize, Serialize)]
pub struct MessageId(pub i64);

pub struct ImageHash(pub blake3::Hash);

#[derive(Serialize, Deserialize)]
pub struct User {
    pub id: UserId,
    pub handle: Box<str>,
    pub display_name: Box<str>,
    pub pfp: Option<ImageHash>,
}

#[derive(Serialize, Deserialize)]
pub struct Space {
    pub id: SpaceId,
    pub name: Box<str>,
    pub channels: Box<[Channel]>,
}

#[derive(Serialize, Deserialize)]
pub struct Channel {
    pub id: ChannelId,
    pub name: Box<str>,
    pub space: SpaceId,
}

#[derive(Serialize, Deserialize)]
pub struct Message {
    pub id: MessageId,
    pub content: Box<str>,
    pub author: UserId,
    pub channel: ChannelId,
    pub attachments: Box<[ImageHash]>,
}

#[derive(Serialize, Deserialize)]
pub struct Attachment {
    pub hash: ImageHash,
    pub ordering: i64,
    pub message: MessageId,
}
