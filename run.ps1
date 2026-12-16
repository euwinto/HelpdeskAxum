param(
    [ValidateSet('run','build','check','test','test-db','fmt','clippy','db-check','migrate','migrate-ts','migrate-knowledge','migrate-tickets')]
    [string]$Action = 'run',
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$CargoArgs
)
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $localCargo = Join-Path $PSScriptRoot '.tools/cargo/bin/cargo.exe'
    if (Test-Path -LiteralPath $localCargo) {
        $env:CARGO_HOME = Join-Path $PSScriptRoot '.tools/cargo'
        $env:RUSTUP_HOME = Join-Path $PSScriptRoot '.tools/rustup'
        $env:PATH = (Join-Path $PSScriptRoot '.tools/cargo/bin') + ';' + $env:PATH
        $compiler = Join-Path $PSScriptRoot '.tools/w64devkit/bin'
        if (Test-Path -LiteralPath $compiler) {
            $env:PATH = $compiler + ';' + $env:PATH
            $env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-gnu'
            if ($env:RUSTFLAGS -notmatch 'link-self-contained') {
                $env:RUSTFLAGS = ($env:RUSTFLAGS + ' -C link-self-contained=yes').Trim()
            }
        }
    }
    if ($Action -eq 'migrate-tickets') {
        & cargo run -- --migrate-tickets
    } elseif ($Action -eq 'migrate-knowledge') {
        & cargo run -- --migrate-knowledge
    } elseif ($Action -eq 'migrate-ts') {
        & cargo run -- --migrate-ts
    } elseif ($Action -eq 'test-db') {
        & cargo test --test postgres -- --ignored
    } elseif ($Action -eq 'db-check') {
        & cargo run -- --check-db
    } elseif ($Action -eq 'migrate') {
        & cargo run -- --migrate
    } elseif ($Action -eq 'clippy') {
        & cargo clippy --all-targets -- -D warnings
    } elseif ($Action -eq 'fmt') {
        & cargo $Action -- @CargoArgs
    } else {
        & cargo $Action @CargoArgs
    }
    if ($LASTEXITCODE -ne 0) { throw "cargo $Action gagal (exit $LASTEXITCODE)." }
} finally {
    Pop-Location
}
