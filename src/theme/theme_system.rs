//! What the system says about its own light/dark preference.
//!
//! Kept apart from the tokens: the palette is a design decision, this is a question asked of
//! Windows, and a reader who wants to know where a wrong startup look comes from should find the
//! query without walking through colour definitions.

/// Ask the system whether applications should use the light theme.
///
/// Reads `AppsUseLightTheme` from the registry; anything unexpected means light.
pub fn system_prefers_light() -> bool {
    #[cfg(windows)]
    {
        // CREATE_NO_WINDOW: the startup theme query must not flash a console of its own.
        use std::os::windows::process::CommandExt;
        let output = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .creation_flags(0x0800_0000)
            .output();
        if let Ok(output) = output {
            let text = String::from_utf8_lossy(&output.stdout);
            if let Some(value) = text.split("REG_DWORD").nth(1) {
                return !value.trim().starts_with("0x0");
            }
        }
        true
    }
    #[cfg(not(windows))]
    {
        true
    }
}
