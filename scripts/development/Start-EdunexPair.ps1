#requires -Version 7.4
$ErrorActionPreference='Stop'
$PSNativeCommandUseErrorActionPreference=$true
Push-Location (Join-Path $PSScriptRoot '../..')
try {
    $exe=Join-Path (Get-Location).Path 'target/debug/edunex.exe'
    if (Get-Process edunex -ErrorAction SilentlyContinue) {throw 'Cierra Edunex antes de iniciar la pareja.'}
    if (Get-NetTCPConnection -LocalPort 1420 -State Listen -ErrorAction SilentlyContinue) {throw 'Cierra el Vite anterior en el puerto 1420.'}
    if (Get-NetTCPConnection -LocalPort 48173 -State Listen -ErrorAction SilentlyContinue) {throw 'El puerto de laboratorio 48173 está ocupado.'}
    foreach ($folder in 'data','student-data'){
        if (!(Test-Path "$env:LOCALAPPDATA/Edunex/development/$folder/installation.json")) {throw "Falta el perfil $folder"}
    }
    cargo build -p edunex --locked
    $vite=Start-Process pwsh -WorkingDirectory (Resolve-Path apps/edunex).Path -ArgumentList '-NoProfile -Command "npm run dev -- --strictPort"' -PassThru
    $ready=$false
    for($i=0;$i -lt 40;$i++){
        if($vite.HasExited){throw 'Vite terminó antes de iniciar'}
        try {
            $page=Invoke-WebRequest 'http://localhost:1420/' -TimeoutSec 2
            if ($page.Content -match '/src/main.tsx') {$ready=$true;break}
        } catch {}
        Start-Sleep -Milliseconds 500
    }
    if(!$ready){throw 'No se encontró la interfaz de desarrollo en 1420'}
    foreach($role in 'teacher','student'){
        Start-Process -FilePath $exe -Environment @{EDUNEX_DEV_PROFILE=$role}
    }
    Write-Host 'Mantén abierta la ventana de Vite durante la prueba.' -ForegroundColor Cyan
} finally {Pop-Location}
