import { HardDrive } from "lucide-react";
import { VramEstimate } from "../types/config";

interface VramBarProps {
  estimate: VramEstimate;
}

export function VramBar({ estimate }: VramBarProps) {
  const usableBudget = estimate.budgetGb - 0.9; // WDDM + DWM desktop headroom
  const ratio = Math.min((estimate.totalGb / estimate.budgetGb) * 100, 100);
  const pressure =
    estimate.totalGb > usableBudget
      ? "high"
      : estimate.totalGb > usableBudget - 1.2
        ? "warn"
        : "safe";

  const statusText =
    pressure === "high"
      ? "Spill risk — enable Idle DLSS SR Release or lower RT/Textures"
      : pressure === "warn"
        ? "Tight fit — monitor WDDM spill on 12 GB GPUs"
        : "Comfortable 12 GB VRAM headroom";

  const seg = (gb: number) => `${Math.min((gb / estimate.budgetGb) * 100, 100)}%`;

  return (
    <section className="rounded-2xl border border-white/10 bg-[#12101c]/90 p-4">
      <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
        <div className="flex items-center gap-2 font-semibold text-zinc-200">
          <HardDrive className="h-4 w-4 text-cyan-300" />
          Estimated VRAM Footprint ({estimate.budgetGb} GB Target)
        </div>
        <div className="flex items-center gap-3">
          <span
            className={
              pressure === "high"
                ? "text-rose-400"
                : pressure === "warn"
                  ? "text-amber-300"
                  : "text-emerald-400"
            }
          >
            {statusText}
          </span>
          <span className="font-mono font-bold text-white">
            ~{estimate.totalGb.toFixed(1)} / {estimate.budgetGb.toFixed(1)} GB (
            {Math.round(ratio)}%)
          </span>
        </div>
      </div>

      <div className="mt-2.5 flex h-2.5 w-full overflow-hidden rounded-full bg-black/50 ring-1 ring-white/10">
        <div
          style={{ width: seg(estimate.baseGb) }}
          className="bg-cyan-400"
          title={`Base & Framebuffers: ${estimate.baseGb} GB`}
        />
        <div
          style={{ width: seg(estimate.texturesGb) }}
          className="bg-indigo-400"
          title={`Textures & Streaming Pool: ${estimate.texturesGb} GB`}
        />
        <div
          style={{ width: seg(estimate.rayTracingGb) }}
          className="bg-pink-500"
          title={`BVH & Ray Tracing: ${estimate.rayTracingGb} GB`}
        />
        <div
          style={{ width: seg(estimate.upscalerGb) }}
          className="bg-amber-400"
          title={`DLSS / RR / Frame Warp: ${estimate.upscalerGb} GB`}
        />
      </div>

      <div className="mt-2 flex flex-wrap gap-4 text-[11px] text-zinc-400">
        <span className="inline-flex items-center gap-1.5">
          <span className="h-2 w-2 rounded-full bg-cyan-400" /> Base{" "}
          {estimate.baseGb} GB
        </span>
        <span className="inline-flex items-center gap-1.5">
          <span className="h-2 w-2 rounded-full bg-indigo-400" /> Textures{" "}
          {estimate.texturesGb} GB
        </span>
        <span className="inline-flex items-center gap-1.5">
          <span className="h-2 w-2 rounded-full bg-pink-500" /> Ray Tracing{" "}
          {estimate.rayTracingGb} GB
        </span>
        <span className="inline-flex items-center gap-1.5">
          <span className="h-2 w-2 rounded-full bg-amber-400" /> DLSS / Warp{" "}
          {estimate.upscalerGb} GB
        </span>
      </div>
    </section>
  );
}
