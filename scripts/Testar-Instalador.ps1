#requires -Version 7.0
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Versao)

$ErrorActionPreference = 'Stop'
$dist = Join-Path (Split-Path $PSScriptRoot) 'dist'
$setup = Join-Path $dist "Orbita-$Versao-setup.exe"
$portable = Join-Path $dist "Orbita-$Versao-portable.exe"
$folder = Join-Path $env:LOCALAPPDATA 'Programs\Orbita'
$link = Join-Path ([Environment]::GetFolderPath('Programs')) 'Órbita.lnk'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Orbita'
$exe = Join-Path $folder 'Orbita.exe'
$uninstall = Join-Path $folder 'Desinstalar.exe'
if ((Test-Path $folder) -or (Test-Path $link) -or (Test-Path $key)) {
    throw 'Já existe uma instalação. Use um perfil limpo para este ensaio.'
}

$expected = (Get-FileHash -LiteralPath $portable).Hash
$process = Start-Process -FilePath $setup -ArgumentList '/S' -Wait -PassThru -WindowStyle Hidden
if ($process.ExitCode -ne 0) { throw 'O instalador falhou.' }
try {
    if ((Get-FileHash -LiteralPath $exe).Hash -ne $expected) { throw 'Binário diferente do portátil.' }
    if ((Get-ItemProperty -LiteralPath $key).DisplayVersion -ne $Versao) { throw 'Versão instalada incorreta.' }
    $shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
    if ($shortcut.TargetPath -ne $exe -or $shortcut.Arguments -ne '--mostrar') {
        throw 'Atalho inválido no menu Iniciar.'
    }
} finally {
    $process = Start-Process -FilePath $uninstall -ArgumentList '/S' -Wait -PassThru -WindowStyle Hidden
    if ($process.ExitCode -ne 0 -or (Test-Path $exe) -or (Test-Path $key) -or (Test-Path $link)) {
        throw 'Desinstalação incompleta.'
    }
}
Write-Host "Órbita $Versao instalado e desinstalado com sucesso."
