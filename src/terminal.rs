use crate::{
    catalog::validate_command,
    contracts::{DispatchError, DispatchRequest, Dispatcher, TerminalTarget},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    process::{Child, Command},
    thread,
    time::{Duration, Instant},
};

const TERMINAL_EXE: &str = "wt.exe";
const POWERSHELL_EXE: &str = "pwsh.exe";

#[derive(Clone, Debug)]
pub struct TerminalDispatcher {
    target: TerminalTarget,
    terminal_executable: Option<PathBuf>,
}

impl TerminalDispatcher {
    pub fn new(target: TerminalTarget) -> Self {
        Self {
            target,
            terminal_executable: None,
        }
    }

    /// Uses a specific Windows Terminal installation while retaining normal PowerShell discovery.
    pub fn with_terminal_executable(target: TerminalTarget, terminal_executable: PathBuf) -> Self {
        Self {
            target,
            terminal_executable: Some(terminal_executable),
        }
    }
}

impl Dispatcher for TerminalDispatcher {
    fn dispatch(&self, request: &DispatchRequest) -> Result<(), DispatchError> {
        validate_command(&request.command)
            .map_err(|error| DispatchError::Failed(error.to_string()))?;
        let target = window_target(&self.target)?;
        let locations = current_environment().map_err(|error| {
            DispatchError::Failed(format!(
                "Não foi possível consultar o ambiente atual do Windows. {error}"
            ))
        })?;

        let terminal = locations.find_terminal(self.terminal_executable.as_deref())?;
        let powershell = locations.find_powershell()?;
        let home = locations.profile.as_deref().filter(|path| path.is_dir());
        let arguments = terminal_arguments(target, home, &powershell, request);
        let child = Command::new(&terminal)
            .args(arguments)
            .spawn()
            .map_err(|error| {
                if !is_executable_path(&terminal) {
                    missing_dependency(TERMINAL_EXE, &terminal.display().to_string())
                } else {
                    DispatchError::Failed(format!(
                        "Não foi possível abrir o Windows Terminal. {error}"
                    ))
                }
            })?;

        observe_dispatch(child)
    }
}

fn window_target(target: &TerminalTarget) -> Result<&str, DispatchError> {
    match target {
        TerminalTarget::Recent => Ok("last"),
        TerminalTarget::Named(name)
            if name.starts_with(|character: char| character.is_ascii_alphabetic())
                && name.len() <= 100
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
                && !name.eq_ignore_ascii_case("last")
                && !name.eq_ignore_ascii_case("new") =>
        {
            Ok(name)
        }
        TerminalTarget::Named(_) => Err(DispatchError::Failed(
            "Nome de janela do Windows Terminal inválido.".into(),
        )),
    }
}

fn terminal_arguments(
    target: &str,
    home: Option<&Path>,
    powershell: &Path,
    request: &DispatchRequest,
) -> Vec<OsString> {
    let mut args = vec![
        "-w".into(),
        target.into(),
        "new-tab".into(),
        "--reloadEnvironment".into(),
    ];
    if let Some(home) = home {
        args.extend(["-d".into(), escape_terminal_path(home)]);
    }
    args.extend([
        "--title".into(),
        format!("Órbita · {}", request.title.replace(';', "·")).into(),
        "--useApplicationTitle".into(),
        escape_terminal_path(powershell),
        "-NoLogo".into(),
        "-NoExit".into(),
        "-EncodedCommand".into(),
        encoded_command(&request.command).into(),
    ]);
    args
}

fn escape_terminal_path(path: &Path) -> OsString {
    let value = path.as_os_str();
    if value.as_encoded_bytes().contains(&b';') {
        // Windows Terminal splits its argument vector at unescaped semicolons.
        value.to_string_lossy().replace(';', "\\;").into()
    } else {
        value.to_owned()
    }
}

fn encoded_command(script: &str) -> String {
    let bytes: Vec<_> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    STANDARD.encode(bytes)
}

fn observe_dispatch(mut child: Child) -> Result<(), DispatchError> {
    // A client opening the first window may stay alive as the terminal host.
    let deadline = Instant::now() + Duration::from_millis(500);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => {
                return Err(DispatchError::Failed(format!(
                    "O Windows Terminal recusou a solicitação ({status})."
                )));
            }
            Ok(None) if Instant::now() >= deadline => return Ok(()),
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(error) => {
                return Err(DispatchError::Failed(format!(
                    "Falha ao consultar o Windows Terminal. {error}"
                )));
            }
        }
    }
}

#[derive(Default)]
struct SearchLocations {
    local_app_data: Option<PathBuf>,
    program_files: Option<PathBuf>,
    profile: Option<PathBuf>,
    path: Option<OsString>,
}

impl SearchLocations {
    fn windows_app_alias(&self, executable: &str) -> Option<PathBuf> {
        Some(
            self.local_app_data
                .as_ref()?
                .join("Microsoft/WindowsApps")
                .join(executable),
        )
    }

    fn find_terminal(&self, override_path: Option<&Path>) -> Result<PathBuf, DispatchError> {
        if let Some(executable) = override_path {
            return if is_executable_path(executable) {
                Ok(executable.to_owned())
            } else {
                Err(missing_dependency(
                    TERMINAL_EXE,
                    &executable.display().to_string(),
                ))
            };
        }
        let preferred: Vec<_> = self.windows_app_alias(TERMINAL_EXE).into_iter().collect();
        self.find(TERMINAL_EXE, &preferred)
    }

    fn find_powershell(&self) -> Result<PathBuf, DispatchError> {
        let installed = self
            .program_files
            .as_ref()
            .map(|directory| directory.join("PowerShell").join("7").join(POWERSHELL_EXE));
        let preferred: Vec<_> = [installed, self.windows_app_alias(POWERSHELL_EXE)]
            .into_iter()
            .flatten()
            .collect();
        self.find(POWERSHELL_EXE, &preferred)
    }

    fn find(
        &self,
        executable: &'static str,
        preferred: &[PathBuf],
    ) -> Result<PathBuf, DispatchError> {
        let resolved = preferred
            .iter()
            .find(|path| is_executable_path(path))
            .cloned()
            .or_else(|| {
                std::env::split_paths(self.path.as_deref()?)
                    .filter(|directory| directory.is_absolute())
                    .map(|directory| directory.join(executable))
                    .find(|candidate| is_executable_path(candidate))
            });
        resolved.ok_or_else(|| {
            let locations = preferred
                .iter()
                .map(|path| path.display().to_string())
                .chain(["PATH atual do Windows".into()])
                .collect::<Vec<_>>()
                .join(", ");
            missing_dependency(executable, &locations)
        })
    }
}

fn missing_dependency(executable: &'static str, searched: &str) -> DispatchError {
    DispatchError::MissingDependency {
        executable,
        searched: searched.into(),
    }
}

fn is_executable_path(path: &Path) -> bool {
    path.is_absolute()
        && path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
        && std::fs::symlink_metadata(path).is_ok_and(|metadata| {
            if metadata.file_type().is_symlink() {
                path.is_file()
            } else {
                metadata.is_file()
            }
        })
}

#[cfg(windows)]
fn current_environment() -> io::Result<SearchLocations> {
    use std::{
        ffi::c_void,
        os::windows::{
            ffi::OsStringExt,
            io::{FromRawHandle, OwnedHandle},
        },
        ptr::null_mut,
        slice,
    };
    use windows_sys::Win32::{
        Security::{TOKEN_DUPLICATE, TOKEN_QUERY},
        System::{
            Environment::{CreateEnvironmentBlock, DestroyEnvironmentBlock},
            Threading::{GetCurrentProcess, OpenProcessToken},
        },
    };

    struct EnvironmentBlock(*mut c_void);

    impl Drop for EnvironmentBlock {
        fn drop(&mut self) {
            // This pointer comes from a successful CreateEnvironmentBlock call.
            unsafe { DestroyEnvironmentBlock(self.0) };
        }
    }

    let mut token = null_mut();
    // GetCurrentProcess supplies a pseudo-handle for the running process.
    if unsafe {
        OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_QUERY | TOKEN_DUPLICATE,
            &mut token,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    // OpenProcessToken returns an owned handle on success.
    let _token = unsafe { OwnedHandle::from_raw_handle(token) };
    let mut raw = null_mut();
    // Do not inherit the resident app's environment, which may be stale.
    if unsafe { CreateEnvironmentBlock(&mut raw, token, 0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let block = EnvironmentBlock(raw);
    let mut next = block.0.cast::<u16>();
    let mut locations = SearchLocations::default();
    // The Win32 block is a sequence of NUL-terminated UTF-16 entries, followed by a second NUL.
    unsafe {
        while *next != 0 {
            let mut length = 0;
            while *next.add(length) != 0 {
                length += 1;
            }
            let entry = slice::from_raw_parts(next, length);
            if let Some(separator) = entry.iter().position(|&unit| unit == u16::from(b'=')) {
                let key = String::from_utf16_lossy(&entry[..separator]).to_ascii_uppercase();
                let value = || OsString::from_wide(&entry[separator + 1..]);
                match key.as_str() {
                    "LOCALAPPDATA" => locations.local_app_data = Some(PathBuf::from(value())),
                    "PROGRAMFILES" => locations.program_files = Some(PathBuf::from(value())),
                    "USERPROFILE" => locations.profile = Some(PathBuf::from(value())),
                    "PATH" => locations.path = Some(value()),
                    _ => {}
                }
            }
            next = next.add(length + 1);
        }
    }
    Ok(locations)
}

#[cfg(not(windows))]
fn current_environment() -> io::Result<SearchLocations> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "O Órbita usa o Windows Terminal.",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(command: &str) -> DispatchRequest {
        DispatchRequest {
            id: 17,
            title: String::from("Abrir \"Docs\"; https://example.com/a?x=1;y=2"),
            command: command.into(),
        }
    }

    fn decode(text: &str) -> String {
        let bytes = STANDARD.decode(text).unwrap();
        let (pairs, remainder) = bytes.as_chunks::<2>();
        assert!(remainder.is_empty());
        let units: Vec<_> = pairs.iter().copied().map(u16::from_le_bytes).collect();
        String::from_utf16(&units).unwrap()
    }

    #[test]
    fn assembles_exactly_one_terminal_command_and_preserves_the_script() {
        let script = "cd 'E:\\Pasta com espaço' && echo \"São Paulo 🚀\";\r\n$env:Path";
        let args = terminal_arguments(
            window_target(&TerminalTarget::Recent).unwrap(),
            Some(Path::new(r"C:\Users\Pastas; e espaços")),
            Path::new(r"C:\Program Files\Power;Shell\7\pwsh.exe"),
            &request(script),
        );
        assert_eq!(
            args[..5],
            ["-w", "last", "new-tab", "--reloadEnvironment", "-d"]
        );
        assert_eq!(args[5], r"C:\Users\Pastas\; e espaços");
        assert_eq!(
            args[6..9],
            [
                "--title",
                "Órbita · Abrir \"Docs\"· https://example.com/a?x=1·y=2",
                "--useApplicationTitle"
            ]
        );
        assert_eq!(args[9], r"C:\Program Files\Power\;Shell\7\pwsh.exe");
        assert_eq!(args[10..13], ["-NoLogo", "-NoExit", "-EncodedCommand"]);
        assert_eq!(args.len(), 14);
        assert_eq!(decode(args[13].to_str().unwrap()), script);
    }

    #[test]
    fn rejects_special_or_ambiguous_window_names() {
        for name in [
            "",
            "0",
            "last",
            "Last",
            "new",
            "-1",
            "_quake",
            "janela;new-tab",
        ] {
            assert!(
                window_target(&TerminalTarget::Named(name.into())).is_err(),
                "{name}"
            );
        }
        let name = TerminalTarget::Named("Orbita-teste_2".into());
        assert_eq!(window_target(&name).unwrap(), "Orbita-teste_2");
    }

    #[test]
    fn validation_happens_before_dependency_discovery_and_respects_utf16_limit() {
        let dispatch = TerminalDispatcher::new(TerminalTarget::Recent);
        for invalid in ["\n".into(), "🚀".repeat(crate::catalog::MAX_COMMAND_UNITS)] {
            assert!(matches!(
                dispatch.dispatch(&request(&invalid)),
                Err(DispatchError::Failed(_))
            ));
        }
        let max = "🚀".repeat(crate::catalog::MAX_COMMAND_UNITS / 2);
        let args = terminal_arguments("last", None, Path::new("pwsh.exe"), &request(&max));
        let units: usize = args
            .iter()
            .map(|arg| arg.to_string_lossy().encode_utf16().count() + 3)
            .sum();
        assert!(units < 32_767);
        assert_eq!(decode(args.last().unwrap().to_str().unwrap()), max);
    }

    #[test]
    fn searches_absolute_paths_and_recovers_after_dependencies_are_installed() {
        let directory = tempfile::tempdir().unwrap();
        let aliases = directory.path().join("Microsoft/WindowsApps");
        std::fs::create_dir_all(&aliases).unwrap();
        let locations = SearchLocations {
            local_app_data: Some(directory.path().into()),
            path: Some(std::env::join_paths([Path::new("."), directory.path()]).unwrap()),
            ..SearchLocations::default()
        };

        assert!(matches!(
            locations.find_terminal(None),
            Err(DispatchError::MissingDependency {
                executable: TERMINAL_EXE,
                ..
            })
        ));
        assert!(matches!(
            locations.find_powershell(),
            Err(DispatchError::MissingDependency {
                executable: POWERSHELL_EXE,
                ..
            })
        ));

        let terminal = aliases.join(TERMINAL_EXE);
        let powershell = directory.path().join(POWERSHELL_EXE);
        std::fs::write(&terminal, []).unwrap();
        std::fs::write(&powershell, []).unwrap();
        assert_eq!(locations.find_terminal(None).unwrap(), terminal);
        assert_eq!(locations.find_powershell().unwrap(), powershell);
    }

    #[test]
    fn an_explicit_terminal_installation_is_resolved_on_each_request() {
        let directory = tempfile::tempdir().unwrap();
        let terminal = directory.path().join("WindowsTerminal.EXE");
        let locations = SearchLocations::default();
        std::fs::write(&terminal, []).unwrap();
        assert_eq!(locations.find_terminal(Some(&terminal)).unwrap(), terminal);
        std::fs::remove_file(&terminal).unwrap();
        assert!(matches!(
            locations.find_terminal(Some(&terminal)),
            Err(DispatchError::MissingDependency {
                executable: TERMINAL_EXE,
                ..
            })
        ));
    }

    #[cfg(windows)]
    #[test]
    fn powershell_interprets_the_encoded_command() {
        use std::os::windows::process::CommandExt;

        let powershell = current_environment()
            .unwrap()
            .find_powershell()
            .expect("PowerShell 7 é necessário para verificar a execução.");
        let output = Command::new(powershell)
            .creation_flags(0x08000000)
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-EncodedCommand",
                &encoded_command(
                    "$ErrorActionPreference = 'Stop'; [Console]::OutputEncoding = [Text.Encoding]::UTF8\r\nWrite-Output 'Ação; \"🚀\"' && Write-Output 'OK'",
                ),
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8(output.stdout).unwrap();
        assert_eq!(text.lines().collect::<Vec<_>>(), ["Ação; \"🚀\"", "OK"]);
    }
}
