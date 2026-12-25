$log = "C:\Users\Borey\projects\olink-win\stop-oppo.log"
"=== $(Get-Date) ===" | Set-Content $log
foreach ($svc in @("O+Connect Service", "OplusRemoteService")) {
    (& sc.exe config "$svc" start= disabled 2>&1) | Add-Content $log
    (& sc.exe failure "$svc" reset= 0 actions= "" 2>&1) | Add-Content $log
    (& sc.exe stop "$svc" 2>&1) | Add-Content $log
}
Start-Sleep -Milliseconds 800
foreach ($proc in @("O+Connect.exe","oplus_remote_ui.exe","devicespace.exe","pantaChannelService.exe","oplus_remote_service.exe")) {
    (& taskkill.exe /F /IM $proc 2>&1) | Add-Content $log
}
