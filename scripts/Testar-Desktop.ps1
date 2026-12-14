[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Aplicativo,
    [Parameter(Mandatory)][string]$TerminalPortatil,
    [ValidateRange(1.0, 1.5)][double]$Zoom = 1.0,
    [string]$Evidencia
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class OrbitaDesktopTest
{
    private delegate bool WindowCallback(IntPtr window, IntPtr parameter);

    [DllImport("user32.dll")]
    private static extern bool EnumWindows(WindowCallback callback, IntPtr parameter);
    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetWindowText(IntPtr window, StringBuilder title, int max);
    [StructLayout(LayoutKind.Sequential)]
    private struct Point { public int X; public int Y; }

    [DllImport("user32.dll")]
    private static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extraInfo);
    [DllImport("user32.dll")]
    private static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")]
    private static extern IntPtr WindowFromPoint(Point point);
    [DllImport("user32.dll")]
    private static extern IntPtr GetAncestor(IntPtr window, uint flags);
    [DllImport("user32.dll")]
    private static extern void mouse_event(uint flags, uint x, uint y, uint data, UIntPtr extraInfo);
    [DllImport("user32.dll")]
    private static extern IntPtr SetThreadDpiAwarenessContext(IntPtr dpiContext);
    [DllImport("dwmapi.dll")]
    private static extern int DwmGetWindowAttribute(IntPtr window, uint attribute, out uint value, uint size);

    [DllImport("user32.dll")]
    public static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")]
    public static extern bool ShowWindowAsync(IntPtr window, int command);
    [DllImport("user32.dll")]
    public static extern bool IsWindow(IntPtr window);
    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")]
    public static extern uint GetDpiForWindow(IntPtr window);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool PostMessage(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool RegisterHotKey(IntPtr window, int id, uint modifiers, uint key);
    [DllImport("user32.dll")]
    public static extern bool UnregisterHotKey(IntPtr window, int id);

    public static IntPtr[] Windows(uint process, string titlePrefix)
    {
        var windows = new List<IntPtr>();
        EnumWindows((window, parameter) => {
            uint owner;
            GetWindowThreadProcessId(window, out owner);
            if (owner != process) return true;
            var title = new StringBuilder(256);
            GetWindowText(window, title, title.Capacity);
            if (title.ToString().StartsWith(titlePrefix, StringComparison.Ordinal))
                windows.Add(window);
            return true;
        }, IntPtr.Zero);
        return windows.ToArray();
    }

    public static bool Presented(IntPtr window)
    {
        uint cloaked;
        return IsWindowVisible(window)
            && DwmGetWindowAttribute(window, 14, out cloaked, 4) == 0 && cloaked == 0;
    }

    public static bool Click(IntPtr window, int x, int y)
    {
        var priorDpi = SetThreadDpiAwarenessContext(new IntPtr(-4));
        try
        {
            var target = GetAncestor(WindowFromPoint(new Point { X = x, Y = y }), 2);
            if (window != target || window != GetForegroundWindow() || !SetCursorPos(x, y))
                return false;
            mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero);
            mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero);
            return true;
        }
        finally
        {
            if (priorDpi != IntPtr.Zero) SetThreadDpiAwarenessContext(priorDpi);
        }
    }

    public static void Toggle()
    {
        byte[] chord = { 0xA2, 0xA4, 0xA0, 0x79 };
        foreach (byte key in chord) keybd_event(key, 0, 0, UIntPtr.Zero);
        for (int i = chord.Length - 1; i >= 0; --i)
            keybd_event(chord[i], 0, 2, UIntPtr.Zero);
    }
}
'@

function Wait-Check([scriptblock]$Check, [string]$Message, [int]$Milliseconds = 8000) {
    $deadline = [Diagnostics.Stopwatch]::StartNew()
    do {
        if (& $Check) { return }
        Start-Sleep -Milliseconds 40
    } while ($deadline.ElapsedMilliseconds -lt $Milliseconds)
    throw $Message
}

function Find-OrbitaWindow([int]$ProcessId) {
    $handles = @([OrbitaDesktopTest]::Windows($ProcessId, [string][char]0xD3 + 'rbita'))
    if ($handles.Count -ne 1) { return [IntPtr]::Zero }
    return $handles[0]
}

function Find-Button([IntPtr]$Window, [string]$Name) {
    $root = [Windows.Automation.AutomationElement]::FromHandle($Window)
    $condition = New-Object Windows.Automation.PropertyCondition (
        [Windows.Automation.AutomationElement]::ControlTypeProperty,
        [Windows.Automation.ControlType]::Button
    )
    foreach ($item in $root.FindAll([Windows.Automation.TreeScope]::Descendants, $condition)) {
        if ($item.Current.Name -eq $Name -or $item.Current.Name -like "$Name *") { return $item }
    }
    return $null
}

function Invoke-RunButton([IntPtr]$Window, [switch]$Accessible) {
    Wait-Check { $null -ne (Find-Button $Window 'Executar') } 'Botao Executar indisponivel na arvore de acessibilidade.'
    $button = Find-Button $Window 'Executar'
    if ($Accessible) {
        $button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
        return
    }
    $bounds = $button.Current.BoundingRectangle
    if ($bounds.IsEmpty) { throw 'O botao Executar nao tem uma area clicavel.' }
    $centerX = [int]($bounds.X + $bounds.Width / 2)
    $centerY = [int]($bounds.Y + $bounds.Height / 2)
    if (![OrbitaDesktopTest]::Click($Window, $centerX, $centerY)) {
        throw 'O botao Executar nao estava acessivel na janela de teste em primeiro plano.'
    }
}

function Assert-TerminalTab([IntPtr]$Window, [string]$Label, [bool]$Selected) {
    Wait-Check {
        $root = [Windows.Automation.AutomationElement]::FromHandle($Window)
        $condition = New-Object Windows.Automation.PropertyCondition (
            [Windows.Automation.AutomationElement]::ControlTypeProperty,
            [Windows.Automation.ControlType]::TabItem
        )
        foreach ($tab in $root.FindAll([Windows.Automation.TreeScope]::Descendants, $condition)) {
            if ($tab.Current.Name -notlike "*$Label*") { continue }
            $pattern = $null
            if ($tab.TryGetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern, [ref]$pattern)) {
                return $pattern.Current.IsSelected -eq $Selected
            }
        }
        return $false
    } "Aba '$Label' com selecao esperada ($Selected) nao foi encontrada."
}

function Start-Orbita([string]$Executable, [string]$Catalog, [string]$Terminal, [switch]$Mostrar) {
    $start = New-Object Diagnostics.ProcessStartInfo $Executable
    $start.UseShellExecute = $false
    $start.EnvironmentVariables['ORBITA_DATA_DIR'] = $Catalog
    $start.EnvironmentVariables['ORBITA_QA_WT_EXE'] = $Terminal
    $start.EnvironmentVariables['ORBITA_QA_ZOOM'] = $Zoom.ToString([Globalization.CultureInfo]::InvariantCulture)
    if ($Mostrar) { $start.Arguments = '--mostrar' }
    return [Diagnostics.Process]::Start($start)
}

function Get-MarkerPath([string]$Name) {
    Join-Path $testData ($Name + '.json')
}

function Read-Proof([string]$Slot) {
    $marker = Get-MarkerPath $Slot
    Wait-Check { Test-Path -LiteralPath $marker -PathType Leaf } "Nenhum marcador para a execucao $Slot."
    return Get-Content -LiteralPath $marker -Raw -Encoding UTF8 | ConvertFrom-Json
}

$exe = (Resolve-Path -LiteralPath $Aplicativo).ProviderPath
$terminal = (Resolve-Path -LiteralPath $TerminalPortatil).ProviderPath
$portableDir = Split-Path -Parent $terminal
$portableImage = Join-Path $portableDir 'WindowsTerminal.exe'
if (!(Test-Path -LiteralPath $portableImage -PathType Leaf) -or
    !(Test-Path -LiteralPath (Join-Path $portableDir '.portable') -PathType Leaf)) {
    throw 'Informe o wt.exe de uma copia portatil do Windows Terminal com a marca .portable.'
}
$before = @(Get-Process WindowsTerminal -ErrorAction SilentlyContinue)
$runningPortable = @($before | Where-Object { $_.Path -eq $portableImage })
if ($runningPortable.Count -ne 0) { throw 'Feche as janelas da copia portatil de teste para comecar sem terminais.' }

$testData = Join-Path ([IO.Path]::GetTempPath()) ('orbita-desktop-' + [guid]::NewGuid().ToString('N'))
[void](New-Item -ItemType Directory -Path $testData)
$probe = @'
$ErrorActionPreference = 'Stop'
Add-Type -Namespace OrbitaQa -Name HostWindow -MemberDefinition '[DllImport("kernel32.dll")] public static extern IntPtr GetConsoleWindow(); [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr console, uint flags); [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr handle, out uint pid);'
$folder = '__DADOS__'
$first = Join-Path $folder 'A.json'
$slot = if (Test-Path -LiteralPath $first) { 'B' } else { 'A' }
$host.UI.RawUI.WindowTitle = "Orbita QA $slot"
$console = [OrbitaQa.HostWindow]::GetConsoleWindow()
$root = [OrbitaQa.HostWindow]::GetAncestor($console, 3)
[uint32]$owner = 0
[void][OrbitaQa.HostWindow]::GetWindowThreadProcessId($root, [ref]$owner)
$firstLine = 'A' + [char]0xE7 + [char]0xE3 + 'o; "' + [char]::ConvertFromUtf32(0x1F680) + '"'
$lines = @($firstLine && 'segunda linha')
Write-Host ($lines -join [Environment]::NewLine)
$proof = [pscustomobject]@{
    process = $PID
    window = $root.ToInt64()
    ownerProcess = $owner
    ownerImage = (Get-Process -Id $owner).Path
    terminalSession = $env:WT_SESSION
    inputRedirected = [Console]::IsInputRedirected
    outputRedirected = [Console]::IsOutputRedirected
    powershell = $PSVersionTable.PSVersion.ToString()
    output = $lines
}
$global:OrbitaQaMarker = Join-Path $folder "$slot.json"
$global:OrbitaQaProof = $proof
function global:prompt {
    if ($global:OrbitaQaProof) {
        $global:OrbitaQaProof | Add-Member -NotePropertyName promptReached -NotePropertyValue $true
        $staging = $global:OrbitaQaMarker + '.pending'
        [IO.File]::WriteAllText($staging, ($global:OrbitaQaProof | ConvertTo-Json -Compress))
        [IO.File]::Move($staging, $global:OrbitaQaMarker)
        $global:OrbitaQaProof = $null
    }
    "PS $($executionContext.SessionState.Path.CurrentLocation)> "
}
'@.Replace('__DADOS__', $testData.Replace("'", "''"))

$fixture = @{
    version = 1
    next_id = 2
    entries = @(@{id=1; title='Comprovar o Windows Terminal'; command=$probe})
} | ConvertTo-Json -Depth 5
[IO.File]::WriteAllText((Join-Path $testData 'comandos.json'), $fixture, (New-Object Text.UTF8Encoding $false))

$available = [OrbitaDesktopTest]::RegisterHotKey([IntPtr]::Zero, 1913, 0x4007, 0x79)
if (!$available) { throw 'Ctrl+Alt+Shift+F10 precisa estar livre no inicio deste ensaio.' }
[void][OrbitaDesktopTest]::UnregisterHotKey([IntPtr]::Zero, 1913)

$app = $secondStart = $fallbackApp = $fallbackReopen = $invalidApp = $null
try {
    $app = Start-Orbita $exe $testData $terminal
    $hiddenCheck = [Diagnostics.Stopwatch]::StartNew()
    do {
        if ($app.HasExited) { throw "Orbita encerrou no inicio ($($app.ExitCode))." }
        foreach ($window in [OrbitaDesktopTest]::Windows($app.Id, [string][char]0xD3 + 'rbita')) {
            if ([OrbitaDesktopTest]::Presented($window)) { throw 'Uma janela do app apareceu antes do pedido de abertura.' }
        }
        Start-Sleep -Milliseconds 8
    } while ($hiddenCheck.ElapsedMilliseconds -lt 1400)
    $appWindow = Find-OrbitaWindow $app.Id
    if ($appWindow -eq [IntPtr]::Zero) { throw 'A janela oculta do Orbita nao foi criada.' }

    $app.Refresh()
    $idleStart = $app.TotalProcessorTime.TotalMilliseconds
    Start-Sleep -Milliseconds 1250
    $app.Refresh()
    $idleCpuMs = [Math]::Round($app.TotalProcessorTime.TotalMilliseconds - $idleStart, 1)
    $privateMiB = [Math]::Round($app.PrivateMemorySize64 / 1MB, 1)

    $openTime = [Diagnostics.Stopwatch]::StartNew()
    [OrbitaDesktopTest]::Toggle()
    Wait-Check { [OrbitaDesktopTest]::Presented($appWindow) -and [OrbitaDesktopTest]::GetForegroundWindow() -eq $appWindow } 'O atalho global nao mostrou e focou o Orbita.'
    $wakeMs = $openTime.ElapsedMilliseconds
    [OrbitaDesktopTest]::Toggle()
    Wait-Check { ![OrbitaDesktopTest]::Presented($appWindow) } 'O atalho global nao recolheu o Orbita.'

    $secondStart = Start-Orbita $exe $testData $terminal
    Wait-Check { [OrbitaDesktopTest]::Presented($appWindow) } 'A segunda execucao nao mostrou a primeira instancia.'
    Wait-Check { $secondStart.HasExited } 'A segunda instancia nao encerrou.'
    if ($secondStart.ExitCode -ne 0) { throw "A segunda instancia saiu com erro: $($secondStart.ExitCode)" }
    [void][OrbitaDesktopTest]::PostMessage($appWindow, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
    Wait-Check { ![OrbitaDesktopTest]::Presented($appWindow) -and !$app.HasExited } 'Fechar a janela deveria recolher o Orbita.'

    [OrbitaDesktopTest]::Toggle()
    Wait-Check { [OrbitaDesktopTest]::Presented($appWindow) } 'O Orbita nao reapareceu apos fechar.'
    [void][OrbitaDesktopTest]::PostMessage($appWindow, 0x112, [IntPtr]::new(0xF020), [IntPtr]::Zero)
    Wait-Check { ![OrbitaDesktopTest]::IsWindowVisible($appWindow) -and !$app.HasExited } 'Minimizar pelo Windows deveria recolher o Orbita na bandeja.'
    [OrbitaDesktopTest]::Toggle()
    Wait-Check { [OrbitaDesktopTest]::Presented($appWindow) -and [OrbitaDesktopTest]::GetForegroundWindow() -eq $appWindow } 'O Orbita nao reapareceu apos minimizar.'

    [void][OrbitaDesktopTest]::ShowWindowAsync($appWindow, 6)
    Wait-Check { ![OrbitaDesktopTest]::IsWindowVisible($appWindow) -and !$app.HasExited } 'Uma minimizacao nativa direta deveria recolher o Orbita na bandeja.'
    [OrbitaDesktopTest]::Toggle()
    Wait-Check { [OrbitaDesktopTest]::Presented($appWindow) -and [OrbitaDesktopTest]::GetForegroundWindow() -eq $appWindow } 'O Orbita nao reapareceu apos a minimizacao direta.'

    Invoke-RunButton $appWindow
    Wait-Check { ![OrbitaDesktopTest]::IsWindowVisible($appWindow) -and !$app.HasExited } 'Executar deve recolher o Orbita na primeira abertura do terminal.'
    $first = Read-Proof 'A'
    $wtWindow = [IntPtr]::new([long]$first.window)
    if ($first.ownerImage -ne $portableImage -or $wtWindow -eq [IntPtr]::Zero) {
        throw 'A primeira solicitacao deveria abrir uma janela na copia isolada.'
    }
    Wait-Check { [OrbitaDesktopTest]::Presented($wtWindow) } 'O primeiro disparo nao deixou visivel a janela do terminal.'
    Assert-TerminalTab $wtWindow 'Orbita QA A' $true

    [OrbitaDesktopTest]::Toggle()
    Wait-Check { [OrbitaDesktopTest]::Presented($appWindow) } 'O atalho global nao mostrou o catalogo para a segunda execucao.'
    # The first dispatch adds a status row. Wait for the new hit targets to be rendered.
    Wait-Check {
        $root = [Windows.Automation.AutomationElement]::FromHandle($appWindow)
        foreach ($element in $root.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)) {
            if ($element.Current.Name -like 'Solicita* enviada ao Windows Terminal*') { return $true }
        }
        return $false
    } 'O retorno do primeiro despacho nao foi renderizado ao reabrir o catalogo.'
    Invoke-RunButton $appWindow -Accessible
    Wait-Check { ![OrbitaDesktopTest]::IsWindowVisible($appWindow) -and !$app.HasExited } 'Executar deve recolher o Orbita quando o terminal ja esta aberto.'
    $second = Read-Proof 'B'
    if ($second.ownerImage -ne $portableImage -or $second.window -ne $first.window -or
        $first.process -eq $second.process -or !$first.terminalSession -or !$second.terminalSession -or
        $first.terminalSession -eq $second.terminalSession) {
        throw 'A segunda solicitacao deve criar outra sessao na mesma janela.'
    }
    Wait-Check { [OrbitaDesktopTest]::Presented($wtWindow) } 'A segunda execucao nao deixou visivel a janela do terminal.'
    Assert-TerminalTab $wtWindow 'Orbita QA A' $false
    Assert-TerminalTab $wtWindow 'Orbita QA B' $true
    foreach ($marker in $first, $second) {
        if (!$marker.promptReached -or $marker.inputRedirected -or $marker.outputRedirected -or
            $marker.output.Count -ne 2 -or $marker.output[0] -notlike '*; "*"' -or
            $marker.output[1] -ne 'segunda linha') {
            throw 'O comando nao preservou a saida ou a entrada interativa.'
        }
    }
    $retained = @($before | Where-Object { Get-Process -Id $_.Id -ErrorAction SilentlyContinue })
    if ($retained.Count -ne $before.Count) { throw 'Um Terminal que ja existia foi encerrado durante a prova.' }
    $fallbackData = Join-Path $testData 'conflito'
    [void](New-Item -ItemType Directory -Path $fallbackData)
    Copy-Item -LiteralPath (Join-Path $testData 'comandos.json') -Destination (Join-Path $fallbackData 'comandos.json')
    $missingTerminal = Join-Path $testData 'wt-absent.exe'
    $fallbackApp = Start-Orbita $exe $fallbackData $missingTerminal -Mostrar
    Wait-Check {
        $window = Find-OrbitaWindow $fallbackApp.Id
        return ($window -ne [IntPtr]::Zero -and [OrbitaDesktopTest]::Presented($window))
    } 'A interface do Orbita deve continuar acessivel com o atalho ocupado.'
    Wait-Check {
        $window = Find-OrbitaWindow $fallbackApp.Id
        $root = [Windows.Automation.AutomationElement]::FromHandle($window)
        foreach ($element in $root.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)) {
            if ($element.Current.Name -like 'Atalho global indispon*') { return $true }
        }
        return $false
    } 'O Orbita nao exibiu o aviso sobre o atalho ocupado.'
    $fallbackWindow = Find-OrbitaWindow $fallbackApp.Id
    $run = Find-Button $fallbackWindow 'Executar'
    $run.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
    Wait-Check {
        ![OrbitaDesktopTest]::IsWindowVisible($fallbackWindow) -and !$fallbackApp.HasExited
    } 'Executar com dependencias ausentes tambem deve recolher o Orbita.'
    $fallbackReopen = Start-Orbita $exe $fallbackData $missingTerminal
    Wait-Check { [OrbitaDesktopTest]::Presented($fallbackWindow) } 'O Orbita nao reabriu apos a falha de despacho.'
    Wait-Check {
        $root = [Windows.Automation.AutomationElement]::FromHandle($fallbackWindow)
        foreach ($element in $root.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)) {
            if ($element.Current.Name -like 'wt.exe n* encontrado*') { return $true }
        }
        return $false
    } 'O aviso de falha deve aparecer quando o catalogo for reaberto.'

    $invalidData = Join-Path $testData 'invalido'
    [void](New-Item -ItemType Directory -Path $invalidData)
    $invalidFile = Join-Path $invalidData 'comandos.json'
    $invalidBody = '{ invalido'
    [IO.File]::WriteAllText($invalidFile, $invalidBody)
    $invalidApp = Start-Orbita $exe $invalidData $terminal
    Wait-Check {
        $window = Find-OrbitaWindow $invalidApp.Id
        return ($window -ne [IntPtr]::Zero -and [OrbitaDesktopTest]::Presented($window))
    } 'O catalogo invalido deveria abrir um erro visivel mesmo com a inicializacao oculta.'
    $errorWindow = Find-OrbitaWindow $invalidApp.Id
    Wait-Check {
        $dialog = [Windows.Automation.AutomationElement]::FromHandle($errorWindow)
        foreach ($element in $dialog.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)) {
            if ($element.Current.Name -like '*comandos.json*') { return $true }
        }
        return $false
    } 'O erro visivel deveria identificar o caminho do catalogo.'
    if ([IO.File]::ReadAllText($invalidFile) -ne $invalidBody) { throw 'O catalogo invalido foi sobrescrito.' }
    [void][OrbitaDesktopTest]::PostMessage($errorWindow, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
    Wait-Check { $invalidApp.HasExited } 'O processo deveria encerrar depois de dispensar o erro de inicializacao.'

    $report = [pscustomobject]@{
        windowsBuild = [Environment]::OSVersion.Version.ToString()
        windowsTerminal = (Get-Item -LiteralPath $portableImage).VersionInfo.ProductVersion
        windowsTerminalDistribution = 'portable'
        powershell = $first.powershell
        desktopDpi = [OrbitaDesktopTest]::GetDpiForWindow($appWindow)
        appZoom = $Zoom
        effectiveScalePercent = [Math]::Round([OrbitaDesktopTest]::GetDpiForWindow($appWindow) / 96 * $Zoom * 100)
        sentBy = 'Clique nativo e ativacao pela arvore de acessibilidade no botao Executar'
        initialPortableWindows = 0
        sameWindow = $true
        separateSessions = $true
        priorTabRetained = $true
        newTabSelected = $true
        inputOutputConnected = $true
        interactivePromptsReached = $true
        idleCpuMillisecondsOver1250ms = $idleCpuMs
        hiddenPrivateMiB = $privateMiB
        revealMilliseconds = $wakeMs
        startupVisibleSamples = 0
        minimizeToTray = $true
        dispatchToTray = $true
        failedDispatchToTray = $true
        occupiedShortcutFallback = $true
        startupErrorPreservesCatalog = $true
        existingTerminalProcessesPreserved = $retained.Count
    }
    $json = $report | ConvertTo-Json
    if ($Evidencia) { [IO.File]::WriteAllText($Evidencia, $json, (New-Object Text.UTF8Encoding $false)) }
    $json
} finally {
    foreach ($process in $app, $secondStart, $fallbackApp, $fallbackReopen, $invalidApp) {
        if ($process -and !$process.HasExited) { Stop-Process -Id $process.Id -ErrorAction SilentlyContinue }
    }
    Get-Process WindowsTerminal -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -eq $portableImage -and $_.Id -notin $before.Id } |
        ForEach-Object { Stop-Process -Id $_.Id -ErrorAction SilentlyContinue }

    # Keep the generated catalog and markers for diagnosis.
    Write-Host "Dados de teste: $testData"
}
