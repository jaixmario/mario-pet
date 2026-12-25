$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root
cargo build --release
cargo build --release --manifest-path "$root\installer\Cargo.toml"
$setup = Join-Path $root "installer\target\release\mario-setup.exe"
Get-Item $setup | Select-Object Name, Length, FullName
