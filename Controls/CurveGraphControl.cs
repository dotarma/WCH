using Avalonia;
using Avalonia.Controls;
using Avalonia.Media;
using Avalonia.Styling;
using Wch.Services;

namespace Wch.Controls;

public sealed class CurveGraphControl : Control
{
    public CurvePreset Preset { get; set; } = CurvePreset.WindowsDefault;
    public bool EnhanceOn { get; set; } = true;
    public double Phase { get; set; } = 0.25;

    private static double Eval(double u, CurvePreset preset, bool enhance)
    {
        if (!enhance || preset == CurvePreset.RawLinear1to1) return u;
        return preset switch
        {
            CurvePreset.WindowsDefault => Math.Clamp(0.28 * u + 0.72 * Math.Pow(u, 1.85), 0, 1),
            CurvePreset.PrecisionLowSens => Math.Clamp(0.45 * u + 0.55 * Math.Pow(u, 2.6), 0, 1),
            _ => Math.Clamp(0.15 * u + 0.85 * Math.Pow(u, 1.35), 0, 1),
        };
    }

    public override void Render(DrawingContext ctx)
    {
        var w = Bounds.Width;
        var h = Bounds.Height;
        if (w <= 4 || h <= 4) return;

        bool isLight = ActualThemeVariant == ThemeVariant.Light;
        var bg = isLight ? Color.Parse("#EEF2F7") : Color.Parse("#12151E");
        var gridCol = isLight ? Color.FromArgb(24, 15, 23, 42) : Color.FromArgb(22, 255, 255, 255);
        var axisCol = isLight ? Color.FromArgb(90, 15, 23, 42) : Color.FromArgb(80, 255, 255, 255);
        var refCol = isLight ? Color.FromArgb(62, 15, 23, 42) : Color.FromArgb(58, 255, 255, 255);

        ctx.DrawRectangle(new SolidColorBrush(bg), null, new RoundedRect(new Rect(0, 0, w, h), 6));

        double x0 = 14, x1 = w - 12, y0 = 10, y1 = h - 14;
        double pw = x1 - x0, ph = y1 - y0;

        var gridPen = new Pen(new SolidColorBrush(gridCol), 1);
        for (int i = 1; i <= 4; i++)
        {
            double gx = x0 + pw * i / 5.0;
            double gy = y0 + ph * i / 4.0;
            ctx.DrawLine(gridPen, new Point(gx, y0), new Point(gx, y1));
            ctx.DrawLine(gridPen, new Point(x0, gy), new Point(x1, gy));
        }

        var axisPen = new Pen(new SolidColorBrush(axisCol), 1);
        ctx.DrawLine(axisPen, new Point(x0, y0), new Point(x0, y1));
        ctx.DrawLine(axisPen, new Point(x0, y1), new Point(x1, y1));

        var refPen = new Pen(new SolidColorBrush(refCol), 1, new DashStyle([4, 4], 0));
        ctx.DrawLine(refPen, new Point(x0, y1), new Point(x1, y0));

        bool linear = !EnhanceOn || Preset == CurvePreset.RawLinear1to1;
        var strokeCol = linear
            ? (isLight ? Color.Parse("#0F7B3E") : Color.Parse("#4ADE80"))
            : (isLight ? Color.Parse("#0067C0") : Color.Parse("#38BDF8"));

        var geo = new StreamGeometry();
        using (var g = geo.Open())
        {
            g.BeginFigure(new Point(x0, y1), false);
            for (int i = 1; i <= 64; i++)
            {
                double u = i / 64.0;
                g.LineTo(new Point(x0 + u * pw, y1 - Eval(u, Preset, EnhanceOn) * ph));
            }
            g.EndFigure(false);
        }

        var fillGeo = new StreamGeometry();
        using (var g = fillGeo.Open())
        {
            g.BeginFigure(new Point(x0, y1), true);
            for (int i = 0; i <= 64; i++)
            {
                double u = i / 64.0;
                g.LineTo(new Point(x0 + u * pw, y1 - Eval(u, Preset, EnhanceOn) * ph));
            }
            g.LineTo(new Point(x1, y1));
            g.EndFigure(true);
        }

        var areaBrush = new LinearGradientBrush
        {
            StartPoint = new RelativePoint(0, 0, RelativeUnit.Relative),
            EndPoint = new RelativePoint(0, 1, RelativeUnit.Relative),
            GradientStops =
            [
                new GradientStop(Color.FromArgb(54, strokeCol.R, strokeCol.G, strokeCol.B), 0),
                new GradientStop(Color.FromArgb(0, strokeCol.R, strokeCol.G, strokeCol.B), 1),
            ]
        };
        ctx.DrawGeometry(areaBrush, null, fillGeo);
        ctx.DrawGeometry(null, new Pen(new SolidColorBrush(strokeCol), 2.2, lineCap: PenLineCap.Round), geo);

        double bu = 0.5 * (1.0 - Math.Cos(Phase * Math.PI * 2.0));
        var bp = new Point(x0 + bu * pw, y1 - Eval(bu, Preset, EnhanceOn) * ph);
        ctx.DrawEllipse(new SolidColorBrush(Color.FromArgb(80, strokeCol.R, strokeCol.G, strokeCol.B)), null, bp, 6.5, 6.5);
        ctx.DrawEllipse(Brushes.White, new Pen(new SolidColorBrush(strokeCol), 1.5), bp, 3.2, 3.2);
    }
}
