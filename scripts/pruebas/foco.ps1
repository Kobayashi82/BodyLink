# Pone delante la ventana de un proceso y dice si lo ha conseguido: foco.ps1 <nombre del proceso>
param([string]$nombre)
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class F {
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h, out int p);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte sc, uint f, UIntPtr e);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
}
"@
$p = Get-Process $nombre -ErrorAction Stop | ? MainWindowHandle -ne 0 | select -First 1
$h = $p.MainWindowHandle
if ([F]::IsIconic($h)) { [F]::ShowWindow($h, 9) | Out-Null }
# Windows solo deja cambiar el foco a quien acaba de usar el teclado: una pulsación de Alt lo permite.
[F]::keybd_event(0x12, 0, 0, [UIntPtr]::Zero); [F]::keybd_event(0x12, 0, 2, [UIntPtr]::Zero)
[F]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 400
$q = 0; [F]::GetWindowThreadProcessId([F]::GetForegroundWindow(), [ref]$q) | Out-Null
if ($q -eq $p.Id) { "foco: $nombre" } else { "foco: NO (delante está $((Get-Process -Id $q).Name))"; exit 1 }
