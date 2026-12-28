use crate::account::Account;
use crate::instance::Instance;
use crate::settings::LauncherSettings;
use chrono::Utc;
use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

const MAX_LOG_LINES: usize = 2000;

pub struct RunningInstance {
    pub instance_id: String,
    pub instance_name: String,
    pub child: Child,
    pub started_at: chrono::DateTime<Utc>,
    pub logs: Arc<Mutex<VecDeque<String>>>,
}

impl RunningInstance {
    pub fn kill(&mut self) -> std::io::Result<()> {
        self.child.kill()
    }

    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn log_snapshot(&self) -> Vec<String> {
        self.logs
            .lock()
            .map(|guard| guard.iter().cloned().collect())
            .unwrap_or_default()
    }
}

pub fn build_launch_args(
    instance: &Instance,
    settings: &LauncherSettings,
    account: Option<&Account>,
) -> Vec<String> {
    let min_mem = if instance.override_memory {
        instance.min_memory_mb
    } else {
        settings.min_memory_mb
    };
    let max_mem = if instance.override_memory {
        instance.max_memory_mb
    } else {
        settings.max_memory_mb
    };
    let game_dir = instance.instance_dir(&settings.instances_dir);

    let mut args = vec![
        format!("-Xms{}m", min_mem),
        format!("-Xmx{}m", max_mem),
    ];

    let extra_jvm = if !instance.jvm_args.trim().is_empty() {
        &instance.jvm_args
    } else {
        &settings.jvm_args
    };
    for token in extra_jvm.split_whitespace() {
        args.push(token.to_string());
    }

    args.push("-Dprism.launcher=RustPrismLauncher".to_string());
    args.push(format!("-Dminecraft.gameDir={}", game_dir.display()));

    if let Some(acc) = account {
        args.push(format!("-Dminecraft.username={}", acc.username));
        args.push(format!("-Dminecraft.uuid={}", acc.uuid));
    }

    args.push("-version".to_string());
    args
}

pub fn launch_instance(
    instance: &Instance,
    settings: &LauncherSettings,
    account: Option<&Account>,
) -> Result<RunningInstance, String> {
    let java = if instance.override_java && !instance.java_path.trim().is_empty() {
        instance.java_path.clone()
    } else {
        settings.java_path.clone()
    };

    let game_dir = instance.instance_dir(&settings.instances_dir);
    let _ = std::fs::create_dir_all(game_dir.join(".minecraft"));

    let args = build_launch_args(instance, settings, account);
    let logs = Arc::new(Mutex::new(VecDeque::with_capacity(MAX_LOG_LINES)));
    push_log(
        &logs,
        format!(
            "[RustPrismLauncher] Launching '{}' (MC {} / {})",
            instance.name,
            instance.mc_version,
            instance.mod_loader.as_str()
        ),
    );
    push_log(&logs, format!("[RustPrismLauncher] Command: {} {}", java, args.join(" ")));

    let mut cmd = Command::new(&java);
    cmd.args(&args)
        .current_dir(&game_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| {
        format!(
            "Failed to start Java ('{}'): {}. Configure a valid Java path in Settings.",
            java, e
        )
    })?;

    if let Some(stdout) = child.stdout.take() {
        let log_clone = Arc::clone(&logs);
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                push_log(&log_clone, line);
            }
        });
    }
    if let Some(stderr) = child.stderr.take() {
        let log_clone = Arc::clone(&logs);
        thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                push_log(&log_clone, format!("[STDERR] {}", line));
            }
        });
    }

    Ok(RunningInstance {
        instance_id: instance.id.clone(),
        instance_name: instance.name.clone(),
        child,
        started_at: Utc::now(),
        logs,
    })
}

fn push_log(logs: &Arc<Mutex<VecDeque<String>>>, line: String) {
    if let Ok(mut guard) = logs.lock() {
        if guard.len() >= MAX_LOG_LINES {
            guard.pop_front();
        }
        guard.push_back(line);
    }
}
