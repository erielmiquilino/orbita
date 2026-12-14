#![cfg(windows)]

use orbita_terminal::{
    contracts::{DispatchRequest, Dispatcher, TerminalTarget},
    terminal::TerminalDispatcher,
};
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{self, Command},
    thread,
    time::{Duration, Instant},
};
use tempfile::TempDir;
use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowTextW;

const TEST_NAME: &str = "opens_two_interactive_tabs_in_one_named_window";
const TRANSIENT: &str = "ORBITA_E2E_TERMINAL_TRANSIENT_ONLY";

#[derive(Debug, Deserialize)]
struct TerminalReport {
    pid: u32,
    owner_pid: u32,
    owner_executable: String,
    owner_window: isize,
    session: String,
    input_redirected: bool,
    output_redirected: bool,
    transient_env: Option<String>,
    text: Vec<String>,
}

struct TestWindow {
    scratch: TempDir,
    release: PathBuf,
    tabs_sent: usize,
}

impl TestWindow {
    fn new() -> Self {
        let scratch = tempfile::Builder::new()
            .prefix("orbita-terminal-e2e-")
            .tempdir()
            .unwrap();
        let release = scratch.path().join("release");
        Self {
            scratch,
            release,
            tabs_sent: 0,
        }
    }

    fn path(&self, filename: &str) -> PathBuf {
        self.scratch.path().join(filename)
    }

    fn name(&self) -> String {
        self.scratch
            .path()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned()
    }

    fn launch(
        &mut self,
        dispatcher: &TerminalDispatcher,
        number: usize,
        title: &str,
    ) -> TerminalReport {
        let marker = self.path(&format!("tab{number}.json"));
        let done = self.path(&format!("tab{number}.done"));
        dispatcher
            .dispatch(&DispatchRequest {
                id: number as u64,
                title: format!(r#"Aba {number} "Órbita"; https://example.com/?a=1;b=2"#),
                command: probe_script(&marker, &self.release, &done, title),
            })
            .unwrap();
        self.tabs_sent += 1;
        wait_for("marcador do prompt interativo", || {
            let bytes = fs::read(&marker).ok()?;
            serde_json::from_slice(&bytes).ok()
        })
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        // Each synthetic PowerShell session closes itself. Never close a top-level user window.
        if self.tabs_sent == 0 {
            return;
        }
        let _ = fs::write(&self.release, []);
        let deadline = Instant::now() + Duration::from_secs(4);
        while Instant::now() < deadline {
            if (1..=self.tabs_sent).all(|number| self.path(&format!("tab{number}.done")).is_file())
            {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}

fn ps_string(path: &Path) -> String {
    path.to_string_lossy().replace('\'', "''")
}

fn probe_script(marker: &Path, release: &Path, done: &Path, title: &str) -> String {
    let marker = ps_string(marker);
    let release = ps_string(release);
    let done = ps_string(done);
    format!(
        r#"
$ErrorActionPreference = 'Stop'
Add-Type -Namespace OrbitaE2e -Name Win32 -MemberDefinition @'
[DllImport("kernel32.dll")]
public static extern IntPtr GetConsoleWindow();
[DllImport("user32.dll")]
public static extern IntPtr GetAncestor(IntPtr window, uint flags);
[DllImport("user32.dll")]
public static extern uint GetWindowThreadProcessId(IntPtr window, out uint processId);
'@
$global:orbitaProof = @(
    'Ação; "🚀"' && 'segunda linha'
)
function global:prompt {{
    # Reaching this callback proves -NoExit returned control to the interactive shell.
    $Host.UI.RawUI.WindowTitle = '{title}'
    $console = [OrbitaE2e.Win32]::GetConsoleWindow()
    $owner = [OrbitaE2e.Win32]::GetAncestor($console, 3)
    [uint32]$ownerProcess = 0
    [void][OrbitaE2e.Win32]::GetWindowThreadProcessId($owner, [ref]$ownerProcess)
    $report = @{{
        pid = $PID
        owner_pid = $ownerProcess
        owner_executable = (Get-Process -Id $ownerProcess).ProcessName
        owner_window = $owner.ToInt64()
        session = $env:WT_SESSION
        input_redirected = [Console]::IsInputRedirected
        output_redirected = [Console]::IsOutputRedirected
        transient_env = [Environment]::GetEnvironmentVariable('{TRANSIENT}')
        text = $global:orbitaProof
    }}
    $json = $report | ConvertTo-Json -Compress
    [IO.File]::WriteAllText('{marker}.partial', $json)
    [IO.File]::Move('{marker}.partial', '{marker}')
    $deadline = [DateTime]::UtcNow.AddSeconds(45)
    while (!(Test-Path -LiteralPath '{release}') -and [DateTime]::UtcNow -lt $deadline) {{
        Start-Sleep -Milliseconds 100
    }}
    try {{ [IO.File]::WriteAllText('{done}', '') }} catch {{}}
    exit 0
}}
"#
    )
}

fn wait_for<T>(expected: &str, mut read: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(18);
    loop {
        if let Some(value) = read() {
            return value;
        }
        assert!(
            Instant::now() < deadline,
            "Tempo excedido ao aguardar {expected}."
        );
        thread::sleep(Duration::from_millis(40));
    }
}

fn window_title(owner_window: isize) -> String {
    let mut title = [0_u16; 512];
    // The report identifies the HWND from the isolated test session only.
    let length =
        unsafe { GetWindowTextW(owner_window as _, title.as_mut_ptr(), title.len() as i32) };
    String::from_utf16_lossy(&title[..length as usize])
}

#[test]
#[ignore = "abre duas abas em uma janela nomeada isolada do Windows Terminal real"]
fn opens_two_interactive_tabs_in_one_named_window() {
    if std::env::var_os(TRANSIENT).is_none() {
        let exit = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", TEST_NAME, "--nocapture"])
            .env(TRANSIENT, "somente-no-despachante")
            .status()
            .unwrap();
        assert!(exit.success());
        return;
    }

    let mut window = TestWindow::new();
    let dispatcher = TerminalDispatcher::new(TerminalTarget::Named(window.name()));
    let first_title = format!("{}-primeira", window.name());
    let second_title = format!("{}-segunda", window.name());
    let first = window.launch(&dispatcher, 1, &first_title);
    let second = window.launch(&dispatcher, 2, &second_title);

    for tab in [&first, &second] {
        assert_ne!(tab.pid, process::id(), "{tab:?}");
        assert_ne!(tab.owner_pid, tab.pid, "{tab:?}");
        assert_eq!(
            tab.owner_executable.to_lowercase(),
            "windowsterminal",
            "{tab:?}"
        );
        assert!(!tab.input_redirected && !tab.output_redirected, "{tab:?}");
        assert_eq!(tab.text, ["Ação; \"🚀\"", "segunda linha"], "{tab:?}");
        assert!(tab.transient_env.is_none(), "{tab:?}");
        assert!(!tab.session.is_empty(), "{tab:?}");
    }
    assert_ne!(first.pid, second.pid);
    assert_ne!(first.session, second.session);
    assert_ne!(first.owner_window, 0);
    assert_eq!(first.owner_window, second.owner_window);
    assert_eq!(first.owner_pid, second.owner_pid);
    assert!(!window.path("tab1.done").exists());

    wait_for("seleção da segunda aba e título dinâmico", || {
        let title = window_title(second.owner_window);
        title.contains(&second_title).then_some(())
    });
    println!(
        "HWND {} · PIDs {} e {} · sessões {} e {} · segunda aba selecionada · prompt nos dois comandos · ambiente recarregado",
        first.owner_window, first.pid, second.pid, first.session, second.session,
    );
}
