use crate::settings::data_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountType {
    Offline,
    Microsoft,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub username: String,
    pub uuid: String,
    pub account_type: AccountType,
    pub active: bool,
}

impl Account {
    pub fn new_offline(username: String) -> Self {
        let offline_ns = Uuid::NAMESPACE_OID;
        let uuid = Uuid::new_v3(&offline_ns, format!("OfflinePlayer:{}", username).as_bytes());
        Self {
            id: Uuid::new_v4().to_string(),
            username,
            uuid: uuid.to_string(),
            account_type: AccountType::Offline,
            active: false,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AccountStore {
    pub accounts: Vec<Account>,
}

fn accounts_path() -> PathBuf {
    data_dir().join("accounts.json")
}

impl AccountStore {
    pub fn load() -> Self {
        let path = accounts_path();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(store) = serde_json::from_str::<Self>(&content) {
                return store;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = accounts_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(path, json)
    }

    pub fn active(&self) -> Option<&Account> {
        self.accounts.iter().find(|a| a.active).or_else(|| self.accounts.first())
    }

    pub fn set_active(&mut self, id: &str) {
        for acc in &mut self.accounts {
            acc.active = acc.id == id;
        }
        let _ = self.save();
    }

    pub fn add_offline(&mut self, username: String) {
        let trimmed = username.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let mut acc = Account::new_offline(trimmed);
        if self.accounts.is_empty() {
            acc.active = true;
        }
        self.accounts.push(acc);
        let _ = self.save();
    }

    pub fn remove(&mut self, id: &str) {
        let was_active = self.accounts.iter().any(|a| a.id == id && a.active);
        self.accounts.retain(|a| a.id != id);
        if was_active {
            if let Some(first) = self.accounts.first_mut() {
                first.active = true;
            }
        }
        let _ = self.save();
    }
}
