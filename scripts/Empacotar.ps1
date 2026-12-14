#requires -Version 7.0
[CmdletBinding()]
param([string]$Tag, [string]$Makensis = 'makensis.exe')

$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    $metadata = cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Falha ao ler Cargo.toml.' }
    $package = $metadata.packages | Where-Object name -eq 'orbita-terminal'
    $version = $package.version
    if ($version -notmatch '^\d+\.\d+\.\d+$' -or ($Tag -and $Tag -cne "v$version")) {
        throw "Verifique a tag '$Tag' e a versão '$version' do Cargo.toml."
    }

    $compiler = (Get-Command $Makensis -CommandType Application).Source
    $messages = cargo build --release --locked --message-format=json-render-diagnostics | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Falha ao compilar o Órbita.' }
    $artifacts = $messages | Where-Object package_id -eq $package.id
    $binary = ($artifacts | Where-Object executable).executable
    $logo = Join-Path ($artifacts | Where-Object reason -eq 'build-script-executed').out_dir 'orbita.ico'
    if ((Get-Item -LiteralPath $binary).VersionInfo.ProductVersion -ne $version) {
        throw 'Versão incorreta no executável.'
    }

    $dist = (New-Item -ItemType Directory -Force -Path dist).FullName
    $portable = Join-Path $dist "Orbita-$version-portable.exe"
    $setup = Join-Path $dist "Orbita-$version-setup.exe"
    Copy-Item -LiteralPath $binary -Destination $portable
    & $compiler /V2 /INPUTCHARSET UTF8 "/DVERSION=$version" "/DLOGO=$logo" "/DPORTABLE=$portable" "/DSETUP=$setup" installer\Orbita.nsi
    if ($LASTEXITCODE) { throw 'Falha ao gerar o instalador NSIS.' }
    Get-FileHash -LiteralPath $setup, $portable
    if ($env:GITHUB_OUTPUT) { "versao=$version" >> $env:GITHUB_OUTPUT }
} finally {
    Pop-Location
}
