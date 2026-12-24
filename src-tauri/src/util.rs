//! Small shared helpers: safe console output, the debug switch, and
//! platform-appropriate config/data/runtime directories.

use std::path::PathBuf;

pub fn debug() -> bool {
    static ON: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var("OPLUS_DEBUG").is_ok_and(|v| !v.is_empty() && v != "0"));
    *ON
}

pub fn is_invisible_format(c: char) -> bool {
    matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')
}

pub fn clean(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c == '\n' || c == '\t' {
            out.push(c);
        } else if c.is_control() || is_invisible_format(c) {
            out.extend(c.escape_unicode());
        } else {
            out.push(c);
        }
    }
    out
}

pub fn print_line(s: String) {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}", clean(&s));
}

pub fn home_dir() -> PathBuf {
    #[cfg(windows)]
    {
        std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

pub fn config_dir() -> PathBuf {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(home_dir)
            .join("olink")
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("olink")
    }
}

pub fn data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        config_dir().join("data")
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("olink")
    }
}

pub fn private_dir() -> anyhow::Result<PathBuf> {
    #[cfg(windows)]
    {
        let dir = config_dir().join("run");
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        let base = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute() && p.is_dir())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .ok_or_else(|| anyhow::anyhow!("no XDG_RUNTIME_DIR or HOME"))?;
        let dir = base.join("olink");
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
        let meta = std::fs::symlink_metadata(&dir)?;
        anyhow::ensure!(meta.is_dir(), "{} is not a directory", dir.display());
        if meta.permissions().mode() & 0o077 != 0 {
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
        }
        Ok(dir)
    }
}

pub fn migrate_old_name() {
    #[cfg(not(windows))]
    {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let base = |var: &str, fallback: &str| {
            std::env::var_os(var)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .or_else(|| home.as_ref().map(|h| h.join(fallback)))
        };
        for root in [base("XDG_CONFIG_HOME", ".config"), base("XDG_DATA_HOME", ".local/share")]
            .into_iter()
            .flatten()
        {
            let (old, new) = (root.join("oplus-connect-linux"), root.join("olink"));
            if old.is_dir() && !new.exists() {
                match std::fs::rename(&old, &new) {
                    Ok(()) => println!("moved {} to {}", old.display(), new.display()),
                    Err(e) => println!("  ! couldn't move {}: {e}", old.display()),
                }
            }
        }
        if let Some(cfg) = base("XDG_CONFIG_HOME", ".config") {
            let _ = std::fs::remove_file(cfg.join("autostart").join("oplus-connect-linux.desktop"));
        }
    }
}

pub fn tune_allocator() {
    #[cfg(target_os = "linux")]
    unsafe {
        libc::mallopt(libc::M_ARENA_MAX, 2);
    }
}

pub fn release_memory() {
    #[cfg(target_os = "linux")]
    unsafe {
        libc::malloc_trim(0);
    }
}

pub fn desktop_notify(summary: &str, body: &str) {
    let on = match std::env::var("OPLUS_NOTIFY") {
        Ok(v) => v != "0",
        Err(_) => crate::settings::get().desktop_notifications,
    };
    if !on {
        return;
    }
    #[cfg(windows)]
    {
        let summary = summary.to_string();
        let body = body.to_string();
        std::thread::spawn(move || {
            use winrt_toast_reborn::{Toast, ToastManager};
            let manager = ToastManager::new(ToastManager::POWERSHELL_AUM_ID);
            let mut toast = Toast::new();
            toast.text1(&summary).text2(&body);
            let _ = manager.show(&toast);
        });
    }
    #[cfg(not(windows))]
    {
        let body = body.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let _ = std::process::Command::new("notify-send")
            .args(["--app-name=Olink", "--icon=olink", "--", summary, &body])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map(|mut child| std::thread::spawn(move || child.wait()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_terminal_sequences() {
        let s = clean("hi\x1b]52;c;ZXZpbA==\x07 \u{202e}txt.exe\nnext");
        assert!(!s.contains('\x1b') && !s.contains('\x07') && !s.contains('\u{202e}'));
        assert!(s.contains("\\u{1b}") && s.ends_with("\nnext"));
    }
}
