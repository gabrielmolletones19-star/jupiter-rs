# Genera assets/icon.ico y assets/icon.png para Jupiter Rust.
# - Si existe assets/icon-source.png (render 512 px transparente de assets/icon.sculta, hecho con
#   Sculta: ver scripts/render-icon-sculta.mjs), lo recorta al contenido y lo escala con margen.
# - Si no, dibuja el orbe cálido 2D por código.
# Uso: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\make-icon.ps1 [-Source ruta.png]
param([string]$Source = "")
Add-Type -AssemblyName System.Drawing
$code = @'
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;

public static class JupiterIcon {
    static byte[] RgbaOrb(int size) {
        var px = new byte[size * size * 4];
        double c = (size - 1) / 2.0;
        double r = c * 0.94;
        for (int y = 0; y < size; y++) {
            for (int x = 0; x < size; x++) {
                double dx = x - c, dy = y - c;
                double d = Math.Sqrt(dx * dx + dy * dy);
                if (d > r + 0.8) continue;
                double alpha = Math.Min(1.0, Math.Max(0.0, r + 0.8 - d));
                double light = Math.Min(1.0, Math.Max(0.0, (dx + dy) / (r * 2.0) + 0.5));
                double hx = dx + r * 0.35, hy = dy + r * 0.35;
                double highlight = Math.Min(1.0, Math.Max(0.0, 1.0 - Math.Sqrt(hx * hx + hy * hy) / (r * 0.9)));
                Func<double, double, double> mix = (a, b) =>
                    Math.Max(0.0, Math.Min(255.0, a * (1.0 - highlight) + b * highlight)) * alpha;
                int i = (y * size + x) * 4;
                px[i] = (byte)Math.Round(mix(143.0 + light * 74.0, 255.0));
                px[i + 1] = (byte)Math.Round(mix(74.0 + light * 50.0, 232.0));
                px[i + 2] = (byte)Math.Round(mix(37.0 + light * 28.0, 184.0));
                px[i + 3] = (byte)Math.Round(alpha * 255.0);
            }
        }
        return px;
    }

    static byte[] RgbaFromBitmap(Bitmap bmp) {
        int w = bmp.Width, h = bmp.Height;
        var rgba = new byte[w * h * 4];
        var rect = new Rectangle(0, 0, w, h);
        var data = bmp.LockBits(rect, ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
        var rows = new byte[data.Stride * h];
        Marshal.Copy(data.Scan0, rows, 0, rows.Length);
        bmp.UnlockBits(data);
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                int s = y * data.Stride + x * 4, t = (y * w + x) * 4;
                rgba[t] = rows[s + 2]; rgba[t + 1] = rows[s + 1];
                rgba[t + 2] = rows[s]; rgba[t + 3] = rows[s + 3];
            }
        }
        return rgba;
    }

    static byte[] PngFromRgba(byte[] rgba, int size) {
        using (var bmp = new Bitmap(size, size, PixelFormat.Format32bppArgb)) {
            var rect = new Rectangle(0, 0, size, size);
            var data = bmp.LockBits(rect, ImageLockMode.WriteOnly, PixelFormat.Format32bppArgb);
            var rows = new byte[data.Stride * size];
            for (int y = 0; y < size; y++) {
                for (int x = 0; x < size; x++) {
                    int s = (y * size + x) * 4, t = y * data.Stride + x * 4;
                    rows[t] = rgba[s + 2]; rows[t + 1] = rgba[s + 1];
                    rows[t + 2] = rgba[s]; rows[t + 3] = rgba[s + 3];
                }
            }
            Marshal.Copy(rows, 0, data.Scan0, rows.Length);
            bmp.UnlockBits(data);
            using (var ms = new MemoryStream()) {
                bmp.Save(ms, ImageFormat.Png);
                return ms.ToArray();
            }
        }
    }

    static byte[] DibFromRgba(byte[] rgba, int size) {
        int maskStride = ((size + 31) / 32) * 4;
        int imgSize = size * size * 4;
        using (var ms = new MemoryStream()) {
            using (var bw = new BinaryWriter(ms, System.Text.Encoding.ASCII, true)) {
                bw.Write(40); bw.Write(size); bw.Write(size * 2);
                bw.Write((short)1); bw.Write((short)32);
                bw.Write(0); bw.Write(imgSize + maskStride * size);
                bw.Write(0); bw.Write(0); bw.Write(0); bw.Write(0);
                for (int y = size - 1; y >= 0; y--) {
                    for (int x = 0; x < size; x++) {
                        int i = (y * size + x) * 4;
                        bw.Write(rgba[i + 2]); bw.Write(rgba[i + 1]);
                        bw.Write(rgba[i]); bw.Write(rgba[i + 3]);
                    }
                }
                bw.Write(new byte[maskStride * size]);
            }
            return ms.ToArray();
        }
    }

    static void WriteIco(string icoPath, List<Tuple<int, byte[]>> entries) {
        using (var fs = new FileStream(icoPath, FileMode.Create))
        using (var bw = new BinaryWriter(fs)) {
            bw.Write((short)0); bw.Write((short)1); bw.Write((short)entries.Count);
            int offset = 6 + 16 * entries.Count;
            foreach (var e in entries) {
                bw.Write((byte)(e.Item1 == 256 ? 0 : e.Item1));
                bw.Write((byte)(e.Item1 == 256 ? 0 : e.Item1));
                bw.Write((byte)0); bw.Write((byte)0);
                bw.Write((short)1); bw.Write((short)32);
                bw.Write(e.Item2.Length); bw.Write(offset);
                offset += e.Item2.Length;
            }
            foreach (var e in entries) bw.Write(e.Item2);
        }
    }

    static void WriteSizes(string icoPath, string pngPath, Func<int, byte[]> rgbaForSize) {
        int[] sizes = { 16, 24, 32, 48, 64, 128, 256 };
        var entries = new List<Tuple<int, byte[]>>();
        string rawDir = Path.GetDirectoryName(icoPath);
        byte[] png256 = null;
        foreach (var s in sizes) {
            var rgba = rgbaForSize(s);
            if (s == 32 || s == 64) {
                File.WriteAllBytes(Path.Combine(rawDir, "icon-" + s + ".rgba"), rgba);
            }
            if (s == 256) {
                png256 = PngFromRgba(rgba, s);
                entries.Add(Tuple.Create(s, png256));
            } else {
                entries.Add(Tuple.Create(s, DibFromRgba(rgba, s)));
            }
        }
        File.WriteAllBytes(pngPath, png256);
        WriteIco(icoPath, entries);
    }

    public static void WriteOrb(string icoPath, string pngPath) {
        WriteSizes(icoPath, pngPath, s => RgbaOrb(s));
    }

    public static void WriteFromPng(string icoPath, string pngPath, string sourcePath) {
        using (var src = new Bitmap(sourcePath)) {
            int w = src.Width, h = src.Height;
            int minX = w, minY = h, maxX = -1, maxY = -1;
            for (int y = 0; y < h; y++) {
                for (int x = 0; x < w; x++) {
                    if (src.GetPixel(x, y).A > 12) {
                        if (x < minX) minX = x;
                        if (x > maxX) maxX = x;
                        if (y < minY) minY = y;
                        if (y > maxY) maxY = y;
                    }
                }
            }
            if (maxX < 0) throw new Exception("el PNG no tiene píxeles visibles");
            int bw = maxX - minX + 1, bh = maxY - minY + 1;
            double side = Math.Max(bw, bh) * 1.10;
            double cx = (minX + maxX + 1) / 2.0, cy = (minY + maxY + 1) / 2.0;
            WriteSizes(icoPath, pngPath, s => {
                using (var bmp = new Bitmap(s, s, PixelFormat.Format32bppArgb)) {
                    using (var g = Graphics.FromImage(bmp)) {
                        g.Clear(Color.Transparent);
                        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                        g.SmoothingMode = SmoothingMode.HighQuality;
                        g.PixelOffsetMode = PixelOffsetMode.HighQuality;
                        float scale = (float)(s / side);
                        g.TranslateTransform(s / 2f, s / 2f);
                        g.ScaleTransform(scale, scale);
                        g.TranslateTransform((float)-cx, (float)-cy);
                        g.DrawImage(src, new RectangleF(0, 0, w, h));
                    }
                    return RgbaFromBitmap(bmp);
                }
            });
        }
    }
}
'@
Add-Type -TypeDefinition $code -ReferencedAssemblies System.Drawing
$assets = Join-Path $PSScriptRoot '..\assets'
New-Item -ItemType Directory -Force $assets | Out-Null
$ico = Join-Path $assets 'icon.ico'
$png = Join-Path $assets 'icon.png'
if (-not $Source) {
  $candidate = Join-Path $assets 'icon-source.png'
  if (Test-Path $candidate) { $Source = $candidate }
}
if ($Source -and (Test-Path $Source)) {
  $full = (Resolve-Path $Source).Path
  [JupiterIcon]::WriteFromPng($ico, $png, $full)
  Write-Output "iconos generados desde $full : $ico y $png"
} else {
  [JupiterIcon]::WriteOrb($ico, $png)
  Write-Output "iconos generados (orbe 2D): $ico y $png"
}
