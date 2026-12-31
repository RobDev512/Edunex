$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot

function Invoke-Check {
    param(
        [string]$Name,
        [scriptblock]$Command
    )

    Write-Host "`n====================================" -ForegroundColor Cyan
    Write-Host $Name -ForegroundColor Cyan
    Write-Host "====================================" -ForegroundColor Cyan

    & $Command

    if ($LASTEXITCODE -ne 0) {
        throw "Comprobacion fallida: $Name"
    }

    Write-Host "[OK] $Name" -ForegroundColor Green
}

Push-Location $root

try {
    Invoke-Check "Formato de Rust" {
        cargo fmt --all -- --check
    }

    Push-Location ".\apps\edunex"

    try {
        Invoke-Check "Compilacion de React y TypeScript" {
            npm run build
        }
    }
    finally {
        Pop-Location
    }

    Invoke-Check "Analisis estatico con Clippy" {
        cargo clippy --workspace --all-targets --locked -- -D warnings
    }

    Invoke-Check "Pruebas automatizadas de Rust" {
        cargo test --workspace --locked
    }

    Invoke-Check "Pruebas optimizadas de seguridad y almacenamiento" {
        cargo test -p edunex-core -p edunex-security --locked --release
    }

    Write-Host "`n====================================" -ForegroundColor Green
    Write-Host "TODAS LAS COMPROBACIONES SUPERADAS" -ForegroundColor Green
    Write-Host "====================================" -ForegroundColor Green
}
finally {
    Pop-Location
}
