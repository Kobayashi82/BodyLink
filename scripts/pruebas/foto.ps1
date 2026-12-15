param([string]$out, [int]$ancho = 1600)
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
$g = [System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($b.Left, $b.Top, 0, 0, $bmp.Size)
$s = New-Object System.Drawing.Bitmap $bmp, $ancho, ([int]($b.Height * $ancho / $b.Width))
$s.Save($out, [System.Drawing.Imaging.ImageFormat]::Jpeg)
