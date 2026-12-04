use std::io::{self, Write};

use anyhow::{Context, Result, bail};

use crate::config::load_global_config;
use crate::update::{available_update, current_release_tag};

/// Check fresh release metadata before running an eligible CLI command. Never install anything.
pub fn preflight() -> Result<()> {
    preflight_with(
        load_global_config().map(|config| config.update_check.enabled),
        current_release_tag(),
        available_update,
        io::stderr(),
    )
}

/// Explicitly report update availability without consulting automatic-check preferences.
pub fn check() -> Result<()> {
    let current = current_release_tag();
    let latest = available_update().context("could not verify the latest Wleaf666/cpkg release")?;
    let mut stdout = io::stdout().lock();
    if let Some(latest) = latest {
        writeln!(
            stdout,
            "cpkg {current} is behind {latest}. Run `cpkg update` to install it."
        )?;
    } else {
        writeln!(stdout, "cpkg is already up to date ({current})")?;
    }
    Ok(())
}

fn preflight_with(
    enabled: Result<bool>,
    current: &str,
    check: impl FnOnce() -> Result<Option<String>>,
    mut stderr: impl Write,
) -> Result<()> {
    let latest = enabled.and_then(|enabled| if enabled { check() } else { Ok(None) });
    match latest {
        Ok(Some(latest)) => {
            bail!(
                "cpkg {current} is behind {latest}. Run `cpkg update` before retrying this command."
            )
        }
        Ok(None) => {}
        Err(error) => {
            // A closed stderr must not turn an unverifiable check into a command failure.
            let _ = writeln!(
                stderr,
                "Warning: could not verify the latest Wleaf666/cpkg release ({error}); continuing without an update check."
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_fix_release_blocks_and_directs_user_to_update() {
        let mut stderr = Vec::new();
        let error = preflight_with(
            Ok(true),
            "v1.2.3-fix9",
            || Ok(Some("v1.2.3-fix10".to_owned())),
            &mut stderr,
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "cpkg v1.2.3-fix9 is behind v1.2.3-fix10. Run `cpkg update` before retrying this command."
        );
        assert!(stderr.is_empty());
    }

    #[test]
    fn current_or_older_release_allows_command_without_warning() {
        let mut stderr = Vec::new();
        preflight_with(Ok(true), "v1.2.3-fix10", || Ok(None), &mut stderr).unwrap();
        assert!(stderr.is_empty());
    }

    #[test]
    fn unavailable_or_invalid_metadata_warns_and_allows_command() {
        for reason in ["GitHub timeout", "invalid cpkg release version"] {
            let mut stderr = Vec::new();
            preflight_with(Ok(true), "v1.2.3", || bail!("{reason}"), &mut stderr).unwrap();
            let warning = String::from_utf8(stderr).unwrap();
            assert!(warning.contains("could not verify the latest Wleaf666/cpkg release"));
            assert!(warning.contains(reason));
            assert!(warning.contains("continuing without an update check"));
        }
    }

    #[test]
    fn disabled_check_neither_fetches_nor_warns() {
        let mut stderr = Vec::new();
        preflight_with(
            Ok(false),
            "v1.2.3",
            || panic!("disabled check must not fetch"),
            &mut stderr,
        )
        .unwrap();
        assert!(stderr.is_empty());
    }
}
