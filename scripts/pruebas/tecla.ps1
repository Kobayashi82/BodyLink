# Pulsa teclas por código de escaneo (los juegos ignoran las virtuales). -t: nombres separados por espacio; -ms: cuánto se mantiene.
param([string]$t, [int]$ms = 80, [int]$entre = 300)
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class K {
  [StructLayout(LayoutKind.Sequential)] struct KI { public ushort vk, scan; public uint flags, time; public IntPtr extra; }
  [StructLayout(LayoutKind.Explicit, Size=40)] struct IN { [FieldOffset(0)] public uint type; [FieldOffset(8)] public KI k; }
  [DllImport("user32.dll")] static extern uint SendInput(uint n, IN[] i, int s);
  public static void Send(ushort sc, bool up, bool ext) { var i = new IN[1]; i[0].type = 1; i[0].k.scan = sc; i[0].k.flags = 8u | (up ? 2u : 0u) | (ext ? 1u : 0u); SendInput(1, i, Marshal.SizeOf(typeof(IN))); }
}
"@
$sc = @{ enter=0x1C; esc=0x01; space=0x39; w=0x11; a=0x1E; s=0x1F; d=0x20; e=0x12; f=0x21; shift=0x2A; up=0xC8; down=0xD0; left=0xCB; right=0xCD; tab=0x0F; bksp=0x0E; ctrl=0x1D }
foreach ($n in $t.Split(' ')) { $c = $sc[$n]; $ext = $c -gt 0xFF; $c = $c -band 0xFF; if ($n -in 'up','down','left','right') { $ext = $true }
  [K]::Send($c, $false, $ext); Start-Sleep -Milliseconds $ms; [K]::Send($c, $true, $ext); Start-Sleep -Milliseconds $entre }
