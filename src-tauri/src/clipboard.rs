//! Desktop clipboard access.
//! Windows uses `arboard` with lightweight polling (`Watch::Poll`).

#[cfg(windows)]
mod win {
    use std::path::PathBuf;

    pub const SECRET_HINT: &str = "x-kde-passwordManagerHint";

    #[derive(Debug, Clone)]
    #[allow(dead_code)]
    pub enum Tool {
        Windows,
        Xclip(PathBuf),
    }

    impl Tool {
        pub fn name(&self) -> &'static str {
            match self {
                Tool::Windows => "windows-clipboard",
                Tool::Xclip(_) => "xclip",
            }
        }
    }

    pub fn detect() -> Vec<Tool> {
        vec![Tool::Windows]
    }

    pub fn write(_tools: &[Tool], text: &str) -> Result<&'static str, String> {
        let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
        cb.set_text(text.to_string()).map_err(|e| e.to_string())?;
        Ok("windows-clipboard")
    }

    pub fn read(_tool: &Tool) -> Option<String> {
        let mut cb = arboard::Clipboard::new().ok()?;
        cb.get_text().ok()
    }

    pub fn is_secret(_tool: &Tool) -> bool {
        false
    }

    pub type WatchLines = tokio::io::Lines<tokio::io::BufReader<tokio::process::ChildStdout>>;

    #[allow(dead_code)]
    pub enum Watch {
        Events {
            child: tokio::process::Child,
            lines: WatchLines,
            tool: Tool,
        },
        Poll(Tool),
    }

    #[derive(Debug)]
    #[allow(dead_code)]
    pub enum Unwatchable {
        NoTool,
        NeedsXclip(String),
    }

    pub async fn watch(tools: &[Tool]) -> Result<Watch, Unwatchable> {
        match tools.first() {
            Some(t) => Ok(Watch::Poll(t.clone())),
            None => Err(Unwatchable::NoTool),
        }
    }
}

#[cfg(windows)]
pub use win::*;
