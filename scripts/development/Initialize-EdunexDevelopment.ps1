param([Parameter(Mandatory)][ValidateSet('teacher','student')][string]$Role, [ValidateSet('teacher','student')][string]$Profile = 'teacher')
$ErrorActionPreference = 'Stop'
if ($Role -ne $Profile) { throw 'El rol debe coincidir con el perfil de prueba.' }
$folder = if ($Profile -eq 'student') { 'student-data' } else { 'data' }
$directory = Join-Path $env:LOCALAPPDATA "Edunex/development/$folder"
[void][IO.Directory]::CreateDirectory($directory)
$path = Join-Path $directory 'installation.json'
$json = @{version=1; installationId=[guid]::NewGuid().ToString(); role=$Role} | ConvertTo-Json
$stream = [IO.File]::Open($path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
try { $bytes = [Text.UTF8Encoding]::new($false).GetBytes($json); $stream.Write($bytes,0,$bytes.Length); $stream.Flush($true) } finally { $stream.Dispose() }
Write-Host 'Configuracion de desarrollo creada. No usar en produccion.'
