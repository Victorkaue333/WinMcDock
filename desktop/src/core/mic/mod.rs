//! Which apps are using the microphone right now (RF-033 island), independent of the OS
//! source (Core Audio capture sessions on Windows). Only app identity; no audio, ever.

/// One app holding an active capture session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MicApp {
    pub name: String,
    /// Full image path; `None` when the process could not be opened (protected/elevated).
    pub exe: Option<String>,
}

/// Snapshot of microphone use: empty when nothing is capturing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MicActivity {
    pub apps: Vec<MicApp>,
}

impl MicActivity {
    /// Deduplicated (same exe, case-insensitive: Chromium captures from a child process of
    /// the same exe, and one app may capture from several endpoints) and sorted by name.
    pub fn new(mut apps: Vec<MicApp>) -> Self {
        apps.sort_by_cached_key(|a| (a.exe.as_ref().map(|e| e.to_lowercase()), a.name.clone()));
        apps.dedup_by(|a, b| match (&a.exe, &b.exe) {
            (Some(x), Some(y)) => x.to_lowercase() == y.to_lowercase(),
            (None, None) => a.name == b.name,
            _ => false,
        });
        apps.sort_by_cached_key(|a| a.name.to_lowercase());
        Self { apps }
    }

    pub fn is_active(&self) -> bool {
        !self.apps.is_empty()
    }
}

/// Name shown for a capture session: the session's own display name when it set one
/// (`@`-prefixed values are unresolved resource references), else the exe file stem.
pub fn app_name(session_name: &str, exe: Option<&str>) -> String {
    let session_name = session_name.trim();
    if !session_name.is_empty() && !session_name.starts_with('@') {
        return session_name.to_owned();
    }
    exe.and_then(|p| p.rsplit(['\\', '/']).next())
        .map(|f| f.rsplit_once('.').map_or(f, |(stem, _)| stem))
        .filter(|s| !s.is_empty())
        .unwrap_or("Aplicativo")
        .to_owned()
}

/// The island's line for microphone use: "App · gravando", plus "+N" for more apps.
/// `None` when nothing is capturing.
pub fn mic_line(a: &MicActivity) -> Option<String> {
    let first = a.apps.first()?;
    let more = a.apps.len() - 1;
    let line = format!("{} · gravando", first.name);
    Some(if more > 0 {
        format!("{line}  +{more}")
    } else {
        line
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mic_line_names_the_first_app_and_counts_the_rest() {
        assert_eq!(mic_line(&MicActivity::default()), None);
        let one = MicActivity::new(vec![app("Discord", None)]);
        assert_eq!(mic_line(&one).as_deref(), Some("Discord · gravando"));
        let two = MicActivity::new(vec![app("Zoom", None), app("Discord", None)]);
        assert_eq!(mic_line(&two).as_deref(), Some("Discord · gravando  +1"));
    }

    fn app(name: &str, exe: Option<&str>) -> MicApp {
        MicApp {
            name: name.into(),
            exe: exe.map(Into::into),
        }
    }

    #[test]
    fn empty_is_inactive() {
        assert!(!MicActivity::default().is_active());
        assert!(!MicActivity::new(vec![]).is_active());
    }

    #[test]
    fn dedupes_by_exe_case_insensitive_and_sorts() {
        let a = MicActivity::new(vec![
            app("chrome", Some(r"C:\P\Chrome.exe")),
            app("Touch Speaker", Some(r"C:\T\Touch Speaker.exe")),
            app("chrome", Some(r"c:\p\chrome.exe")),
            app("Discord", None),
            app("Discord", None),
        ]);
        let names: Vec<&str> = a.apps.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, ["chrome", "Discord", "Touch Speaker"]);
        assert!(a.is_active());
    }

    #[test]
    fn keeps_different_exes_with_same_name() {
        let a = MicActivity::new(vec![
            app("x", Some(r"C:\a\x.exe")),
            app("x", Some(r"C:\b\x.exe")),
        ]);
        assert_eq!(a.apps.len(), 2);
    }

    #[test]
    fn name_prefers_session_then_stem() {
        let exe = Some(r"C:\Users\u\AppData\Local\Programs\Touch Speaker\Touch Speaker.exe");
        assert_eq!(app_name("Gravador", exe), "Gravador");
        assert_eq!(app_name("", exe), "Touch Speaker");
        assert_eq!(app_name("@%SystemRoot%\\x.dll,-1", exe), "Touch Speaker");
        assert_eq!(app_name("  ", Some("noext")), "noext");
        assert_eq!(app_name("", None), "Aplicativo");
    }
}
