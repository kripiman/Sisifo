# Tareas programadas de radar para el usuario actual, sin permisos de administrador.
# Equivale a contrib/systemd: busqueda diaria a las 08:00 y, con -Servidor, `radar serve` al iniciar sesion.
#
#   powershell -ExecutionPolicy Bypass -File tareas.ps1 [-Servidor] [-Radar C:\ruta\radar.exe]
#   powershell -ExecutionPolicy Bypass -File tareas.ps1 -Quitar
#
# Las rutas relativas de .env se resuelven dentro de %APPDATA%\radar-empleo.
param(
    [string]$Radar,
    [switch]$Servidor,
    [switch]$Quitar
)

$ErrorActionPreference = 'Stop'
$TareaDiaria = 'radar-empleo diaria'
$TareaServidor = 'radar-empleo servidor'

function Quitar-Tarea([string]$Nombre) {
    if (Get-ScheduledTask -TaskName $Nombre -ErrorAction SilentlyContinue) {
        Stop-ScheduledTask -TaskName $Nombre
        Unregister-ScheduledTask -TaskName $Nombre -Confirm:$false
        Write-Output "Tarea quitada: $Nombre"
    }
}

if ($Quitar) {
    Quitar-Tarea $TareaDiaria
    Quitar-Tarea $TareaServidor
    return
}

if (-not $Radar) {
    $junto = Join-Path $PSScriptRoot 'radar.exe'
    if (Test-Path -LiteralPath $junto) {
        $Radar = $junto
    } else {
        $enPath = Get-Command radar.exe -ErrorAction SilentlyContinue
        if (-not $enPath) { throw 'No se encuentra radar.exe; indica su ruta con -Radar.' }
        $Radar = $enPath.Source
    }
}
$Radar = (Resolve-Path -LiteralPath $Radar).ProviderPath

$carpeta = Join-Path $env:APPDATA 'radar-empleo'
if (-not (Test-Path -LiteralPath (Join-Path $carpeta '.env'))) {
    throw "Falta $carpeta\.env; copia ahi .env.example y completalo."
}

$usuario = [System.Security.Principal.WindowsIdentity]::GetCurrent().Name
$principal = New-ScheduledTaskPrincipal -UserId $usuario -LogonType Interactive -RunLevel Limited

# conhost --headless evita que cada corrida abra una ventana de consola.
function Accion([string]$Argumentos) {
    New-ScheduledTaskAction -Execute "$env:SystemRoot\System32\conhost.exe" `
        -Argument "--headless `"$Radar`" $Argumentos" -WorkingDirectory $carpeta
}

# Las acciones corren en orden y una que falla no detiene a la siguiente.
$acciones = @(
    (Accion 'respaldar'),
    (Accion 'run --notify --origin timer'),
    (Accion 'recordar')
)
$diario = New-ScheduledTaskTrigger -Daily -At '08:00' -RandomDelay (New-TimeSpan -Minutes 10)
$ajustes = New-ScheduledTaskSettingsSet -StartWhenAvailable -AllowStartIfOnBatteries `
    -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew -ExecutionTimeLimit (New-TimeSpan -Hours 2)
Register-ScheduledTask -TaskName $TareaDiaria -Action $acciones -Trigger $diario `
    -Settings $ajustes -Principal $principal -Force | Out-Null
Write-Output "Tarea creada: $TareaDiaria"

if ($Servidor) {
    $sesion = New-ScheduledTaskTrigger -AtLogOn -User $usuario
    $ajustes = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries `
        -MultipleInstances IgnoreNew -ExecutionTimeLimit ([TimeSpan]::Zero) `
        -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1)
    Register-ScheduledTask -TaskName $TareaServidor -Action (Accion 'serve') -Trigger $sesion `
        -Settings $ajustes -Principal $principal -Force | Out-Null
    Start-ScheduledTask -TaskName $TareaServidor
    Write-Output "Tarea creada: $TareaServidor"
}
