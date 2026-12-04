use std::net::IpAddr;

use chrono::{DateTime, Utc};
use sqlx::FromRow;
use uuid::Uuid;

use crate::models::Role;

#[derive(Debug, FromRow)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub remember_me: bool,
    pub ip_address: Option<IpAddr>,
    pub user_agent: Option<String>,
    pub city: Option<String>,
    pub country_code: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

pub struct ClientInfo {
    pub ip_address: Option<IpAddr>,
    pub user_agent: Option<String>,
    pub city: Option<String>,
    pub country_code: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

pub struct NewSession<'a> {
    pub id: Uuid,
    pub user_id: Uuid,
    pub refresh_token_hash: &'a [u8],
    pub remember_me: bool,
    pub expires_at: DateTime<Utc>,
    pub client: &'a ClientInfo,
}

pub struct RefreshSession {
    pub id: Uuid,
    pub user_id: Uuid,
    pub refresh_token_hash: Vec<u8>,
    pub remember_me: bool,
    pub expires_at: DateTime<Utc>,
    pub role: Role,
}

pub struct SessionRotation<'a> {
    pub id: Uuid,
    pub old_hash: &'a [u8],
    pub new_hash: &'a [u8],
    pub expires_at: DateTime<Utc>,
    pub client: &'a ClientInfo,
}
