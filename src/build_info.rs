//! Build metadata embedded at compile time by `build.rs`. Identical on desktop and web.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildInfo {
    pub version: &'static str,
    pub git_sha: &'static str,
    pub profile: &'static str,
    pub build_time: &'static str,
    pub target: &'static str,
}

impl BuildInfo {
    pub const fn current() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION"),
            git_sha: env!("GPUI_DEMO_GIT_SHA"),
            profile: env!("GPUI_DEMO_PROFILE"),
            build_time: env!("GPUI_DEMO_BUILD_TIME"),
            target: env!("GPUI_DEMO_TARGET"),
        }
    }

    /// Label/value pairs in display order.
    pub fn rows(&self) -> [(&'static str, &'static str); 5] {
        [
            ("Version", self.version),
            ("Commit", self.git_sha),
            ("Profile", self.profile),
            ("Built", self.build_time),
            ("Target", self.target),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_populated() {
        let info = BuildInfo::current();
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert!(!info.git_sha.is_empty());
        assert!(matches!(info.profile, "debug" | "release"));
        // YYYY-MM-DDTHH:MM:SSZ
        assert_eq!(info.build_time.len(), 20);
        assert!(info.build_time.ends_with('Z'));
        assert!(!info.target.is_empty());
    }

    #[test]
    fn rows_cover_all_fields() {
        let rows = BuildInfo::current().rows();
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0].0, "Version");
    }
}
