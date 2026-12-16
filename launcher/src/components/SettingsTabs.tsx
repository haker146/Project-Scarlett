import { useState } from "react";
import {
  Activity,
  AlertTriangle,
  CheckCircle2,
  Eye,
  Gamepad2,
  Monitor,
} from "lucide-react";
import {
  QualityTier,
  ScarlettConfig,
  ToggleState,
  UpscalerKind,
  UpscalerMode,
} from "../types/config";

interface SettingsTabsProps {
  config: ScarlettConfig;
  onChange: <K extends keyof ScarlettConfig>(
    key: K,
    value: ScarlettConfig[K]
  ) => void;
}

type TabId = "display" | "fidelity" | "controls" | "diagnostics";

const TABS: { id: TabId; label: string; icon: typeof Monitor }[] = [
  { id: "display", label: "Display & Upscaling", icon: Monitor },
  { id: "fidelity", label: "Visual Fidelity", icon: Eye },
  { id: "controls", label: "Controls & Input", icon: Gamepad2 },
  { id: "diagnostics", label: "Diagnostics & Runtimes", icon: Activity },
];

export function SettingsTabs({ config, onChange }: SettingsTabsProps) {
  const [activeTab, setActiveTab] = useState<TabId>("display");

  return (
    <section className="glass-panel rounded-2xl">
      <div className="flex flex-wrap gap-1 border-b border-white/10 p-2">
        {TABS.map((tab) => {
          const Icon = tab.icon;
          const active = activeTab === tab.id;
          return (
            <button
              key={tab.id}
              onClick={() => setActiveTab(tab.id)}
              className={`inline-flex items-center gap-2 rounded-xl px-4 py-2 text-xs font-semibold transition ${
                active
                  ? "bg-gradient-to-r from-[#ff4d8d]/25 to-[#7b3fe4]/25 text-white ring-1 ring-white/15"
                  : "text-zinc-300/80 hover:bg-white/5 hover:text-white"
              }`}
            >
              <Icon
                className={`h-4 w-4 ${active ? "text-[#ff9f5a]" : "text-zinc-400"}`}
              />
              {tab.label}
            </button>
          );
        })}
      </div>

      <div className="p-5">
        {activeTab === "display" && (
          <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
            <SelectRow
              label="Output Resolution"
              hint="1440p is the sweet spot for 12 GB GPUs"
              value={config.resolution}
              onChange={(v) => onChange("resolution", v)}
              options={[
                { value: "2560x1440", label: "2560×1440 (QHD / 2K)" },
                { value: "3440x1440", label: "3440×1440 (UWQHD 21:9)" },
                { value: "3840x2160", label: "3840×2160 (4K UHD)" },
                { value: "1920x1080", label: "1920×1080 (FHD)" },
                { value: "monitor", label: "Monitor Native" },
              ]}
            />
            <SelectRow
              label="Frame Rate Lock"
              hint="Locked 30 FPS gives flat 33.3 ms frame pacing"
              value={config.frame_rate}
              onChange={(v) => {
                onChange("frame_rate", v);
                if (v === "30" || v === "60") onChange("desired_fps", v);
              }}
              options={[
                { value: "30", label: "30 FPS (Native Lock)" },
                { value: "40", label: "40 FPS (120 Hz VRR)" },
                { value: "60", label: "60 FPS" },
                { value: "unlimited", label: "Uncapped" },
              ]}
            />
            <SelectRow
              label="Upscaler"
              hint="DLSS-RR replaces both upscaler and RT denoisers"
              value={config.upscaler}
              onChange={(v) => onChange("upscaler", v as UpscalerKind)}
              options={[
                { value: "dlss-rr", label: "NVIDIA DLSS Ray Reconstruction" },
                { value: "dlss", label: "NVIDIA DLSS Super Resolution" },
                { value: "fsr", label: "AMD FidelityFX Super Resolution" },
                { value: "xess", label: "Intel XeSS" },
                { value: "off", label: "Game Default (TAAU)" },
              ]}
            />
            <SelectRow
              label="Upscaler Quality Mode"
              hint="Quality (67% internal) preserves crisp detail"
              value={config.upscaler_mode}
              onChange={(v) => onChange("upscaler_mode", v as UpscalerMode)}
              options={[
                { value: "native", label: "Native / DLAA (100%)" },
                { value: "ultra quality", label: "Ultra Quality (77%)" },
                { value: "quality", label: "Quality (67%)" },
                { value: "balanced", label: "Balanced (58%)" },
                { value: "performance", label: "Performance (50%)" },
              ]}
            />
            <SelectRow
              label="NVIDIA Reflex"
              hint="Boost keeps GPU clocks responsive at 30 FPS"
              value={config.reflex}
              onChange={(v) =>
                onChange("reflex", v as ScarlettConfig["reflex"])
              }
              options={[
                { value: "boost", label: "On + Boost" },
                { value: "on", label: "On" },
                { value: "off", label: "Off" },
              ]}
            />
            <SelectRow
              label="Frame Generation"
              hint="Keep Off for pure native 30 FPS rendering"
              value={config.frame_generation}
              onChange={(v) => {
                onChange("frame_generation", v);
                onChange("frame_generator", v === "off" ? "off" : "dlss");
              }}
              options={[
                { value: "off", label: "Off (Native)" },
                { value: "2x", label: "DLSS Frame Gen 2x" },
                { value: "3x", label: "DLSS Multi Frame Gen 3x" },
                { value: "4x", label: "DLSS Multi Frame Gen 4x" },
              ]}
            />
            <ToggleRow
              label="Reflex 2 Frame Warp (Latewarp)"
              hint="Warps latest camera pose right before scanout — ideal at 30 FPS"
              checked={config.frame_warp}
              onChange={(v) => onChange("frame_warp", v)}
              badge="RTX Priority"
            />
            <ToggleRow
              label="HDR10 Output (RenoDX)"
              hint="Requires Windows HDR enabled"
              checked={config.hdr}
              onChange={(v) => onChange("hdr", v)}
            />
          </div>
        )}

        {activeTab === "fidelity" && (
          <div className="space-y-4">
            {config.vrs_enabled === "on" && (
              <div className="flex items-center gap-2.5 rounded-xl border border-[#ff9f5a]/40 bg-[#ff9f5a]/10 px-3.5 py-2.5 text-xs text-amber-100">
                <AlertTriangle className="h-4 w-4 shrink-0 text-[#ff9f5a]" />
                <span>
                  <strong>Fidelity Notice:</strong> Variable Rate Shading (VRS)
                  is currently <code>on</code>. Turn it <code>off</code> for
                  sharper distant foliage and fine edges.
                </span>
              </div>
            )}

            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
              <QualitySelect
                label="BVH Quality"
                hint="Controls ray-tracing geometry detail"
                value={config.bvh_quality}
                onChange={(v) => onChange("bvh_quality", v)}
              />
              <QualitySelect
                label="Global Illumination (RTGI)"
                value={config.global_illumination_quality}
                onChange={(v) => onChange("global_illumination_quality", v)}
              />
              <QualitySelect
                label="RT Reflections"
                value={config.reflection_quality}
                onChange={(v) => onChange("reflection_quality", v)}
              />
              <QualitySelect
                label="Mirror Quality"
                value={config.mirror_quality}
                onChange={(v) => onChange("mirror_quality", v)}
              />
              <QualitySelect
                label="Directional Shadows"
                value={config.directional_shadow_quality}
                onChange={(v) => onChange("directional_shadow_quality", v)}
              />
              <QualitySelect
                label="Local Shadows"
                value={config.local_shadow_quality}
                onChange={(v) => onChange("local_shadow_quality", v)}
              />
              <QualitySelect
                label="Texture Quality"
                value={config.texture_quality}
                onChange={(v) => onChange("texture_quality", v)}
              />
              <QualitySelect
                label="Volumetrics Quality"
                value={config.volumetrics_quality}
                onChange={(v) => onChange("volumetrics_quality", v)}
              />
              <SelectRow
                label="Variable Rate Shading (VRS)"
                hint="Off = full shading precision everywhere"
                value={config.vrs_enabled}
                onChange={(v) => onChange("vrs_enabled", v as ToggleState)}
                options={[
                  { value: "off", label: "Off (Best Fidelity)" },
                  { value: "on", label: "On (Slight FPS gain, softer edges)" },
                  { value: "default", label: "Default" },
                ]}
              />
              <ToggleRow
                label="16× Anisotropic Filtering"
                hint="Crisp road markings and oblique textures"
                checked={config.aniso_16}
                onChange={(v) => onChange("aniso_16", v)}
              />
            </div>
          </div>
        )}

        {activeTab === "controls" && (
          <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
            <SelectRow
              label="Button Prompts"
              value={config.prompts}
              onChange={(v) =>
                onChange("prompts", v as ScarlettConfig["prompts"])
              }
              options={[
                { value: "auto", label: "Auto (Live switch)" },
                { value: "keyboard", label: "PC Keyboard & Mouse" },
                { value: "playstation", label: "PlayStation DualSense" },
                { value: "xbox", label: "Xbox" },
              ]}
            />
            <SelectRow
              label="DualSense Adaptive Triggers"
              value={config.ds_triggers}
              onChange={(v) =>
                onChange("ds_triggers", v as ScarlettConfig["ds_triggers"])
              }
              options={[
                { value: "auto", label: "Auto (USB)" },
                { value: "on", label: "Force On" },
                { value: "off", label: "Off" },
              ]}
            />
            <ToggleRow
              label="Mixed Input (MnK + Controller)"
              hint="Seamless switching without menu lockouts"
              checked={config.mixed_input}
              onChange={(v) => onChange("mixed_input", v)}
            />
            <ToggleRow
              label="1:1 Raw Mouse Aim"
              hint="Bypasses controller stick emulation curve"
              checked={config.native_aim}
              onChange={(v) => onChange("native_aim", v)}
            />
          </div>
        )}

        {activeTab === "diagnostics" && (
          <div className="space-y-4">
            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
              <SelectRow
                label="In-Game Telemetry HUD (F9)"
                hint="Displays FPS, 1%/0.1% lows, frametime graph, VRAM pools"
                value={config.hud_mode}
                onChange={(v) =>
                  onChange("hud_mode", v as ScarlettConfig["hud_mode"])
                }
                options={[
                  { value: "medium", label: "Medium (Full Graph + VRAM Pools)" },
                  { value: "small", label: "Small (FPS + Frametime + 1% Low)" },
                  { value: "off", label: "Off" },
                ]}
              />
              <SelectRow
                label="CPU Thread Placement"
                hint="LMB 'free' mode avoids hybrid/SMT scheduling stalls"
                value={config.cpu_cores_mode}
                onChange={(v) =>
                  onChange(
                    "cpu_cores_mode",
                    v as ScarlettConfig["cpu_cores_mode"]
                  )
                }
                options={[
                  { value: "free", label: "Free Placement (Recommended)" },
                  { value: "tiers", label: "Three-Tier Pinning" },
                ]}
              />
              <ToggleRow
                label="Release Idle DLSS SR under Ray Reconstruction"
                hint="Frees ~400 MB VRAM after menu/cutscene fallbacks"
                checked={config.release_idle_dlss_sr}
                onChange={(v) => onChange("release_idle_dlss_sr", v)}
              />
              <ToggleRow
                label="Warm-Map NVIDIA DXCache at Startup"
                hint="Prevents multi-second in-world shader hitches"
                checked={config.dx_cache_warm_map}
                onChange={(v) => onChange("dx_cache_warm_map", v)}
              />
              <ToggleRow
                label="Structured JSON Benchmark Export"
                hint="Saves Kelvaroq-style per-run telemetry JSON for A/B testing"
                checked={config.json_benchmark_export}
                onChange={(v) => onChange("json_benchmark_export", v)}
              />
            </div>

            <div className="rounded-xl border border-white/12 bg-black/25 p-3.5 backdrop-blur-md">
              <div className="mb-2 text-xs font-semibold text-zinc-100">
                Required Runtime Libraries Checklist
              </div>
              <div className="grid grid-cols-1 gap-2 text-xs text-zinc-300 sm:grid-cols-2">
                {[
                  "D3D12 Agility SDK (1.620.2+)",
                  "NVIDIA DLSS + Ray Reconstruction (nvngx_dlss*.dll)",
                  "NVIDIA Streamline (sl.interposer.dll)",
                  "NVIDIA Reflex 2 Latewarp (nvngx_latewarp.dll)",
                ].map((lib) => (
                  <div key={lib} className="flex items-center gap-2">
                    <CheckCircle2 className="h-3.5 w-3.5 text-[#2ee6d6]" />
                    <span>{lib}</span>
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}
      </div>
    </section>
  );
}

function SelectRow({
  label,
  hint,
  value,
  onChange,
  options,
}: {
  label: string;
  hint?: string;
  value: string;
  onChange: (value: string) => void;
  options: { value: string; label: string }[];
}) {
  return (
    <label className="flex flex-col justify-between gap-1.5 rounded-xl border border-white/12 bg-black/25 p-3 backdrop-blur-md">
      <div>
        <div className="text-xs font-semibold text-zinc-100">{label}</div>
        {hint && <div className="text-[11px] text-zinc-400">{hint}</div>}
      </div>
      <select
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className="mt-1 rounded-lg border border-white/15 bg-[#19102c]/90 px-2.5 py-1.5 text-xs text-zinc-100 outline-none focus:border-[#ff4d8d]"
      >
        {options.map((opt) => (
          <option key={opt.value} value={opt.value}>
            {opt.label}
          </option>
        ))}
      </select>
    </label>
  );
}

function QualitySelect({
  label,
  hint,
  value,
  onChange,
}: {
  label: string;
  hint?: string;
  value: QualityTier;
  onChange: (value: QualityTier) => void;
}) {
  return (
    <SelectRow
      label={label}
      hint={hint}
      value={value}
      onChange={(v) => onChange(v as QualityTier)}
      options={[
        { value: "ultra", label: "Ultra" },
        { value: "high", label: "High" },
        { value: "medium", label: "Medium" },
        { value: "low", label: "Low" },
        { value: "default", label: "Default" },
      ]}
    />
  );
}

function ToggleRow({
  label,
  hint,
  checked,
  onChange,
  badge,
}: {
  label: string;
  hint?: string;
  checked: boolean;
  onChange: (value: boolean) => void;
  badge?: string;
}) {
  return (
    <button
      type="button"
      onClick={() => onChange(!checked)}
      className="flex items-center justify-between gap-3 rounded-xl border border-white/12 bg-black/25 p-3 text-left backdrop-blur-md transition hover:border-white/25"
    >
      <div>
        <div className="flex items-center gap-2 text-xs font-semibold text-zinc-100">
          {label}
          {badge && (
            <span className="rounded bg-[#2ee6d6]/20 px-1.5 py-0.5 text-[10px] font-medium text-[#2ee6d6]">
              {badge}
            </span>
          )}
        </div>
        {hint && <div className="mt-0.5 text-[11px] text-zinc-400">{hint}</div>}
      </div>
      <div
        className={`relative h-5 w-9 shrink-0 rounded-full transition ${
          checked
            ? "bg-gradient-to-r from-[#ff4d8d] to-[#ff9f5a]"
            : "bg-zinc-700"
        }`}
      >
        <span
          className={`absolute top-0.5 h-4 w-4 rounded-full bg-white transition ${
            checked ? "left-4" : "left-0.5"
          }`}
        />
      </div>
    </button>
  );
}
