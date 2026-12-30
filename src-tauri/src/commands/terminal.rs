use super::Access;
use tauri::State;

#[tauri::command]
pub async fn open_terminal(path: String, access: State<'_, Access>) -> Result<(), String> {
    let folder = access.check(&path, false)?;
    if !folder.is_dir() {
        return Err("Command Prompt requires a folder.".into());
    }
    #[cfg(windows)]
    {
        terminal_command(&folder)?
            .spawn()
            .map_err(|error| error.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    Err("Command Prompt is available on Windows desktop only.".into())
}

#[cfg(windows)]
fn terminal_command(folder: &std::path::Path) -> Result<std::process::Command, String> {
    use std::os::windows::process::CommandExt;
    // cmd does not accept the verbatim prefix returned by canonicalize().
    let path = folder
        .to_str()
        .ok_or("The folder path is not valid Unicode.")?;
    let path = path.strip_prefix(r"\\?\").unwrap_or(path);
    if path.starts_with(r"UNC\") || path.starts_with(r"\\") {
        return Err("Command Prompt requires a local drive. Open a local folder first.".into());
    }
    let windows =
        std::env::var_os("SystemRoot").ok_or("Windows system directory is unavailable.")?;
    let mut command = std::process::Command::new(
        std::path::PathBuf::from(windows)
            .join("System32")
            .join("cmd.exe"),
    );
    // No user text is interpreted as a command. /D disables cmd AutoRun scripts.
    command
        .arg("/D")
        .current_dir(path)
        .creation_flags(0x00000010);
    Ok(command)
}

#[cfg(all(test, windows))]
mod tests {
    use super::terminal_command;
    use std::path::Path;

    #[test]
    fn directory_is_passed_as_working_directory_and_never_as_shell_code() {
        let command = terminal_command(Path::new(r"\\?\C:\Users\demo\files & notes")).unwrap();
        assert_eq!(command.get_args().collect::<Vec<_>>(), vec!["/D"]);
        assert_eq!(
            command.get_current_dir(),
            Some(Path::new(r"C:\Users\demo\files & notes"))
        );
        assert!(
            command
                .get_program()
                .to_string_lossy()
                .ends_with(r"System32\cmd.exe")
        );
    }

    #[test]
    fn unc_paths_have_a_clear_error() {
        assert!(terminal_command(Path::new(r"\\?\UNC\server\share")).is_err());
        assert!(terminal_command(Path::new(r"\\server\share")).is_err());
    }
}
