import React, { useEffect, useRef } from 'react';
import type { CursorState } from './ipc';

interface CurveCanvasProps {
  preset: CursorState['curve_preset'];
  enhanceOn: boolean;
  isDark: boolean;
  paused: boolean;
}

function evalCurve(u: number, preset: CursorState['curve_preset'], enhanceOn: boolean): number {
  if (!enhanceOn || preset === 'RawLinear1to1') return u;
  if (preset === 'WindowsDefault') return Math.min(1, Math.max(0, 0.28 * u + 0.72 * Math.pow(u, 1.85)));
  if (preset === 'PrecisionLowSens') return Math.min(1, Math.max(0, 0.45 * u + 0.55 * Math.pow(u, 2.6)));
  return Math.min(1, Math.max(0, 0.15 * u + 0.85 * Math.pow(u, 1.35)));
}

export const CurveCanvas: React.FC<CurveCanvasProps> = ({ preset, enhanceOn, isDark, paused }) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const phaseRef = useRef(0.28);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const prefersReduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    let rafId = 0;
    let lastTs = performance.now();

    const draw = (now: number) => {
      const dt = Math.min(0.05, (now - lastTs) / 1000);
      lastTs = now;
      if (!paused && !prefersReduced) {
        phaseRef.current = (phaseRef.current + dt * 0.34) % 1;
      }

      const dpr = window.devicePixelRatio || 1;
      const W = 250;
      const H = 142;
      if (canvas.width !== Math.round(W * dpr) || canvas.height !== Math.round(H * dpr)) {
        canvas.width = Math.round(W * dpr);
        canvas.height = Math.round(H * dpr);
      }

      ctx.save();
      ctx.scale(dpr, dpr);

      // Background
      ctx.fillStyle = isDark ? '#12151e' : '#eef2f7';
      ctx.fillRect(0, 0, W, H);

      const x0 = 18;
      const x1 = W - 14;
      const y0 = 12;
      const y1 = H - 16;
      const pw = x1 - x0;
      const ph = y1 - y0;

      // Grid lines
      ctx.strokeStyle = isDark ? 'rgba(255,255,255,0.08)' : 'rgba(15,23,42,0.09)';
      ctx.lineWidth = 1;
      for (let i = 1; i <= 4; i++) {
        const gx = x0 + (pw * i) / 5;
        const gy = y0 + (ph * i) / 4;
        ctx.beginPath();
        ctx.moveTo(gx, y0);
        ctx.lineTo(gx, y1);
        ctx.stroke();
        ctx.beginPath();
        ctx.moveTo(x0, gy);
        ctx.lineTo(x1, gy);
        ctx.stroke();
      }

      // Axes
      ctx.strokeStyle = isDark ? 'rgba(255,255,255,0.28)' : 'rgba(15,23,42,0.32)';
      ctx.beginPath();
      ctx.moveTo(x0, y0);
      ctx.lineTo(x0, y1);
      ctx.lineTo(x1, y1);
      ctx.stroke();

      // 1:1 Reference dashed diagonal
      ctx.save();
      ctx.setLineDash([4, 4]);
      ctx.strokeStyle = isDark ? 'rgba(255,255,255,0.22)' : 'rgba(15,23,42,0.22)';
      ctx.beginPath();
      ctx.moveTo(x0, y1);
      ctx.lineTo(x1, y0);
      ctx.stroke();
      ctx.restore();

      const isLinear = !enhanceOn || preset === 'RawLinear1to1';
      const strokeCol = isLinear
        ? isDark ? '#4ade80' : '#0f7b3e'
        : isDark ? '#38bdf8' : '#0067c0';

      // Area gradient under curve
      const grad = ctx.createLinearGradient(0, y0, 0, y1);
      grad.addColorStop(0, isLinear ? 'rgba(74,222,128,0.24)' : 'rgba(56,189,248,0.24)');
      grad.addColorStop(1, 'rgba(56,189,248,0.0)');
      ctx.beginPath();
      ctx.moveTo(x0, y1);
      for (let s = 0; s <= 96; s++) {
        const u = s / 96;
        const yv = evalCurve(u, preset, enhanceOn);
        ctx.lineTo(x0 + u * pw, y1 - yv * ph);
      }
      ctx.lineTo(x1, y1);
      ctx.closePath();
      ctx.fillStyle = grad;
      ctx.fill();

      // Smooth curve stroke
      ctx.beginPath();
      for (let s = 0; s <= 96; s++) {
        const u = s / 96;
        const yv = evalCurve(u, preset, enhanceOn);
        const px = x0 + u * pw;
        const py = y1 - yv * ph;
        if (s === 0) ctx.moveTo(px, py);
        else ctx.lineTo(px, py);
      }
      ctx.strokeStyle = strokeCol;
      ctx.lineWidth = 2.4;
      ctx.stroke();

      // Animated velocity tracer bead
      const beadU = 0.5 * (1 - Math.cos(phaseRef.current * Math.PI * 2));
      const bx = x0 + beadU * pw;
      const by = y1 - evalCurve(beadU, preset, enhanceOn) * ph;
      ctx.beginPath();
      ctx.arc(bx, by, 6, 0, Math.PI * 2);
      ctx.fillStyle = isLinear ? 'rgba(74,222,128,0.32)' : 'rgba(56,189,248,0.34)';
      ctx.fill();
      ctx.beginPath();
      ctx.arc(bx, by, 3, 0, Math.PI * 2);
      ctx.fillStyle = '#ffffff';
      ctx.fill();
      ctx.strokeStyle = strokeCol;
      ctx.lineWidth = 1.4;
      ctx.stroke();

      ctx.restore();
      if (!paused && !prefersReduced) {
        rafId = requestAnimationFrame(draw);
      }
    };

    rafId = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(rafId);
  }, [preset, enhanceOn, isDark, paused]);

  return (
    <canvas
      ref={canvasRef}
      style={{ width: 250, height: 142, borderRadius: 6, display: 'block' }}
      role="img"
      aria-label={`SmoothMouse acceleration curve graph for ${enhanceOn ? preset : 'Raw 1:1 linear'}`}
    />
  );
};
