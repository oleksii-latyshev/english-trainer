use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PermissionState {
    Allowed,
    NotAllowed,
    NotAsked,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SystemPermissions {
    pub microphone: PermissionState,
    pub notifications: PermissionState,
    pub focus: PermissionState,
    pub accessibility: PermissionState,
}
