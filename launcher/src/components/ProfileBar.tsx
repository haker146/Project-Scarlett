import { ChangeEvent, useRef } from "react";
import { Download, SlidersHorizontal, Upload } from "lucide-react";
import { PRESET_ARTWORK_MAP, SCARLETT_ARTWORKS } from "../data/artworks";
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
    <section className="glass-panel rounded-2xl p-4">
      <div className="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
        <div className="flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-zinc-300">
          <SlidersHorizontal className="h-4 w-4 text-[#ff4d8d]" />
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
            className="inline-flex items-center gap-1.5 rounded-lg border border-white/15 bg-white/5 px-3 py-1.5 text-xs font-medium text-zinc-100 backdrop-blur-md transition hover:border-[#2ee6d6]/40 hover:bg-white/10"
          >
            <Upload className="h-3.5 w-3.5 text-[#2ee6d6]" />
            Import .ini
          </button>
          <button
            onClick={onExportIni}
            className="inline-flex items-center gap-1.5 rounded-lg border border-white/15 bg-white/5 px-3 py-1.5 text-xs font-medium text-zinc-100 backdrop-blur-md transition hover:border-[#ff9f5a]/40 hover:bg-white/10"
          >
            <Download className="h-3.5 w-3.5 text-[#ff9f5a]" />
            Export .ini
          </button>
        </div>
      </div>

      <div className="mt-3 grid grid-cols-1 gap-2.5 sm:grid-cols-2 lg:grid-cols-4">
        {presets.map((preset) => {
          const active = preset.id === activePresetId;
          const artIdx = PRESET_ARTWORK_MAP[preset.id] ?? 0;
          const art = SCARLETT_ARTWORKS[artIdx];

          return (
            <button
              key={preset.id}
              onClick={() => onSelectPreset(preset.id)}
              className={`group relative overflow-hidden rounded-xl border p-3.5 text-left transition ${
                active
                  ? "border-[#ff4d8d]/80 bg-[#1e1133]/75 shadow-[0_0_24px_rgba(255,77,141,0.22)]"
                  : "border-white/12 bg-black/30 hover:border-white/25 hover:bg-white/5"
              }`}
            >
              {art && (
                <img
                  src={art.src}
                  alt=""
                  aria-hidden="true"
                  className={`pointer-events-none absolute inset-0 h-full w-full object-cover transition duration-500 ${
                    active
                      ? "opacity-25 scale-105"
                      : "opacity-15 group-hover:opacity-25"
                  }`}
                />
              )}
              <div className="pointer-events-none absolute inset-0 bg-gradient-to-r from-[#0e091b]/90 via-[#0e091b]/75 to-[#0e091b]/55" />

              <div className="relative z-10">
                <div className="flex items-center justify-between gap-2">
                  <span className="truncate text-xs font-semibold text-white">
                    {preset.name}
                  </span>
                  <span
                    className={`shrink-0 rounded px-1.5 py-0.5 text-[10px] font-medium ${
                      active
                        ? "bg-gradient-to-r from-[#ff4d8d]/30 to-[#ff9f5a]/30 text-pink-100 ring-1 ring-[#ff4d8d]/40"
                        : "bg-white/10 text-zinc-200"
                    }`}
                  >
                    {preset.badge}
                  </span>
                </div>
                <p className="mt-1 line-clamp-2 text-[11px] text-zinc-300/90">
                  {preset.subtitle}
                </p>
              </div>
            </button>
          );
        })}
      </div>
    </section>
  );
}
