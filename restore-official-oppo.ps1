$ErrorActionPreference = "SilentlyContinue"
# Stop Olink and restore official OPPO Connect services
Get-Process -Name "olink" | Stop-Process -Force
foreach ($svc in @("O+Connect Service")) {
    Set-Service -Name $svc -StartupType Automatic
    Start-Service -Name $svc
}
$exe = "C:\Program Files\Oppo Connect\O+Connect.exe"
if (Test-Path $exe) { Start-Process $exe }
