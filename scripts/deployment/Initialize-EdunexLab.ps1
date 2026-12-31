#Requires -RunAsAdministrator

[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidateSet("teacher", "student")]
    [string]$Role
)

$ErrorActionPreference = "Stop"

$root = Join-Path (
    [Environment]::GetFolderPath("CommonApplicationData")
) "Edunex-Lab"

if (Test-Path -LiteralPath $root) {
    throw "La instalacion de laboratorio ya existe."
}

$drive = [System.IO.DriveInfo]::new(
    [System.IO.Path]::GetPathRoot($root)
)

if ($drive.DriveFormat -ne "NTFS") {
    throw "La instalacion requiere NTFS."
}

$administrators = [System.Security.Principal.SecurityIdentifier]::new(
    "S-1-5-32-544"
)

$system = [System.Security.Principal.SecurityIdentifier]::new(
    "S-1-5-18"
)

$users = [System.Security.Principal.SecurityIdentifier]::new(
    "S-1-5-32-545"
)

$inheritance = (
    [System.Security.AccessControl.InheritanceFlags]::ContainerInherit -bor
    [System.Security.AccessControl.InheritanceFlags]::ObjectInherit
)

$propagation = [System.Security.AccessControl.PropagationFlags]::None
$allow = [System.Security.AccessControl.AccessControlType]::Allow

$acl = [System.Security.AccessControl.DirectorySecurity]::new()

$acl.SetAccessRuleProtection($true, $false)
$acl.SetOwner($administrators)

foreach ($sid in @($administrators, $system)) {
    $rule = [System.Security.AccessControl.FileSystemAccessRule]::new(
        $sid,
        [System.Security.AccessControl.FileSystemRights]::FullControl,
        $inheritance,
        $propagation,
        $allow
    )

    $acl.AddAccessRule($rule)
}

$readRule = [System.Security.AccessControl.FileSystemAccessRule]::new(
    $users,
    [System.Security.AccessControl.FileSystemRights]::ReadAndExecute,
    $inheritance,
    $propagation,
    $allow
)

$acl.AddAccessRule($readRule)

# Create the directory with its security descriptor.
$directoryInfo = [System.IO.DirectoryInfo]::new($root)

[System.IO.FileSystemAclExtensions]::Create(
    $directoryInfo,
    $acl
)

$configurationDirectory = Join-Path $root "config"

New-Item -ItemType Directory `
    -Path $configurationDirectory | Out-Null

$configuration = [ordered]@{
    version = 1
    installationId = [guid]::NewGuid().ToString()
    role = $Role.ToLowerInvariant()
}

$configurationPath = Join-Path `
    $configurationDirectory "installation.json"

$json = $configuration | ConvertTo-Json

$bytes = [System.Text.UTF8Encoding]::new($false).GetBytes($json)

$stream = [System.IO.File]::Open(
    $configurationPath,
    [System.IO.FileMode]::CreateNew,
    [System.IO.FileAccess]::Write,
    [System.IO.FileShare]::None
)

try {
    $stream.Write($bytes, 0, $bytes.Length)
    $stream.Flush($true)
}
finally {
    $stream.Dispose()
}

Write-Host "`n=== CONFIGURACION ===" -ForegroundColor Cyan

Get-Content -LiteralPath $configurationPath

Write-Host "`n=== PERMISOS NTFS ===" -ForegroundColor Cyan

icacls $root
icacls $configurationPath

Write-Host "`nAPROVISIONAMIENTO DE LABORATORIO COMPLETADO" `
    -ForegroundColor Green