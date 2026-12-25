$ErrorActionPreference = "SilentlyContinue"
# Stop official OPPO Connect UI & services so TCP 10152 is free for Olink
Get-Process -Name "O+Connect","oplus_remote_ui","devicespace","pantaChannelService","oplus_remote_service" | Stop-Process -Force
foreach ($svc in @("O+Connect Service", "OplusRemoteService")) {
    Set-Service -Name $svc -StartupType Manual
    Stop-Service -Name $svc -Force
}
# Ensure no lingering processes remain
Start-Sleep -Milliseconds 800
Get-Process -Name "O+Connect","oplus_remote_ui","devicespace","pantaChannelService","oplus_remote_service" | Stop-Process -Force
