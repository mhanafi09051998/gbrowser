$ErrorActionPreference = "Stop"

Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$assetsDir = Join-Path $root "assets"
if (-not (Test-Path -LiteralPath $assetsDir)) {
  New-Item -ItemType Directory -Path $assetsDir -Force | Out-Null
}

function New-RoundedRectPath {
  param([float]$X, [float]$Y, [float]$W, [float]$H, [float]$R)
  $d = $R * 2
  $path = New-Object System.Drawing.Drawing2D.GraphicsPath
  $path.AddArc($X, $Y, $d, $d, 180, 90)
  $path.AddArc($X + $W - $d, $Y, $d, $d, 270, 90)
  $path.AddArc($X + $W - $d, $Y + $H - $d, $d, $d, 0, 90)
  $path.AddArc($X, $Y + $H - $d, $d, $d, 90, 90)
  $path.CloseFigure()
  return $path
}

function Render-MasterBitmap {
  $size = 1024
  $bmp = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
  $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
  $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
  $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
  $g.Clear([System.Drawing.Color]::Transparent)

  # Rounded squircle background with indigo -> blue -> cyan gradient
  $bgPath = New-RoundedRectPath -X 48 -Y 48 -W 928 -H 928 -R 224
  $gradBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
    (New-Object System.Drawing.PointF(48, 48)),
    (New-Object System.Drawing.PointF(976, 976)),
    [System.Drawing.Color]::FromArgb(255, 30, 58, 138),
    [System.Drawing.Color]::FromArgb(255, 6, 182, 212)
  )
  $blend = New-Object System.Drawing.Drawing2D.ColorBlend(3)
  $blend.Colors = @(
    [System.Drawing.Color]::FromArgb(255, 30, 58, 138),
    [System.Drawing.Color]::FromArgb(255, 37, 99, 235),
    [System.Drawing.Color]::FromArgb(255, 6, 182, 212)
  )
  $blend.Positions = @(0.0, 0.52, 1.0)
  $gradBrush.InterpolationColors = $blend
  $g.FillPath($gradBrush, $bgPath)

  # Inner subtle border highlight
  $borderPath = New-RoundedRectPath -X 64 -Y 64 -W 896 -H 896 -R 208
  $borderPen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(72, 255, 255, 255), 14)
  $g.DrawPath($borderPen, $borderPath)

  # Subtle orbital globe arc
  $state = $g.Save()
  $g.TranslateTransform(512, 512)
  $g.RotateTransform(-24)
  $orbitPen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(62, 255, 255, 255), 24)
  $g.DrawEllipse($orbitPen, -296, -112, 592, 224)
  $g.Restore($state)

  # Crisp geometric G (300-degree arc + horizontal crossbar)
  $gPen = New-Object System.Drawing.Pen([System.Drawing.Color]::White, 96)
  $gPen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
  $gPen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
  $gPen.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
  $g.DrawArc($gPen, 256, 256, 512, 512, 32, 296)
  $g.DrawLine($gPen, 536, 512, 760, 512)
  $g.DrawLine($gPen, 760, 512, 760, 560)

  # Cyan privacy accent dot
  $dotBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 103, 232, 249))
  $g.FillEllipse($dotBrush, 704, 296, 80, 80)

  $dotBrush.Dispose()
  $gPen.Dispose()
  $orbitPen.Dispose()
  $borderPen.Dispose()
  $borderPath.Dispose()
  $gradBrush.Dispose()
  $bgPath.Dispose()
  $g.Dispose()
  return $bmp
}

function Resize-Bitmap {
  param([System.Drawing.Bitmap]$Source, [int]$TargetSize)
  $dst = New-Object System.Drawing.Bitmap($TargetSize, $TargetSize, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
  $g = [System.Drawing.Graphics]::FromImage($dst)
  $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
  $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
  $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
  $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
  $g.Clear([System.Drawing.Color]::Transparent)
  $g.DrawImage($Source, 0, 0, $TargetSize, $TargetSize)
  $g.Dispose()
  return $dst
}

function Convert-BitmapToDibIcoFrame {
  param([System.Drawing.Bitmap]$Bmp)
  $w = $Bmp.Width
  $h = $Bmp.Height
  $andRowBytes = [int]([Math]::Ceiling($w / 32.0) * 4)
  $andSize = $andRowBytes * $h
  $xorSize = $w * $h * 4

  $ms = New-Object System.IO.MemoryStream
  $bw = New-Object System.IO.BinaryWriter($ms)
  # BITMAPINFOHEADER (40 bytes)
  $bw.Write([uint32]40)
  $bw.Write([int32]$w)
  $bw.Write([int32]($h * 2))
  $bw.Write([uint16]1)
  $bw.Write([uint16]32)
  $bw.Write([uint32]0)
  $bw.Write([uint32]($xorSize + $andSize))
  $bw.Write([int32]0)
  $bw.Write([int32]0)
  $bw.Write([uint32]0)
  $bw.Write([uint32]0)

  # Bottom-up BGRA pixels
  for ($y = $h - 1; $y -ge 0; $y--) {
    for ($x = 0; $x -lt $w; $x++) {
      $c = $Bmp.GetPixel($x, $y)
      $bw.Write([byte]$c.B)
      $bw.Write([byte]$c.G)
      $bw.Write([byte]$c.R)
      $bw.Write([byte]$c.A)
    }
  }

  # Bottom-up 1-bit AND mask (transparent pixels have bit=1)
  for ($y = $h - 1; $y -ge 0; $y--) {
    $row = New-Object byte[] $andRowBytes
    for ($x = 0; $x -lt $w; $x++) {
      $c = $Bmp.GetPixel($x, $y)
      if ($c.A -lt 128) {
        $row[[int][Math]::Floor($x / 8)] = $row[[int][Math]::Floor($x / 8)] -bor (1 -shl (7 - ($x % 8)))
      }
    }
    $bw.Write($row)
  }

  $bw.Flush()
  [byte[]]$bytes = $ms.ToArray()
  $bw.Dispose()
  $ms.Dispose()
  return ,$bytes
}

function Convert-BitmapToPngBytes {
  param([System.Drawing.Bitmap]$Bmp)
  $ms = New-Object System.IO.MemoryStream
  $Bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
  [byte[]]$bytes = $ms.ToArray()
  $ms.Dispose()
  return ,$bytes
}

$master = Render-MasterBitmap

# 1. Save 512x512 PNG logo
$png512 = Resize-Bitmap -Source $master -TargetSize 512
$logoPngPath = Join-Path $assetsDir "logo.png"
$png512.Save($logoPngPath, [System.Drawing.Imaging.ImageFormat]::Png)
$png512.Dispose()

# 2. Save 64x64 raw RGBA bytes for tao::window::Icon::from_rgba
$bmp64 = Resize-Bitmap -Source $master -TargetSize 64
$rgba = New-Object byte[] (64 * 64 * 4)
$idx = 0
for ($y = 0; $y -lt 64; $y++) {
  for ($x = 0; $x -lt 64; $x++) {
    $c = $bmp64.GetPixel($x, $y)
    $rgba[$idx++] = $c.R
    $rgba[$idx++] = $c.G
    $rgba[$idx++] = $c.B
    $rgba[$idx++] = $c.A
  }
}
$rgbaPath = Join-Path $assetsDir "icon_64.rgba"
[System.IO.File]::WriteAllBytes($rgbaPath, $rgba)

# 3. Build multi-resolution Windows ICO (16, 32, 48, 64 as 32-bit DIB + 256 as PNG)
$sizes = @(16, 32, 48, 64, 256)
$frames = @()
foreach ($s in $sizes) {
  $b = if ($s -eq 64) { $bmp64 } else { Resize-Bitmap -Source $master -TargetSize $s }
  $data = if ($s -eq 256) { Convert-BitmapToPngBytes -Bmp $b } else { Convert-BitmapToDibIcoFrame -Bmp $b }
  $frames += [PSCustomObject]@{ Size = $s; Data = $data }
  if ($s -ne 64) { $b.Dispose() }
}
$bmp64.Dispose()
$master.Dispose()

$icoPath = Join-Path $assetsDir "gbrowser.ico"
$fs = [System.IO.File]::Open($icoPath, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write)
$bw = New-Object System.IO.BinaryWriter($fs)
# ICONDIR header
$bw.Write([uint16]0)
$bw.Write([uint16]1)
$bw.Write([uint16]$frames.Count)

$offset = [uint32](6 + 16 * $frames.Count)
foreach ($f in $frames) {
  $dimByte = if ($f.Size -ge 256) { [byte]0 } else { [byte]$f.Size }
  $bw.Write($dimByte)
  $bw.Write($dimByte)
  $bw.Write([byte]0)
  $bw.Write([byte]0)
  $bw.Write([uint16]1)
  $bw.Write([uint16]32)
  $bw.Write([uint32]$f.Data.Length)
  $bw.Write($offset)
  $offset += [uint32]$f.Data.Length
}
foreach ($f in $frames) {
  [byte[]]$buf = $f.Data
  $bw.Write($buf, 0, $buf.Length)
}
$bw.Flush()
$bw.Dispose()
$fs.Dispose()

Write-Output "Generated assets:"
Get-Item $logoPngPath, $icoPath, $rgbaPath | Select-Object Name, Length | Format-Table -AutoSize
