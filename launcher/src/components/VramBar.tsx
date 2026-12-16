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
    <section className="glass-panel rounded-2xl p-4">
      <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
        <div className="flex items-center gap-2 font-semibold text-zinc-100">
          <HardDrive className="h-4 w-4 text-[#2ee6d6]" />
          Estimated VRAM Footprint ({estimate.budgetGb} GB Target)
        </div>
        <div className="flex items-center gap-3">
          <span
            className={
              pressure === "high"
                ? "text-rose-300"
                : pressure === "warn"
                  ? "text-[#ff9f5a]"
                  : "text-[#2ee6d6]"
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

      <div className="mt-2.5 flex h-2.5 w-full overflow-hidden rounded-full bg-black/50 ring-1 ring-white/15">
        <div
          style={{ width: seg(estimate.baseGb) }}
          className="bg-[#2ee6d6]"
          title={`Base & Framebuffers: ${estimate.baseGb} GB`}
        />
        <div
          style={{ width: seg(estimate.texturesGb) }}
          className="bg-[#7b3fe4]"
          title={`Textures & Streaming Pool: ${estimate.texturesGb} GB`}
        />
        <div
          style={{ width: seg(estimate.rayTracingGb) }}
          className="bg-[#ff4d8d]"
          title={`BVH & Ray Tracing: ${estimate.rayTracingGb} GB`}
        />
        <div
          style={{ width: seg(estimate.upscalerGb) }}
          className="bg-[#ff9f5a]"
          title={`DLSS / RR / Frame Warp: ${estimate.upscalerGb} GB`}
        />
      </div>

      <div className="mt-2 flex flex-wrap gap-4 text-[11px] text-zinc-300">
        <span className="inline-flex items-center gap-1.5">
          <span className="h-2 w-2 rounded-full bg-[#2ee6d6]" /> Base{" "}
          {estimate.baseGb} GB
        </span>
        <span className="inline-flex items-center gap-1.5">
          <span className="h-2 w-2 rounded-full bg-[#7b3fe4]" /> Textures{" "}
          {estimate.texturesGb} GB
        </span>
        <span className="inline-flex items-center gap-1.5">
          <span className="h-2 w-2 rounded-full bg-[#ff4d8d]" /> Ray Tracing{" "}
          {estimate.rayTracingGb} GB
        </span>
        <span className="inline-flex items-center gap-1.5">
          <span className="h-2 w-2 rounded-full bg-[#ff9f5a]" /> DLSS / Warp{" "}
          {estimate.upscalerGb} GB
        </span>
      </div>
    </section>
  );
}
