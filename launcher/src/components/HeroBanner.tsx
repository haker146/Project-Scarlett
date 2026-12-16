import { useState } from "react";
import { ChevronLeft, ChevronRight, Play, ShieldCheck, Sparkles, Zap } from "lucide-react";
import { ArtworkAsset } from "../data/artworks";
import { ScarlettConfig } from "../types/config";

interface HeroBannerProps {
  activePresetName: string;
  config: ScarlettConfig;
  artworks: ArtworkAsset[];
  artworkIndex: number;
  onSelectArtwork: (index: number) => void;
  onLaunch: () => void;
  launchNotice: string | null;
}

export function HeroBanner({
  activePresetName,
  config,
  artworks,
  artworkIndex,
  onSelectArtwork,
  onLaunch,
  launchNotice,
}: HeroBannerProps) {
  const [imageError, setImageError] = useState(false);
  const currentArt = artworks[artworkIndex] ?? artworks[0];

  const fpsBadge =
    config.frame_rate === "unlimited"
      ? "Uncapped FPS"
      : `${config.frame_rate} FPS Lock`;
  const fgBadge =
    config.frame_generation === "off" || config.frame_generator === "off"
      ? "Native (No FG)"
      : `${config.frame_generator.toUpperCase()} ${config.frame_generation} FG`;

  const stepArtwork = (delta: number) => {
    setImageError(false);
    onSelectArtwork((artworkIndex + delta + artworks.length) % artworks.length);
  };

  return (
    <section className="relative overflow-hidden rounded-2xl border border-white/15 bg-[#140d24]/60 shadow-[0_20px_60px_rgba(8,4,18,0.65)] backdrop-blur-xl">
      {!imageError && currentArt && (
        <img
          key={currentArt.src}
          src={currentArt.src}
          alt={currentArt.label}
          onError={() => setImageError(true)}
          className="absolute inset-0 h-full w-full object-cover object-center transition-opacity duration-500"
        />
      )}

      {/* Asymmetric Vice sunset-to-plum scrim for crisp readability */}
      <div
        className="absolute inset-0"
        style={{
          background:
            "linear-gradient(95deg, rgba(11, 7, 20, 0.92) 0%, rgba(20, 11, 38, 0.72) 48%, rgba(26, 12, 42, 0.28) 100%), linear-gradient(180deg, rgba(11, 7, 20, 0.12) 0%, rgba(11, 7, 20, 0.78) 100%)",
        }}
      />

      {/* Top-right translucent artwork selector */}
      <div className="relative z-10 flex items-center justify-between px-7 pt-5 md:px-9">
        <div className="inline-flex items-center gap-2 rounded-full border border-[#ff4d8d]/35 bg-[#160d26]/65 px-3 py-1 text-[11px] font-semibold tracking-wider text-pink-100 backdrop-blur-md">
          <Sparkles className="h-3.5 w-3.5 text-[#ff9f5a]" />
          PROJECT SCARLETT · LMB v0.6.0 ENGINE
        </div>

        <div className="flex items-center gap-1.5 rounded-full border border-white/15 bg-[#0e081a]/65 px-2.5 py-1 backdrop-blur-md">
          <button
            type="button"
            onClick={() => stepArtwork(-1)}
            aria-label="Previous artwork"
            className="rounded-full p-0.5 text-zinc-300 transition hover:bg-white/10 hover:text-white"
          >
            <ChevronLeft className="h-3.5 w-3.5" />
          </button>
          <div className="flex items-center gap-1 px-1">
            {artworks.map((art, idx) => (
              <button
                key={art.id}
                type="button"
                title={art.label}
                onClick={() => {
                  setImageError(false);
                  onSelectArtwork(idx);
                }}
                className={`h-1.5 rounded-full transition-all ${
                  idx === artworkIndex
                    ? "w-4 bg-gradient-to-r from-[#ff4d8d] to-[#ff9f5a]"
                    : "w-1.5 bg-white/35 hover:bg-white/65"
                }`}
              />
            ))}
          </div>
          <span className="hidden pl-1 text-[11px] font-medium text-zinc-200 sm:inline">
            {currentArt?.label}
          </span>
          <button
            type="button"
            onClick={() => stepArtwork(1)}
            aria-label="Next artwork"
            className="rounded-full p-0.5 text-zinc-300 transition hover:bg-white/10 hover:text-white"
          >
            <ChevronRight className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <div className="relative z-10 flex flex-col justify-between gap-6 px-7 pb-7 pt-10 md:flex-row md:items-end md:px-9 md:pb-8 md:pt-14">
        <div className="max-w-2xl space-y-3">
          <h1 className="text-3xl font-extrabold tracking-tight text-white drop-shadow-sm md:text-4xl">
            Leonida PC Runtime
            <span className="bg-gradient-to-r from-[#ff4d8d] via-[#ff9f5a] to-[#2ee6d6] bg-clip-text text-transparent">
              {" "}
              · Fidelity Edition
            </span>
          </h1>

          <p className="text-sm leading-relaxed text-zinc-200/90">
            Active profile:{" "}
            <span className="font-semibold text-white">{activePresetName}</span>
            . Tuned for pure visual fidelity, flat frame pacing, and low-latency
            input.
          </p>

          <div className="flex flex-wrap gap-2 pt-1 text-xs text-zinc-100">
            <span className="inline-flex items-center gap-1.5 rounded-lg border border-white/15 bg-[#110a20]/65 px-2.5 py-1.5 backdrop-blur-md">
              <ShieldCheck className="h-3.5 w-3.5 text-[#2ee6d6]" />
              {config.resolution} · {config.upscaler.toUpperCase()} (
              {config.upscaler_mode})
            </span>
            <span className="inline-flex items-center gap-1.5 rounded-lg border border-white/15 bg-[#110a20]/65 px-2.5 py-1.5 backdrop-blur-md">
              {fpsBadge} · {fgBadge}
            </span>
            {config.frame_warp && (
              <span className="inline-flex items-center gap-1.5 rounded-lg border border-[#2ee6d6]/40 bg-[#2ee6d6]/15 px-2.5 py-1.5 text-cyan-100 backdrop-blur-md">
                <Zap className="h-3.5 w-3.5 text-[#2ee6d6]" />
                Reflex 2 Frame Warp
              </span>
            )}
          </div>
        </div>

        <div className="flex flex-col items-stretch gap-2 md:items-end">
          <button
            onClick={onLaunch}
            className="group inline-flex items-center justify-center gap-2.5 rounded-xl bg-gradient-to-r from-[#ff4d8d] via-[#ff6b6b] to-[#ff9f5a] px-8 py-3.5 text-sm font-bold tracking-wide text-white shadow-[0_10px_30px_rgba(255,77,141,0.38)] transition hover:brightness-110 active:scale-[0.99]"
          >
            <Play className="h-4 w-4 fill-white transition-transform group-hover:translate-x-0.5" />
            LAUNCH SCARLETT
          </button>
          {launchNotice && (
            <div className="rounded-lg border border-[#2ee6d6]/35 bg-[#0e1926]/80 px-3 py-1.5 text-xs text-cyan-100 backdrop-blur-md">
              {launchNotice}
            </div>
          )}
        </div>
      </div>
    </section>
  );
}
