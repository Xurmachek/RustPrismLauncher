use crate::settings::data_dir;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModLoader {
    Vanilla,
    Fabric,
    Quilt,
    Forge,
    NeoForge,
}

impl ModLoader {
    pub fn as_str(&self) -> &'static str {
        match self {
            ModLoader::Vanilla => "Vanilla",
            ModLoader::Fabric => "Fabric",
            ModLoader::Quilt => "Quilt",
            ModLoader::Forge => "Forge",
            ModLoader::NeoForge => "NeoForge",
        }
    }

    pub const ALL: [ModLoader; 5] = [
        ModLoader::Vanilla,
        ModLoader::Fabric,
        ModLoader::Quilt,
        ModLoader::Forge,
        ModLoader::NeoForge,
    ];
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub group: String,
    pub mc_version: String,
    pub mod_loader: ModLoader,
    pub loader_version: String,
    pub icon: String,
    pub override_java: bool,
    pub java_path: String,
    pub override_memory: bool,
    pub min_memory_mb: u32,
    pub max_memory_mb: u32,
    pub jvm_args: String,
    pub notes: String,
    pub last_launched: Option<DateTime<Utc>>,
    pub total_playtime_secs: u64,
    pub mods: Vec<ModEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModEntry {
    pub name: String,
    pub version: String,
    pub enabled: bool,
    pub provider: String,
}

impl Instance {
    pub fn new(
        name: String,
        group: String,
        mc_version: String,
        mod_loader: ModLoader,
        loader_version: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            group,
            mc_version,
            mod_loader,
            loader_version,
            icon: "grass".to_string(),
            override_java: false,
            java_path: String::new(),
            override_memory: false,
            min_memory_mb: 512,
            max_memory_mb: 4096,
            jvm_args: String::new(),
            notes: String::new(),
            last_launched: None,
            total_playtime_secs: 0,
            mods: Vec::new(),
        }
    }

    pub fn instance_dir(&self, instances_root: &PathBuf) -> PathBuf {
        let safe_name: String = self
            .name
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        instances_root.join(format!("{}_{}", safe_name, &self.id[..8]))
    }

    pub fn formatted_playtime(&self) -> String {
        let hours = self.total_playtime_secs / 3600;
        let mins = (self.total_playtime_secs % 3600) / 60;
        if hours > 0 {
            format!("{}h {}m", hours, mins)
        } else {
            format!("{}m", mins)
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct InstanceStore {
    pub instances: Vec<Instance>,
}

fn instances_path() -> PathBuf {
    data_dir().join("instances.json")
}

impl InstanceStore {
    pub fn load() -> Self {
        let path = instances_path();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(store) = serde_json::from_str::<Self>(&content) {
                return store;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = instances_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(path, json)
    }

    pub fn add(&mut self, instance: Instance) -> String {
        let id = instance.id.clone();
        self.instances.push(instance);
        let _ = self.save();
        id
    }

    pub fn remove(&mut self, id: &str) {
        self.instances.retain(|i| i.id != id);
        let _ = self.save();
    }

    pub fn duplicate(&mut self, id: &str) -> Option<String> {
        let cloned = self.instances.iter().find(|i| i.id == id)?.clone();
        let mut copy = cloned;
        copy.id = Uuid::new_v4().to_string();
        copy.name = format!("{} (Copy)", copy.name);
        copy.last_launched = None;
        copy.total_playtime_secs = 0;
        Some(self.add(copy))
    }

    pub fn grouped(&self, filter: &str) -> BTreeMap<String, Vec<&Instance>> {
        let q = filter.trim().to_lowercase();
        let mut map: BTreeMap<String, Vec<&Instance>> = BTreeMap::new();
        for inst in &self.instances {
            if !q.is_empty()
                && !inst.name.to_lowercase().contains(&q)
                && !inst.mc_version.to_lowercase().contains(&q)
                && !inst.mod_loader.as_str().to_lowercase().contains(&q)
            {
                continue;
            }
            let key = if inst.group.trim().is_empty() {
                "Ungrouped".to_string()
            } else {
                inst.group.clone()
            };
            map.entry(key).or_default().push(inst);
        }
        map
    }
}
