# Generates the Windows resources embedded in copy-lot.exe:
#   assets/copy-lot.ico          application icon (rotor slide), 16 to 256 px
#   assets/logo-<scale>.bmp      Akkodis Digital Factory logo for the main window,
#                                at 100, 125, 150 and 200 % display scaling
# Source: assets/akkodis-wordmark.png (Akkodis wordmark on a transparent background).
# Run from the repository root:  powershell -ExecutionPolicy Bypass -File tools/make-assets.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing @"
using System; using System.IO; using System.Drawing; using System.Drawing.Drawing2D;
using System.Drawing.Imaging; using System.Drawing.Text; using System.Collections.Generic;
public static class Assets {
  static readonly Color Navy = Color.FromArgb(13, 23, 40), Yellow = Color.FromArgb(255, 185, 0);

  static GraphicsPath Rounded(float x, float y, float w, float h, float r) {
    var p = new GraphicsPath(); float d = 2 * r;
    p.AddArc(x, y, d, d, 180, 90); p.AddArc(x + w - d, y, d, d, 270, 90);
    p.AddArc(x + w - d, y + h - d, d, d, 0, 90); p.AddArc(x, y + h - d, d, d, 90, 90);
    p.CloseFigure(); return p;
  }

  // Icon drawn on a 48-unit grid, as in the mockup.
  static Bitmap IconBitmap(int size) {
    var bmp = new Bitmap(size, size, PixelFormat.Format32bppArgb);
    using (var g = Graphics.FromImage(bmp)) {
      g.SmoothingMode = SmoothingMode.AntiAlias; g.PixelOffsetMode = PixelOffsetMode.HighQuality;
      float k = size / 48f; g.ScaleTransform(k, k);
      using (var b = new SolidBrush(Navy)) g.FillPath(b, Rounded(0, 0, 48, 48, 11));
      using (var pen = new Pen(Yellow, 3) { StartCap = LineCap.Round, EndCap = LineCap.Round }) g.DrawLine(pen, 8, 12, 40, 12);
      using (var pen = new Pen(Yellow, 3)) g.DrawLine(pen, 24, 12, 24, 19);
      using (var b = new SolidBrush(Yellow)) g.FillEllipse(b, 21, 9, 6, 6);
      using (var b = new SolidBrush(Color.White)) g.FillPath(b, Rounded(11, 19, 26, 18, 2.5f));
      using (var pen = new Pen(Navy, 2.5f) { StartCap = LineCap.Round, EndCap = LineCap.Round }) {
        g.DrawLine(pen, 15.5f, 25, 32.5f, 25); g.DrawLine(pen, 15.5f, 30.5f, 26.5f, 30.5f);
      }
    }
    return bmp;
  }

  // ICO entry: PNG for 256 px, classic 32-bit DIB (BGRA + AND mask) below, which
  // every Windows component reads.
  static byte[] IconEntry(int size) {
    using (var bmp = IconBitmap(size))
    using (var ms = new MemoryStream()) {
      if (size >= 256) { bmp.Save(ms, ImageFormat.Png); return ms.ToArray(); }
      var w = new BinaryWriter(ms);
      int maskStride = ((size + 31) / 32) * 4;
      w.Write(40); w.Write(size); w.Write(size * 2); w.Write((short)1); w.Write((short)32);
      w.Write(0); w.Write(size * size * 4 + maskStride * size); w.Write(0); w.Write(0); w.Write(0); w.Write(0);
      for (int y = size - 1; y >= 0; y--)
        for (int x = 0; x < size; x++) {
          var c = bmp.GetPixel(x, y); w.Write(c.B); w.Write(c.G); w.Write(c.R); w.Write(c.A);
        }
      for (int y = size - 1; y >= 0; y--) {
        var row = new byte[maskStride];
        for (int x = 0; x < size; x++) if (bmp.GetPixel(x, y).A == 0) row[x / 8] |= (byte)(0x80 >> (x % 8));
        w.Write(row);
      }
      return ms.ToArray();
    }
  }

  public static void Icon(string path) {
    int[] sizes = { 16, 20, 24, 32, 40, 48, 64, 256 };
    var images = new List<byte[]>(); foreach (var s in sizes) images.Add(IconEntry(s));
    using (var w = new BinaryWriter(File.Create(path))) {
      w.Write((short)0); w.Write((short)1); w.Write((short)sizes.Length);
      int offset = 6 + 16 * sizes.Length;
      for (int i = 0; i < sizes.Length; i++) {
        w.Write((byte)(sizes[i] >= 256 ? 0 : sizes[i])); w.Write((byte)(sizes[i] >= 256 ? 0 : sizes[i]));
        w.Write((byte)0); w.Write((byte)0); w.Write((short)1); w.Write((short)32);
        w.Write(images[i].Length); w.Write(offset); offset += images[i].Length;
      }
      foreach (var img in images) w.Write(img);
    }
  }

  // Navy box: wordmark, then "DiGiTAL FACTORY" with yellow dots on the i, as in the mockup.
  public static void Logo(string wordmark, string path, float s) {
    int w = (int)Math.Round(150 * s), h = (int)Math.Round(44 * s);
    using (var src = new Bitmap(wordmark))
    using (var bmp = new Bitmap(w, h, PixelFormat.Format24bppRgb))
    using (var g = Graphics.FromImage(bmp)) {
      g.Clear(Navy); g.SmoothingMode = SmoothingMode.AntiAlias;
      g.InterpolationMode = InterpolationMode.HighQualityBicubic; g.PixelOffsetMode = PixelOffsetMode.HighQuality;
      g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
      float ww = 118 * s, wh = ww * src.Height / src.Width;
      g.DrawImage(src, (w - ww) / 2, 7 * s, ww, wh);
      using (var font = new Font("Segoe UI", 9 * s, FontStyle.Bold, GraphicsUnit.Pixel))
      using (var white = new SolidBrush(Color.White)) using (var yellow = new SolidBrush(Yellow)) {
        var fmt = StringFormat.GenericTypographic; float spacing = 1.2f * s;
        string text = "D\u0131G\u0131TAL FACTORY";
        float total = 0; foreach (char c in text) total += (c == ' ' ? font.Size * 0.32f : g.MeasureString(c.ToString(), font, 1000, fmt).Width) + spacing;
        total -= spacing;
        float x = (w - total) / 2, y = 26.5f * s;
        float ascent = font.Size * font.FontFamily.GetCellAscent(FontStyle.Bold) / font.FontFamily.GetEmHeight(FontStyle.Bold);
        float capTop = y + ascent - font.Size * 0.70f, dot = 2.6f * s;
        foreach (char c in text) {
          string ch = c.ToString(); float cw = c == ' ' ? font.Size * 0.32f : g.MeasureString(ch, font, 1000, fmt).Width;
          g.DrawString(ch, font, white, x, y, fmt);
          if (c == '\u0131') g.FillRectangle(yellow, x + (cw - dot) / 2, capTop, dot, dot);
          x += cw + spacing;
        }
      }
      bmp.Save(path, ImageFormat.Bmp);
    }
  }
}
"@
$assets = Join-Path $root 'assets'
[Assets]::Icon((Join-Path $assets 'copy-lot.ico'))
foreach ($scale in 100, 125, 150, 200) {
  [Assets]::Logo((Join-Path $assets 'akkodis-wordmark.png'), (Join-Path $assets "logo-$scale.bmp"), $scale / 100)
}
Get-ChildItem $assets | Select-Object Name, Length | Format-Table -AutoSize
