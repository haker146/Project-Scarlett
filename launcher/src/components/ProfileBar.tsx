import { ChangeEvent, useRef } from "react";
import { Download, SlidersHorizontal, Upload } from "lucide-react";
import { ScarlettPreset } from "../types/config";

interface ProfileBarProps {
  presets: ScarlettPreset[];
  activePresetId: string;
  onSelectPreset: (id: string) => void;
  onImportIni: (iniText: string, fileName: string) => void;
  onExportIni: () => void;
}

export function ProfileBar({
  presets,
  activePresetId,
  onSelectPreset,
  onImportIni,
  onExportIni,
}: ProfileBarProps) {
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  const handleFileChange = async (e: ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const text = await file.text();
    onImportIni(text, file.name);
    e.target.value = "";
  };

  return (
    <section className="rounded-2xl border border-white/10 bg-[#12101c]/90 p-4">
      <div className="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
        <div className="flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-zinc-400">
          <SlidersHorizontal className="h-4 w-4 text-pink-400" />
          Hardware & Visual Profiles
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <input
            ref={fileInputRef}
            type="file"
            accept=".ini,.txt"
            className="hidden"
            onChange={handleFileChange}
          />
          <button
            onClick={() => fileInputRef.current?.click()}
            className="inline-flex items-center gap-1.5 rounded-lg border border-white/10 bg-white/5 px-3 py-1.5 text-xs font-medium text-zinc-200 transition hover:bg-white/10"
          >
            <Upload className="h-3.5 w-3.5 text-cyan-300" />
            Import .ini
          </button>
          <button
            onClick={onExportIni}
            className="inline-flex items-center gap-1.5 rounded-lg border border-white/10 bg-white/5 px-3 py-1.5 text-xs font-medium text-zinc-200 transition hover:bg-white/10"
          >
            <Download className="h-3.5 w-3.5 text-amber-300" />
            Export .ini
          </button>
        </div>
      </div>

      <div className="mt-3 grid grid-cols-1 gap-2.5 sm:grid-cols-2 lg:grid-cols-4">
        {presets.map((preset) => {
          const active = preset.id === activePresetId;
          return (
            <button
              key={preset.id}
              onClick={() => onSelectPreset(preset.id)}
              className={`rounded-xl border p-3 text-left transition ${
                active
                  ? "border-pink-500/70 bg-pink-500/10 shadow-md shadow-pink-500/10"
                  : "border-white/10 bg-black/25 hover:border-white/20 hover:bg-white/5"
              }`}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="truncate text-xs font-semibold text-white">
                  {preset.name}
                </span>
                <span
                  className={`shrink-0 rounded px-1.5 py-0.5 text-[10px] font-medium ${
                    active
                      ? "bg-pink-500/25 text-pink-200"
                      : "bg-white/10 text-zinc-300"
                  }`}
                >
                  {preset.badge}
                </span>
              </div>
              <p className="mt-1 line-clamp-2 text-[11px] text-zinc-400">
                {preset.subtitle}
              </p>
            </button>
          );
        })}
      </div>
    </section>
  );
}
