import { useState } from "react";
import { Play, ShieldCheck, Sparkles, Zap } from "lucide-react";
import { ScarlettConfig } from "../types/config";

interface HeroBannerProps {
  activePresetName: string;
  config: ScarlettConfig;
  onLaunch: () => void;
  launchNotice: string | null;
}

export function HeroBanner({
  activePresetName,
  config,
  onLaunch,
  launchNotice,
}: HeroBannerProps) {
  const [hasHeroImage, setHasHeroImage] = useState(true);

  const fpsBadge =
    config.frame_rate === "unlimited"
      ? "Uncapped FPS"
      : `${config.frame_rate} FPS Lock`;
  const fgBadge =
    config.frame_generation === "off" || config.frame_generator === "off"
      ? "Native (No FG)"
      : `${config.frame_generator.toUpperCase()} ${config.frame_generation} FG`;

  return (
    <section className="relative overflow-hidden rounded-2xl border border-white/10 bg-[#120e1e] shadow-2xl">
      {/* Optional custom GTA 6 wallpaper at launcher/public/hero.jpg */}
      {hasHeroImage && (
        <img
          src="/hero.jpg"
          alt="Project Scarlett Artwork"
          onError={() => setHasHeroImage(false)}
          className="absolute inset-0 h-full w-full object-cover object-center opacity-45"
        />
      )}

      {/* Vice sunset atmospheric gradient backdrop */}
      <div
        className="absolute inset-0"
        style={{
          background:
            "radial-gradient(circle at 82% 22%, rgba(255, 59, 127, 0.34), transparent 46%), radial-gradient(circle at 18% 85%, rgba(43, 227, 255, 0.22), transparent 48%), linear-gradient(125deg, rgba(9, 8, 15, 0.94) 18%, rgba(22, 13, 36, 0.72) 55%, rgba(12, 9, 20, 0.92) 100%)",
        }}
      />

      <div className="relative z-10 flex flex-col justify-between gap-6 p-7 md:flex-row md:items-end md:p-9">
        <div className="max-w-2xl space-y-3">
          <div className="inline-flex items-center gap-2 rounded-full border border-pink-400/30 bg-pink-500/10 px-3 py-1 text-xs font-medium tracking-wide text-pink-200">
            <Sparkles className="h-3.5 w-3.5 text-pink-400" />
            PROJECT SCARLETT · LMB v0.6.0 ENGINE BASE
          </div>

          <h1 className="text-3xl font-bold tracking-tight text-white md:text-4xl">
            Leonida PC Runtime
            <span className="bg-gradient-to-r from-pink-400 via-amber-300 to-cyan-300 bg-clip-text text-transparent">
              {" "}
              · Fidelity Edition
            </span>
          </h1>

          <p className="text-sm leading-relaxed text-zinc-300">
            Active profile:{" "}
            <span className="font-semibold text-white">{activePresetName}</span>
            . Built for native visual fidelity, stable 1% lows, and low-latency
            input.
          </p>

          <div className="flex flex-wrap gap-2 pt-1 text-xs text-zinc-200">
            <span className="inline-flex items-center gap-1.5 rounded-lg border border-white/10 bg-black/40 px-2.5 py-1.5">
              <ShieldCheck className="h-3.5 w-3.5 text-emerald-400" />
              {config.resolution} · {config.upscaler.toUpperCase()} (
              {config.upscaler_mode})
            </span>
            <span className="inline-flex items-center gap-1.5 rounded-lg border border-white/10 bg-black/40 px-2.5 py-1.5">
              {fpsBadge} · {fgBadge}
            </span>
            {config.frame_warp && (
              <span className="inline-flex items-center gap-1.5 rounded-lg border border-cyan-400/30 bg-cyan-500/15 px-2.5 py-1.5 text-cyan-200">
                <Zap className="h-3.5 w-3.5 text-cyan-300" />
                Reflex 2 Frame Warp
              </span>
            )}
          </div>
        </div>

        <div className="flex flex-col items-stretch gap-2 md:items-end">
          <button
            onClick={onLaunch}
            className="group inline-flex items-center justify-center gap-2.5 rounded-xl bg-gradient-to-r from-pink-500 via-rose-500 to-amber-500 px-8 py-3.5 text-sm font-bold tracking-wide text-white shadow-lg shadow-pink-500/25 transition hover:brightness-110 active:scale-[0.99]"
          >
            <Play className="h-4 w-4 fill-white transition-transform group-hover:translate-x-0.5" />
            LAUNCH SCARLETT
          </button>
          <span className="text-[11px] text-zinc-400">
            Tip: drop custom artwork at{" "}
            <code className="rounded bg-white/10 px-1 py-0.5 text-zinc-200">
              launcher/public/hero.jpg
            </code>
          </span>
          {launchNotice && (
            <div className="rounded-lg border border-cyan-400/30 bg-cyan-950/60 px-3 py-1.5 text-xs text-cyan-200">
              {launchNotice}
            </div>
          )}
        </div>
      </div>
    </section>
  );
}
