# Previene que la PC entre en suspensión o apague la pantalla
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class SleepUtil {
    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern uint SetThreadExecutionState(uint esFlags);
}
"@

# ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
$ES_CONTINUOUS_SYSTEM_DISPLAY = [Convert]::ToUInt32("0x80000003", 16)
$ES_CONTINUOUS = [Convert]::ToUInt32("0x80000000", 16)

if ([SleepUtil]::SetThreadExecutionState($ES_CONTINUOUS_SYSTEM_DISPLAY) -eq 0) {
    throw "Windows no pudo activar la solicitud de energía."
}

Write-Host "La PC no se dormirá ni apagará la pantalla. Presiona Ctrl+C para detener."

try {
    while ($true) {
        Start-Sleep -Seconds 60
    }
} finally {
    # Restaurar comportamiento normal
    [void][SleepUtil]::SetThreadExecutionState($ES_CONTINUOUS)
    Write-Host "Comportamiento de energía restaurado."
}