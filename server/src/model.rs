use serde::de::Visitor;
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

impl serde::Serialize for ImageHash {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.0.to_hex())
    }
}

impl<'de> serde::Deserialize<'de> for ImageHash {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_str(HashVisitor)
    }
}

struct HashVisitor;

impl<'de> Visitor<'de> for HashVisitor {
    type Value = ImageHash;

    fn expecting(
        &self,
        formatter: &mut std::fmt::Formatter,
    ) -> std::fmt::Result {
        formatter.write_str("an integer between -2^31 and 2^31")
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        blake3::Hash::from_hex(value)
            .map(ImageHash)
            .map_err(|_| E::custom("invalid hex for hash"))
    }
}

#[derive(Serialize, Deserialize)]
pub struct User {
    pub id: UserId,
    pub handle: Box<str>,
    pub display_name: Box<str>,
    pub pfp: Option<ImageHash>,
}

pub struct UserAuth {
    pub id: UserId,
    pub email: Box<str>,
    pub password: Box<str>,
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
