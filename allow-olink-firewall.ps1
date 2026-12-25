$ErrorActionPreference = "SilentlyContinue"
$exe = "C:\Users\Borey\projects\olink-win\src-tauri\target\release\olink.exe"
Remove-NetFirewallRule -DisplayName "Olink (Windows)" -ErrorAction SilentlyContinue
New-NetFirewallRule -DisplayName "Olink (Windows)" -Direction Inbound -Program $exe -Action Allow -Profile Any -Protocol TCP | Out-Null
New-NetFirewallRule -DisplayName "Olink (Windows) UDP" -Direction Inbound -Program $exe -Action Allow -Profile Any -Protocol UDP | Out-Null
